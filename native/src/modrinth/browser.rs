//! Per-project installation state and bounded background work for Modrinth.
use super::{Kind, MODRINTH_API, Store, allowed_modrinth_url, client, hex_lower};
use crate::content;
use serde::Deserialize;
use sha2::{Digest, Sha512};
use std::{
    collections::{HashMap, HashSet},
    fs, io::Read, path::PathBuf, sync::{Arc, Mutex}, time::SystemTime,
};

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct InstallKey {
    pub instance: String,
    pub kind: Kind,
    pub project_id: String,
}

#[derive(Deserialize)]
struct Match {
    project_id: String,
}

pub type Installed = HashMap<String, String>;

#[derive(Default)]
struct Cache {
    files: HashMap<PathBuf, (SystemTime, u64, String)>,
    projects: HashMap<String, Option<String>>,
}

#[derive(Clone, Default)]
pub struct Catalog(Arc<Mutex<Cache>>);

impl Catalog {
    // Stream local files on a blocking worker. Only the digests, never names,
    // paths or file contents, go to Modrinth's batch lookup.
    fn fingerprints(&self, store: &Store, name: &str, kind: Kind) -> Result<Installed, String> {
        let dir = content::folder(store, name, kind)?;
        let mut out = Installed::new();
        let mut buf = vec![0; 65536];
        for item in content::list(store, name, kind)? {
            let path = dir.join(&item.name);
            let Ok(meta) = content::safe_file(&path) else { continue };
            let modified = meta.modified().ok();
            let cached = self.0.lock().unwrap().files.get(&path)
                .filter(|(time, bytes, _)| Some(*time) == modified && *bytes == meta.len())
                .map(|(_, _, digest)| digest.clone());
            let digest = if let Some(digest) = cached {
                digest
            } else {
                let mut hash = Sha512::new();
                let Ok(mut file) = fs::File::open(&path) else { continue };
                loop {
                    let n = file.read(&mut buf).map_err(|e| e.to_string())?;
                    if n == 0 { break; }
                    hash.update(&buf[..n]);
                }
                let digest = hex_lower(&hash.finalize());
                if let Some(time) = modified {
                    let mut cache = self.0.lock().unwrap();
                    if cache.files.len() >= 4096 { cache.files.clear(); }
                    cache.files.insert(path, (time, meta.len(), digest.clone()));
                }
                digest
            };
            out.insert(digest, item.name);
        }
        Ok(out)
    }

    pub async fn installed(&self, store: Store, name: String, kind: Kind) -> Result<Installed, String> {
        let catalog = self.clone();
        let files = tokio::task::spawn_blocking(move || catalog.fingerprints(&store, &name, kind))
            .await.map_err(|e| e.to_string())??;
        let mut installed = Installed::new();
        let mut unknown = Vec::new();
        {
            let cache = self.0.lock().unwrap();
            for (hash, file) in &files {
                match cache.projects.get(hash) {
                    Some(Some(id)) => { installed.insert(id.clone(), file.clone()); }
                    Some(None) => {}
                    None => unknown.push(hash.clone()),
                }
            }
        }
        if unknown.is_empty() { return Ok(installed); }
        let http = client()?;
        for batch in unknown.chunks(100) {
            let found: HashMap<String, Match> = http.post(format!("{MODRINTH_API}/version_files"))
                .json(&serde_json::json!({ "algorithm": "sha512", "hashes": batch }))
                .send().await.and_then(|r| r.error_for_status()).map_err(|e| e.to_string())?
                .json().await.map_err(|e| e.to_string())?;
            let mut cache = self.0.lock().unwrap();
            if cache.projects.len() >= 4096 { cache.projects.clear(); }
            for hash in batch {
                let id = found.get(hash).map(|m| m.project_id.clone());
                if let Some(id) = &id {
                    installed.insert(id.clone(), files[hash].clone());
                }
                cache.projects.insert(hash.clone(), id);
            }
        }
        Ok(installed)
    }
}

pub fn icon_urls(hits: &[super::SearchHit]) -> HashSet<String> {
    hits.iter().filter_map(|hit| hit.icon_url.clone()).collect()
}

pub async fn fetch_icon(http: &reqwest::Client, url: &str) -> Option<image::RgbaImage> {
    let mut response = http.get(allowed_modrinth_url(url).ok()?)
        .timeout(std::time::Duration::from_secs(8))
        .send().await.ok()?.error_for_status().ok()?;
    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await.ok()? {
        if bytes.len() + chunk.len() > 2 * 1024 * 1024 { return None; }
        bytes.extend_from_slice(&chunk);
    }
    tokio::task::spawn_blocking(move || decode_icon(&bytes)).await.ok()?
}

fn decode_icon(bytes: &[u8]) -> Option<image::RgbaImage> {
    let (w, h) = image::ImageReader::new(std::io::Cursor::new(bytes))
        .with_guessed_format().ok()?.into_dimensions().ok()?;
    if w == 0 || h == 0 || w > 2048 || h > 2048 { return None; }
    let mut pixels = image::load_from_memory(bytes).ok()?.thumbnail(80, 80).to_rgba8();
    for pixel in pixels.pixels_mut() { pixel.0.swap(0, 2); }
    Some(pixels)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Loader;

    #[test]
    fn discovery_handles_renames_disabled_files_and_archives_without_crossing_tabs() {
        let tmp = tempfile::tempdir().unwrap();
        let store = Store::new(tmp.path().join("profile")).unwrap();
        store.create("A".into(), "1.21.1".into(), Loader::Fabric,
            Some("0.16.0".into()), "fabric-test".into()).unwrap();
        let mods = content::folder(&store, "A", Kind::Mods).unwrap();
        fs::write(mods.join("renamed.jar"), b"abc").unwrap();
        let catalog = Catalog::default();
        let hash = hex_lower(&Sha512::digest(b"abc"));
        let scan = |kind| catalog.fingerprints(&store, "A", kind).unwrap();
        assert_eq!(scan(Kind::Mods)[&hash], "renamed.jar");
        assert!(scan(Kind::Resources).is_empty());
        assert!(scan(Kind::Shaders).is_empty());
        content::toggle(&store, "A", Kind::Mods, "renamed.jar").unwrap();
        assert_eq!(scan(Kind::Mods)[&hash], "renamed.jar.disabled");
        content::archive(&store, "A", Kind::Mods, "renamed.jar.disabled").unwrap();
        assert!(scan(Kind::Mods).is_empty());
    }

    #[test]
    fn icon_decoder_returns_gpui_bgra_and_rejects_invalid_input() {
        let mut png = std::io::Cursor::new(Vec::new());
        image::RgbaImage::from_pixel(2, 2, image::Rgba([24, 60, 127, 255]))
            .write_to(&mut png, image::ImageFormat::Png).unwrap();
        let icon = decode_icon(png.get_ref()).unwrap();
        assert_eq!(icon.get_pixel(0, 0).0, [127, 60, 24, 255]);
        assert!(decode_icon(b"invalid image").is_none());
    }
}
