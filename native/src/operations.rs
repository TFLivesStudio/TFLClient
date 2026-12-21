//! Local client operations. Run on a blocking worker, never in the GPUI render loop.
use crate::{
    content::{self, Kind},
    model::{self, Instance, Loader, Store, require_plain_dir},
};
use std::{
    fs::{self, File},
    io::{self, Read, Write},
    path::{Path, PathBuf},
};
use uuid::Uuid;

fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}

fn client(store: &Store, name: &str) -> Result<Instance, String> {
    let instance = store.get(name)?;
    if !instance.is_supported() {
        return Err("Selecciona una instancia de cliente compatible.".into());
    }
    model::validate_version(&instance.mc_version)?;
    model::validate_version(&instance.launch_version_id)?;
    if let Some(version) = &instance.loader_version {
        model::validate_version(version)?;
    }
    Ok(instance)
}

// Explicit allowlist. Never walk saves, logs, credentials, arbitrary overrides,
// server lists or private mod settings. Disabled files are not distributed.
fn files(root: &Path, loader: Loader) -> Result<Vec<(String, PathBuf)>, String> {
    let mut entries = Vec::new();
    for (folder, kind) in [
        ("mods", Kind::Mods),
        ("resourcepacks", Kind::Resources),
        ("shaderpacks", Kind::Shaders),
    ] {
        if loader == Loader::Vanilla && kind == Kind::Mods { continue; }
        let dir = root.join(folder);
        if !dir.try_exists().map_err(err)? { continue; }
        require_plain_dir(&dir)?;
        for entry in fs::read_dir(dir).map_err(err)? {
            let entry = entry.map_err(err)?;
            let filename = entry.file_name().into_string().map_err(|_| "Nombre de archivo inválido")?;
            if filename.to_ascii_lowercase().ends_with(".disabled")
                || content::valid_name(&filename, kind).is_err()
            {
                continue;
            }
            let path = entry.path();
            content::safe_file(&path)?;
            if entries.len() >= 10_000 {
                return Err("La instancia supera los 10 000 archivos de contenido.".into());
            }
            entries.push((format!("{folder}/{filename}"), path));
        }
    }
    entries.sort_unstable();
    Ok(entries)
}

fn pack_index(instance: &Instance) -> Result<Vec<u8>, String> {
    if Kind::Mods.managed(instance) || instance.loader == Loader::OrnitheGen2 {
        return Err("Los clientes de TFL Selection se instalan desde su catálogo firmado.".into());
    }
    let mut deps = serde_json::json!({"minecraft": instance.mc_version});
    let key = match instance.loader {
        Loader::Fabric => Some("fabric-loader"),
        Loader::Quilt => Some("quilt-loader"),
        Loader::Forge => Some("forge"),
        Loader::NeoForge => Some("neoforge"),
        _ => None,
    };
    if let Some(key) = key {
        let version = instance.loader_version.as_ref().ok_or("Falta la versión del cargador")?;
        deps[key] = serde_json::json!(version);
    }
    serde_json::to_vec(&serde_json::json!({
        "formatVersion": 1,
        "game": "minecraft",
        "versionId": model::now().to_string(),
        "name": instance.name,
        "dependencies": deps,
        "files": []
    })).map_err(err)
}

const PACK_LIMIT: u64 = 1024 * 1024 * 1024;

pub fn export(store: &Store, name: &str) -> Result<String, String> {
    let instance = client(store, name)?;
    let index = pack_index(&instance)?;
    let root = store.path(name)?;
    let entries = files(&root, instance.loader)?;
    let output = root.join("exports");
    fs::create_dir_all(&output).map_err(err)?;
    require_plain_dir(&output)?;
    let id = Uuid::new_v4().simple().to_string();
    let dest = output.join(format!("{name}-{}-{}.mrpack", model::now(), &id[..8]));
    let partial = output.join(format!(".{id}.partial"));
    let file = File::create_new(&partial).map_err(err)?;
    let result = (|| {
        let mut zip = zip::ZipWriter::new(file);
        // JAR and ZIP inputs are already compressed.
        let options = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Stored);
        zip.start_file("modrinth.index.json", options).map_err(err)?;
        zip.write_all(&index).map_err(err)?;
        let mut remaining = PACK_LIMIT;
        for (relative, path) in &entries {
            let len = content::safe_file(path)?.len();
            if len > remaining {
                return Err("El paquete supera el límite de importación de 1 GiB.".to_owned());
            }
            let mut input = File::open(path).map_err(err)?;
            let archive = zip::ZipArchive::new(&mut input).map_err(|_| format!("Archivo dañado: {relative}"))?;
            if archive.is_empty() { return Err(format!("Archivo vacío: {relative}")); }
            drop(archive);
            io::Seek::rewind(&mut input).map_err(err)?;
            zip.start_file(format!("overrides/{relative}"), options).map_err(err)?;
            if io::copy(&mut input.take(len + 1), &mut zip).map_err(err)? != len {
                return Err(format!("{relative} cambió durante la exportación."));
            }
            remaining -= len;
        }
        let packed = zip.finish().map_err(err)?;
        packed.sync_all().map_err(err)?;
        if packed.metadata().map_err(err)?.len() > PACK_LIMIT {
            return Err("El paquete supera el límite de importación de 1 GiB.".into());
        }
        drop(packed);
        fs::hard_link(&partial, &dest).map_err(err)?;
        Ok(format!("Exportados {} archivos en {}", entries.len(), dest.display()))
    })();
    let _ = fs::remove_file(partial);
    result
}

// Reading to EOF checks ZIP CRCs. Bound decompression across the entire
// inspection and never extract entries or execute their contents.
pub fn verify(store: &Store, name: &str) -> Result<String, String> {
    let instance = client(store, name)?;
    if Kind::Mods.managed(&instance) {
        return Err("Usa la verificación firmada de TFL Selection.".into());
    }
    let entries = files(&store.path(name)?, instance.loader)?;
    let mut remaining = 4 * PACK_LIMIT;
    for (relative, path) in &entries {
        let file = File::open(path).map_err(err)?;
        let mut zip = zip::ZipArchive::new(file).map_err(|_| format!("Archivo dañado: {relative}"))?;
        if zip.is_empty() { return Err(format!("Archivo vacío: {relative}")); }
        for index in 0..zip.len() {
            let entry = zip.by_index(index).map_err(|e| format!("{relative}: {e}"))?;
            if entry.is_dir() { continue; }
            let size = entry.size();
            if size > remaining {
                return Err("La verificación supera 4 GiB descomprimidos.".into());
            }
            let len = io::copy(&mut entry.take(size + 1), &mut io::sink())
                .map_err(|e| format!("{relative}: {e}"))?;
            if len != size { return Err(format!("Tamaño incorrecto: {relative}")); }
            remaining -= len;
        }
    }
    Ok(format!("{name} · Manifiesto válido y {} archivos JAR/ZIP activos verificados.", entries.len()))
}

#[cfg(windows)]
pub fn shortcut(store: &Store, name: &str) -> Result<String, String> {
    use std::os::windows::process::CommandExt;
    client(store, name)?;
    let dirs = directories::UserDirs::new().ok_or("No se encontró el perfil de Windows")?;
    let desktop = dirs.desktop_dir().ok_or("No se encontró el escritorio")?;
    require_plain_dir(desktop)?;
    let dest = desktop.join(format!("TFL Client - {name}.lnk"));
    if dest.try_exists().map_err(err)? {
        return Err("Ya existe un acceso directo con ese nombre en el escritorio.".into());
    }
    let temp = desktop.join(format!(".{}.lnk", Uuid::new_v4()));
    let exe = std::env::current_exe().map_err(err)?;
    let powershell = PathBuf::from(std::env::var_os("SystemRoot").ok_or("Falta SystemRoot")?)
        .join(r"System32\WindowsPowerShell\v1.0\powershell.exe");
    // Only fixed commands are interpreted. Instance names and paths are data,
    // including spaces, single quotes and PowerShell metacharacters.
    let script = r#"
        $ErrorActionPreference = 'Stop'
        $shell = New-Object -ComObject WScript.Shell
        $link = $shell.CreateShortcut($env:TFL_SHORTCUT)
        $link.TargetPath = $env:TFL_LAUNCHER
        $link.WorkingDirectory = [IO.Path]::GetDirectoryName($env:TFL_LAUNCHER)
        $link.Arguments = '--instance "' + $env:TFL_INSTANCE + '"'
        $link.Save()
    "#;
    let status = std::process::Command::new(powershell)
        .args(["-NoLogo", "-NoProfile", "-NonInteractive", "-Command", script])
        .env("TFL_INSTANCE", name)
        .env("TFL_SHORTCUT", &temp)
        .env("TFL_LAUNCHER", exe)
        .creation_flags(0x08000000)
        .status().map_err(err)?;
    let result = if status.success() {
        fs::hard_link(&temp, &dest).map_err(err)
    } else {
        Err("Windows no pudo crear el acceso directo.".into())
    };
    let _ = fs::remove_file(temp);
    result?;
    Ok(format!("Acceso directo creado en {}", dest.display()))
}

#[cfg(not(windows))]
pub fn shortcut(_store: &Store, _name: &str) -> Result<String, String> {
    Err("Los accesos directos de esta vista previa requieren Windows.".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn profile() -> (tempfile::TempDir, Store, PathBuf) {
        let tmp = tempfile::tempdir().unwrap();
        let store = Store::new(tmp.path().join("data")).unwrap();
        store.create("A".into(), "1.21.1".into(), Loader::Fabric,
            Some("0.16.0".into()), "fabric-test".into()).unwrap();
        let dir = store.path("A").unwrap();
        fs::create_dir(dir.join("mods")).unwrap();
        (tmp, store, dir)
    }

    #[tokio::test]
    async fn portable_export_round_trip_excludes_private_and_disabled_files() {
        let (_tmp, store, dir) = profile();
        let mut zip = zip::ZipWriter::new(File::create(dir.join("mods/demo.jar")).unwrap());
        zip.start_file("fabric.mod.json", zip::write::SimpleFileOptions::default()).unwrap();
        zip.write_all(b"{}").unwrap();
        drop(zip.finish().unwrap());
        fs::write(dir.join("mods/off.jar.disabled"), b"excluded").unwrap();
        fs::write(dir.join("mods/token.txt"), b"private").unwrap();
        fs::write(dir.join("servers.dat"), b"private").unwrap();
        fs::create_dir(dir.join("config")).unwrap();
        fs::write(dir.join("config/private.json"), b"private").unwrap();

        verify(&store, "A").unwrap();
        export(&store, "A").unwrap();
        let pack = fs::read_dir(dir.join("exports")).unwrap().next().unwrap().unwrap().path();
        assert_eq!(zip::ZipArchive::new(File::open(&pack).unwrap()).unwrap().len(), 2);
        let restored = crate::modrinth::import_mrpack(&store, &pack, |_, _, _| {}).await.unwrap();
        assert_eq!(restored.loader, Loader::Fabric);
        assert_eq!(restored.loader_version.as_deref(), Some("0.16.0"));
        let exported = store.path(&restored.name).unwrap();
        assert_eq!(fs::read(exported.join("mods/demo.jar")).unwrap(), fs::read(dir.join("mods/demo.jar")).unwrap());
        assert!(!exported.join("config").exists());
        assert!(!exported.join("servers.dat").exists());
    }

    #[test]
    fn invalid_content_never_leaves_a_partial_pack() {
        let (_tmp, store, dir) = profile();
        fs::write(dir.join("mods/bad.jar"), b"invalid").unwrap();
        assert!(verify(&store, "A").is_err());
        assert!(export(&store, "A").is_err());
        assert_eq!(fs::read_dir(dir.join("exports")).unwrap().count(), 0);
        assert!(export(&store, "../A").is_err());
    }
}
