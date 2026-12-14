//! Per-instance provenance for CurseForge. Never persist keys, URLs or local paths.
use super::{Dependency, RawFile, safe_mod_filename};
use crate::services::worlds::{atomic_replace_file, no_link};
use serde::{Deserialize, Serialize};
use std::path::Path;
use tokio::fs;

const INDEX: &str = ".tfl-curseforge.json";
const LIMIT: u64 = 4 * 1024 * 1024;

#[derive(Serialize, Deserialize)]
pub(super) struct Record {
    pub project_id: u64,
    pub file_id: u64,
    pub filename: String,
    pub sha1: String,
    pub size: u64,
    pub mc_version: String,
    pub loader: String,
    pub dependencies: Vec<Dependency>,
    #[serde(skip)]
    pub disabled: bool,
}

impl Record {
    pub fn matches(&self, file: &RawFile) -> bool {
        file.mod_id == self.project_id
            && file.id == self.file_id
            && file.file_name == self.filename
            && file.file_length == self.size
            && file.sha1().as_ref() == Some(&self.sha1)
    }
}

async fn present(path: &Path) -> Result<bool, String> {
    match fs::symlink_metadata(path).await {
        Ok(meta) if meta.is_file() => {
            no_link(path)?;
            Ok(true)
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
        _ => Err("Unsafe or inaccessible CurseForge path".into()),
    }
}

pub async fn load(root: &Path) -> Result<Vec<Record>, String> {
    no_link(root)?;
    let index = root.join(INDEX);
    if !present(&index).await? {
        return Ok(Vec::new());
    }
    use tokio::io::AsyncReadExt;
    let mut bytes = Vec::new();
    fs::File::open(index)
        .await
        .map_err(|_| "Cannot open CurseForge metadata")?
        .take(LIMIT + 1)
        .read_to_end(&mut bytes)
        .await
        .map_err(|_| "Cannot read CurseForge metadata")?;
    if bytes.len() as u64 > LIMIT {
        return Err("Oversized CurseForge metadata".into());
    }
    let records: Vec<Record> =
        serde_json::from_slice(&bytes).map_err(|_| "Invalid CurseForge metadata")?;
    let dir = root.join("mods");
    if dir.try_exists().map_err(|_| "Cannot access mods")? {
        no_link(&dir)?;
    }
    let mut active = Vec::new();
    let mut projects = std::collections::HashSet::new();
    let mut names = std::collections::HashSet::new();
    for mut r in records {
        if !safe_mod_filename(&r.filename)
            || !projects.insert(r.project_id)
            || !names.insert(r.filename.to_lowercase())
            || !(1..=super::MAX_SIZE).contains(&r.size)
            || r.sha1.len() != 40
            || !r.sha1.bytes().all(|b| b.is_ascii_hexdigit())
        {
            return Err("Invalid or duplicate CurseForge metadata".into());
        }
        let enabled = present(&dir.join(&r.filename)).await?;
        r.disabled = present(&dir.join(format!("{}.disabled", r.filename))).await?;
        if enabled && r.disabled {
            return Err(format!(
                "Duplicate enabled and disabled files for {}",
                r.filename
            ));
        }
        if enabled || r.disabled {
            active.push(r);
        }
    }
    Ok(active)
}

pub async fn verify(dir: &Path, r: &Record) -> Result<(), String> {
    use sha1::{Digest, Sha1};
    use tokio::io::AsyncReadExt;
    let path = dir.join(&r.filename);
    no_link(&path)?;
    let f = fs::File::open(path)
        .await
        .map_err(|_| "Cannot open installed mod")?;
    let mut input = f.take(r.size + 1);
    let mut buf = vec![0; 65536];
    let mut hash = Sha1::new();
    let mut total = 0;
    loop {
        let n = input
            .read(&mut buf)
            .await
            .map_err(|_| "Cannot read installed mod")?;
        if n == 0 {
            break;
        }
        total += n as u64;
        hash.update(&buf[..n]);
    }
    if total != r.size || hex::encode(hash.finalize()) != r.sha1 {
        return Err(format!("Installed file changed: {}", r.filename));
    }
    Ok(())
}

// Keep the prior file until the replacement and metadata are both committed.
// On a failed restore leave the backup intact and report its location.
pub async fn publish(
    root: &Path,
    stage: &Path,
    mut records: Vec<Record>,
    new: Record,
) -> Result<(), String> {
    let dir = root.join("mods");
    no_link(&dir)?;
    let old = records
        .iter()
        .position(|r| r.project_id == new.project_id)
        .map(|i| records.remove(i));
    let dest = dir.join(&new.filename);
    let source = stage.join(&new.filename);
    if present(&dir.join(format!("{}.disabled", new.filename))).await?
        || (present(&dest).await? && old.as_ref().is_none_or(|r| r.filename != new.filename))
    {
        return Err("A file with this name already exists".into());
    }
    records.push(new);
    let bytes = serde_json::to_vec(&records).map_err(|_| "Cannot serialize CurseForge metadata")?;
    if bytes.len() as u64 > LIMIT {
        return Err("Oversized CurseForge metadata".into());
    }
    let backup = stage.join("previous");
    if let Some(r) = &old {
        if r.disabled {
            return Err("Enable the previous version before updating".into());
        }
        verify(&dir, r).await?;
        fs::rename(dir.join(&r.filename), &backup)
            .await
            .map_err(|_| "Cannot back up installed mod")?;
    }
    let result = match fs::hard_link(&source, &dest).await {
        Ok(()) => match atomic_replace_file(&root.join(INDEX), &bytes) {
            Ok(()) => Ok(()),
            Err(e) => {
                if fs::remove_file(&dest).await.is_err() {
                    return Err(format!("Cannot undo update. Inspect {}", stage.display()));
                }
                Err(e)
            }
        },
        Err(_) => Err("Cannot publish file without overwriting".into()),
    };
    if let Some(r) = old {
        if result.is_err() && fs::hard_link(&backup, dir.join(r.filename)).await.is_err() {
            return Err(format!(
                "Recover the previous file from {}",
                backup.display()
            ));
        }
        let _ = fs::remove_file(backup).await;
    }
    result
}
