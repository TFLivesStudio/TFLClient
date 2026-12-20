//! Native local content management; files are copied, not executed or extracted.
use crate::model::{Store, require_plain_dir};
use std::{fs, io, path::{Path, PathBuf}};
use uuid::Uuid;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum Kind { #[default] Mods, Resources, Shaders }
impl Kind {
    // Selection verifies its signed mods at launch and quarantines foreign JARs.
    // Other types of content are user-owned, even in a managed instance.
    pub fn managed(self, instance: &crate::model::Instance) -> bool {
        self == Self::Mods && instance.extra.get("selection").is_some_and(|v| v.is_object())
    }

    pub fn label(self) -> &'static str { match self { Self::Mods => "Mods", Self::Resources => "Resource packs", Self::Shaders => "Shaders" } }
    fn folder(self) -> &'static str { match self { Self::Mods => "mods", Self::Resources => "resourcepacks", Self::Shaders => "shaderpacks" } }
    fn extension(self) -> &'static str { if self == Self::Mods { ".jar" } else { ".zip" } }
    fn accepts(self, name: &str) -> bool { name.to_ascii_lowercase().trim_end_matches(".disabled").ends_with(self.extension()) }
}
#[derive(Clone, Debug)]
pub struct Item {
    pub name: String,
    pub bytes: u64,
    pub enabled: bool,
}
type Result<T> = std::result::Result<T, String>;
fn err(x: impl std::fmt::Display) -> String { x.to_string() }
fn dir(store: &Store, instance: &str, kind: Kind) -> Result<PathBuf> {
    let data = store.get(instance)?;
    if !data.is_supported() { return Err("Esta instancia no admite cambios de contenido en la vista previa".into()); }
    if kind == Kind::Mods && data.loader == crate::model::Loader::Vanilla { return Err("Vanilla no admite mods de loader".into()); }
    let path = store.path(instance)?.join(kind.folder());
    fs::create_dir_all(&path).map_err(err)?;
    require_plain_dir(&path)?;
    Ok(path)
}
pub(crate) fn valid_name(name: &str, kind: Kind) -> Result<()> {
    if name.is_empty() || name.len() > 200 || name.trim() != name || name.ends_with('.') || name == "." || name == ".." ||
        name.chars().any(|c| c.is_control() || "/\\:*?\"<>|".contains(c)) || !kind.accepts(name) {
        return Err("Archivo de contenido inválido".into());
    }
    Ok(())
}
pub(crate) fn safe_file(path: &Path) -> Result<fs::Metadata> {
    let meta = fs::symlink_metadata(path).map_err(err)?;
    if !meta.is_file() || meta.file_type().is_symlink() { return Err("Se necesita un archivo normal, no un enlace".into()); }
    #[cfg(windows)] {
        use std::os::windows::fs::MetadataExt;
        if meta.file_attributes() & 0x400 != 0 { return Err("No se permiten enlaces de archivo".into()); }
    }
    Ok(meta)
}
pub fn list(store: &Store, instance: &str, kind: Kind) -> Result<Vec<Item>> {
    let path = dir(store, instance, kind)?;
    let mut output = Vec::new();
    for entry in fs::read_dir(path).map_err(err)? {
        let entry = entry.map_err(err)?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if valid_name(&name, kind).is_ok() && let Ok(meta) = safe_file(&entry.path()) {
            output.push(Item { enabled: !name.to_ascii_lowercase().ends_with(".disabled"), name, bytes: meta.len() });
        }
    }
    output.sort_by_key(|i| i.name.to_ascii_lowercase());
    Ok(output)
}
pub fn writable_folder(store: &Store, instance: &str, kind: Kind) -> Result<PathBuf> {
    if kind.managed(&store.get(instance)?) {
        return Err("TFL Selection gestiona sus mods. Usa una instancia personalizada para añadir otros.".into());
    }
    dir(store, instance, kind)
}

pub fn add(store: &Store, instance: &str, kind: Kind, paths: Vec<PathBuf>) -> Result<usize> {
    if paths.len() > 100 { return Err("Selecciona hasta 100 archivos por operación".into()); }
    let target = writable_folder(store, instance, kind)?;
    let mut plan = Vec::new();
    let mut names = std::collections::HashSet::new();
    for source in paths {
        let meta = safe_file(&source)?;
        if meta.len() > 512 * 1024 * 1024 { return Err("Un archivo supera 512 MB".into()); }
        let name = source.file_name().and_then(|x| x.to_str()).ok_or("Nombre de archivo inválido")?;
        valid_name(name, kind)?;
        if name.to_ascii_lowercase().ends_with(".disabled") { return Err("Selecciona archivos con extensión JAR o ZIP original".into()); }
        if !names.insert(name.to_ascii_lowercase()) || target.join(name).exists() || target.join(format!("{name}.disabled")).exists() {
            return Err(format!("Ya existe {name}; no se sobrescribió ningún archivo"));
        }
        // Validate ZIP/JAR structure without extracting untrusted filenames.
        let file = fs::File::open(&source).map_err(err)?;
        let archive = zip::ZipArchive::new(file).map_err(|_| format!("{name} no es un archivo ZIP/JAR válido"))?;
        if archive.is_empty() { return Err(format!("{name} está vacío")); }
        plan.push((source.clone(), target.join(name)));
    }
    let mut installed: Vec<PathBuf> = Vec::new();
    for (source, dest) in plan {
        let tmp = target.join(format!(".{}.partial", Uuid::new_v4()));
        let copy = (|| {
            let mut src = fs::File::open(&source).map_err(err)?;
            let mut output = fs::OpenOptions::new().write(true).create_new(true).open(&tmp).map_err(err)?;
            io::copy(&mut src, &mut output).map_err(err)?;
            output.sync_all().map_err(err)?;
            drop(output);
            // Same-directory hard link atomically rejects an existing destination.
            fs::hard_link(&tmp, &dest).map_err(err)?;
            Ok::<_, String>(())
        })();
        let _ = fs::remove_file(tmp);
        if let Err(e) = copy {
            for path in installed { let _ = fs::remove_file(path); }
            return Err(e);
        }
        installed.push(dest);
    }
    Ok(installed.len())
}
pub fn toggle(store: &Store, instance: &str, kind: Kind, name: &str) -> Result<()> {
    valid_name(name, kind)?;
    let target = writable_folder(store, instance, kind)?;
    let source = target.join(name);
    let _ = safe_file(&source)?;
    let new_name = if name.to_ascii_lowercase().ends_with(".disabled") { name[..name.len()-9].into() } else { format!("{name}.disabled") };
    let dest = target.join(new_name);
    if dest.exists() { return Err("Ya existe un archivo con ese nombre".into()); }
    fs::rename(source, dest).map_err(err)
}
pub fn archive(store: &Store, instance: &str, kind: Kind, name: &str) -> Result<()> {
    valid_name(name, kind)?;
    let source = writable_folder(store, instance, kind)?.join(name);
    let _ = safe_file(&source)?;
    let target = store.path(instance)?.join("archived-content");
    fs::create_dir_all(&target).map_err(err)?;
    require_plain_dir(&target)?;
    fs::rename(source, target.join(format!("{}-{name}", Uuid::new_v4()))).map_err(err)
}
pub fn folder(store: &Store, instance: &str, kind: Kind) -> Result<PathBuf> { dir(store, instance, kind) }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn selection_mods_are_inspectable_but_only_custom_instances_accept_changes() {
        let tmp = tempfile::tempdir().unwrap();
        let store = Store::new(tmp.path().join("profile")).unwrap();
        let mut instance = store.create("Client".into(), "1.21.1".into(),
            crate::model::Loader::Fabric, Some("0.16.0".into()), "fabric-test".into()).unwrap();
        let path = writable_folder(&store, "Client", Kind::Mods).unwrap();
        fs::write(path.join("managed.jar"), b"managed").unwrap();
        instance.extra.insert("selection".into(), serde_json::json!({"target_id":"test"}));
        store.save_instance(&instance).unwrap();
        assert_eq!(list(&store, "Client", Kind::Mods).unwrap().len(), 1);
        assert!(writable_folder(&store, "Client", Kind::Mods).is_err());
        assert!(toggle(&store, "Client", Kind::Mods, "managed.jar").is_err());
        assert!(archive(&store, "Client", Kind::Mods, "managed.jar").is_err());
        assert!(writable_folder(&store, "Client", Kind::Resources).is_ok());
        assert!(writable_folder(&store, "Client", Kind::Shaders).is_ok());
    }

    #[test]
    fn local_mod_toggle_and_archive_without_data_loss() {
        let tmp = tempfile::tempdir().unwrap();
        let store = Store::new(tmp.path().join("profile")).unwrap();
        store.create("Fabric".into(), "1.21.1".into(), crate::model::Loader::Fabric, Some("0.16.0".into()), "fabric-test".into()).unwrap();
        let folder = folder(&store, "Fabric", Kind::Mods).unwrap();
        fs::write(folder.join("sample.jar"), "example").unwrap();
        assert!(list(&store, "Fabric", Kind::Mods).unwrap()[0].enabled);
        toggle(&store, "Fabric", Kind::Mods, "sample.jar").unwrap();
        assert!(!list(&store, "Fabric", Kind::Mods).unwrap()[0].enabled);
        assert!(toggle(&store, "Fabric", Kind::Mods, "../sample.jar").is_err());
        archive(&store, "Fabric", Kind::Mods, "sample.jar.disabled").unwrap();
        assert!(list(&store, "Fabric", Kind::Mods).unwrap().is_empty());
        assert_eq!(fs::read_dir(store.path("Fabric").unwrap().join("archived-content")).unwrap().count(), 1);
    }
}
