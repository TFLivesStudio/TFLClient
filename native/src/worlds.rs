//! Local instance worlds, ZIP backups, screenshots (off-UI-thread thumbnails), and logs reader.
use crate::model::{Store, require_plain_dir};
use gpui::RenderImage;
use image::{Frame, RgbaImage};
use std::{
    fs, io,
    path::{Path, PathBuf},
    sync::Arc,
    time::UNIX_EPOCH,
};
use uuid::Uuid;

#[derive(Clone, Debug)]
pub struct WorldItem {
    pub name: String,
    pub bytes: u64,
    pub modified: i64,
}

#[derive(Clone, Debug)]
pub struct BackupItem {
    pub name: String,
    pub bytes: u64,
    pub modified: i64,
}

#[derive(Clone)]
pub struct ScreenshotItem {
    pub name: String,
    pub path: PathBuf,
    pub thumbnail: Arc<RenderImage>,
}

fn dir_size(path: &Path, depth: u8) -> u64 {
    if depth > 6 {
        return 0;
    }
    let Ok(entries) = fs::read_dir(path) else {
        return 0;
    };
    let mut total = 0u64;
    for entry in entries.flatten() {
        let Ok(meta) = fs::symlink_metadata(entry.path()) else {
            continue;
        };
        if meta.file_type().is_symlink() {
            continue;
        }
        if meta.is_dir() {
            total = total.saturating_add(dir_size(&entry.path(), depth + 1));
        } else {
            total = total.saturating_add(meta.len());
        }
    }
    total
}

fn modified_secs(path: &Path) -> i64 {
    fs::metadata(path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map_or(0, |d| d.as_secs() as i64)
}

pub fn list_worlds(store: &Store, instance: &str) -> Result<Vec<WorldItem>, String> {
    let saves = store.path(instance)?.join("saves");
    if !saves.is_dir() {
        return Ok(Vec::new());
    }
    require_plain_dir(&saves)?;
    let mut out = Vec::new();
    for entry in fs::read_dir(&saves).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let path = entry.path();
        if !path.is_dir() || require_plain_dir(&path).is_err() {
            continue;
        }
        let name = entry.file_name().to_string_lossy().into_owned();
        out.push(WorldItem {
            name,
            bytes: dir_size(&path, 0),
            modified: modified_secs(&path),
        });
    }
    out.sort_by(|a, b| b.modified.cmp(&a.modified));
    Ok(out)
}

fn zip_dir_recursive(
    zip: &mut zip::ZipWriter<fs::File>,
    base: &Path,
    cur: &Path,
    depth: u8,
) -> Result<(), String> {
    if depth > 8 {
        return Ok(());
    }
    let opts = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    for entry in fs::read_dir(cur).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let path = entry.path();
        let meta = fs::symlink_metadata(&path).map_err(|e| e.to_string())?;
        if meta.file_type().is_symlink() {
            continue;
        }
        if meta.is_dir() {
            zip_dir_recursive(zip, base, &path, depth + 1)?;
        } else if meta.is_file() {
            let rel = path
                .strip_prefix(base)
                .map_err(|e| e.to_string())?
                .to_string_lossy()
                .replace('\\', "/");
            zip.start_file(rel, opts).map_err(|e| e.to_string())?;
            let mut f = fs::File::open(&path).map_err(|e| e.to_string())?;
            io::copy(&mut f, zip).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

pub fn backup_world(store: &Store, instance: &str, world: &str) -> Result<String, String> {
    crate::model::validate_name(world)?;
    let world_dir = store.path(instance)?.join("saves").join(world);
    require_plain_dir(&world_dir)?;
    let backups_dir = store.path(instance)?.join("backups");
    fs::create_dir_all(&backups_dir).map_err(|e| e.to_string())?;
    require_plain_dir(&backups_dir)?;
    let stamp = crate::model::now();
    let filename = format!("{world}-{stamp}-{}.zip", &Uuid::new_v4().to_string()[..6]);
    let dest = backups_dir.join(&filename);
    let file = fs::File::create(&dest).map_err(|e| e.to_string())?;
    let mut zip = zip::ZipWriter::new(file);
    let result = zip_dir_recursive(&mut zip, &world_dir, &world_dir, 0);
    if let Err(e) = result {
        let _ = fs::remove_file(&dest);
        return Err(e);
    }
    zip.finish().map_err(|e| e.to_string())?;
    Ok(filename)
}

pub fn list_backups(store: &Store, instance: &str) -> Result<Vec<BackupItem>, String> {
    let dir = store.path(instance)?.join("backups");
    if !dir.is_dir() {
        return Ok(Vec::new());
    }
    require_plain_dir(&dir)?;
    let mut out = Vec::new();
    for entry in fs::read_dir(&dir).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        if !name.to_ascii_lowercase().ends_with(".zip") {
            continue;
        }
        let Ok(meta) = fs::symlink_metadata(&path) else {
            continue;
        };
        if !meta.is_file() || meta.file_type().is_symlink() {
            continue;
        }
        out.push(BackupItem {
            name,
            bytes: meta.len(),
            modified: modified_secs(&path),
        });
    }
    out.sort_by(|a, b| b.modified.cmp(&a.modified));
    Ok(out)
}

pub fn list_screenshots(store: &Store, instance: &str) -> Result<Vec<ScreenshotItem>, String> {
    let dir = store.path(instance)?.join("screenshots");
    if !dir.is_dir() {
        return Ok(Vec::new());
    }
    require_plain_dir(&dir)?;
    let mut paths: Vec<(i64, String, PathBuf)> = Vec::new();
    for entry in fs::read_dir(&dir).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        if !name.to_ascii_lowercase().ends_with(".png") {
            continue;
        }
        let Ok(meta) = fs::symlink_metadata(&path) else {
            continue;
        };
        if !meta.is_file() || meta.file_type().is_symlink() || meta.len() > 25 * 1024 * 1024 {
            continue;
        }
        paths.push((modified_secs(&path), name, path));
    }
    paths.sort_by(|a, b| b.0.cmp(&a.0));
    paths.truncate(24);
    let mut out = Vec::new();
    for (_, name, path) in paths {
        if let Ok(bytes) = fs::read(&path)
            && let Ok(img) = image::load_from_memory_with_format(&bytes, image::ImageFormat::Png)
        {
            let mut thumb: RgbaImage =
                image::imageops::thumbnail(&img.to_rgba8(), 320, 180);
            for p in thumb.pixels_mut() {
                p.0.swap(0, 2); // BGRA for GPUI RenderImage
            }
            let frames: smallvec::SmallVec<[Frame; 1]> = smallvec::smallvec![Frame::new(thumb)];
            out.push(ScreenshotItem {
                name,
                path,
                thumbnail: Arc::new(RenderImage::new(frames)),
            });
        }
    }
    Ok(out)
}

pub fn read_latest_log(store: &Store, instance: &str) -> Result<Vec<String>, String> {
    let path = store.path(instance)?.join("logs").join("latest.log");
    if !path.is_file() {
        return Ok(Vec::new());
    }
    let meta = fs::symlink_metadata(&path).map_err(|e| e.to_string())?;
    if meta.file_type().is_symlink() {
        return Err("Archivo de registro inseguro".into());
    }
    use std::io::{Read, Seek, SeekFrom};
    crate::model::require_plain_dir(path.parent().ok_or("Ruta de registro inválida")?)?;
    crate::content::safe_file(&path)?;
    let mut file = fs::File::open(&path).map_err(|e| e.to_string())?;
    let start = meta.len().saturating_sub(256 * 1024);
    file.seek(SeekFrom::Start(start)).map_err(|e| e.to_string())?;
    let mut bytes = Vec::new();
    file.take(256 * 1024).read_to_end(&mut bytes).map_err(|e| e.to_string())?;
    let text = String::from_utf8_lossy(&bytes);
    let lines: Vec<String> = text
        .lines()
        .rev()
        .take(300)
        .map(|l| l.chars().take(500).collect())
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();
    Ok(lines)
}
