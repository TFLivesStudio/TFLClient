//! Instalación de contenido y, recursivamente, sus dependencias requeridas
//! — el usuario nunca tiene que buscar e instalar una dependencia a mano.
//! Provider-agnóstico: la versión llega normalizada desde el proveedor.

use super::ContentService;
use super::dependencies::{MAX_DEPENDENCY_DEPTH, conflicts_with, required_dependencies};
use super::download::download_version_files;
use super::filesystem::remove_file_unlocked as remove_file;
use super::installed::InstalledProjects;
use super::providers::ContentProvider;
use super::types::{ContentKind, ContentVersion};
use crate::core::{AppEvent, emit};
use std::collections::HashSet;

/// Qué se pidió instalar.
pub struct InstallRequest<'a> {
    pub instance_name: &'a str,
    pub mc_version: &'a str,
    /// Mod loader (mods) o software de servidor (plugins); vacío para el
    /// resto de los tipos.
    pub loader: &'a str,
    pub project_id: &'a str,
    /// `Some` si el usuario eligió una build puntual del dropdown.
    pub version_id: Option<&'a str>,
    pub kind: ContentKind,
}

/// Contexto fijo de una instalación (no cambia al bajar por las
/// dependencias).
struct InstallContext<'a> {
    request: &'a InstallRequest<'a>,
    /// Lo que ya había instalado al empezar.
    installed: &'a InstalledProjects,
}

impl<P: ContentProvider> ContentService<P> {
    pub async fn install(&self, request: InstallRequest<'_>) -> Result<(), String> {
        let _maintenance = crate::services::maintenance::operation()?;
        let _mutation = super::mutation_lock(request.instance_name).await;
        let target = super::ensure_content_mutable(request.instance_name, request.kind).await?;
        if let Some(engine) = target.server_type {
            if request.loader != engine.as_str() || request.mc_version != target.mc_version {
                return Err("El software o la versión no coinciden con el servidor".into());
            }
            return self.install_server(&request).await;
        }
        let _perf = crate::core::perf::span("content.install");
        let installed = if request.kind == ContentKind::Mod {
            // Chequeo de conflictos conocidos ANTES de instalar — antes esto
            // lo descubría recién Fabric Loader al lanzar el juego
            // ("Incompatible mods found!"), con el usuario ya instalados los
            // dos a mano sin ningún aviso previo del launcher.
            let already_installed = self
                .installed_info(request.instance_name, request.kind)
                .await?;
            if let Some(conflict) = already_installed.iter().find(|i| {
                i.project_id
                    .as_deref()
                    .is_some_and(|pid| conflicts_with(request.project_id, pid))
            }) {
                let conflict_name = conflict
                    .title
                    .clone()
                    .unwrap_or_else(|| conflict.filename.clone());
                return Err(format!(
                    "Este mod no es compatible con \"{conflict_name}\", que ya tienes instalado — son motores de renderizado alternativos, no pueden convivir. Retira uno de los dos antes de instalar el otro."
                ));
            }
            super::installed::projects_from_info(&already_installed)
        } else {
            self.installed_projects(request.instance_name, request.kind)
                .await
        };

        let ctx = InstallContext {
            request: &request,
            installed: &installed,
        };
        let mut seen = HashSet::new();
        self.install_recursive(&ctx, request.project_id, request.version_id, 0, &mut seen)
            .await
    }

    // Resolve pinned builds and dependencies against the actual engine before writing any JARs.
    // The client-only fallback dependency list must never be used on a dedicated server.
    pub(crate) async fn server_build(
        &self,
        project_id: &str,
        version_id: Option<&str>,
        mc: &str,
        engine: &str,
    ) -> Result<ContentVersion, String> {
        if project_id.is_empty()
            || !project_id
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
        {
            return Err("Identificador de proyecto inválido".into());
        }
        let project = self.project_detail(project_id).await?;
        if !project.server_supported {
            return Err(format!(
                "{} no declara compatibilidad con servidores",
                project.title
            ));
        }
        let versions = self
            .provider
            .list_versions(&project.project_id, mc, Some(engine))
            .await?;
        versions
            .into_iter()
            .find(|v| {
                v.project_id == project.project_id
                    && version_id.is_none_or(|id| v.id == id)
                    && !v.files.is_empty()
                    && v.files.iter().all(|file| {
                        file.filename.to_ascii_lowercase().ends_with(".jar")
                            && !super::filesystem::is_unsafe_filename(&file.filename)
                    })
            })
            .ok_or_else(|| {
                format!(
                    "No hay una versión compatible de {} para {engine} {mc}",
                    project.title
                )
            })
    }

    async fn install_server(&self, req: &InstallRequest<'_>) -> Result<(), String> {
        let installed = self.installed_projects(req.instance_name, req.kind).await;
        let mut plan: Vec<ContentVersion> = Vec::new();
        let mut pending = vec![(
            req.project_id.to_string(),
            req.version_id.map(str::to_owned),
            0u8,
        )];
        while let Some((project, pin, depth)) = pending.pop() {
            if let Some(old) = plan.iter().find(|v| v.project_id == project) {
                if pin.as_ref().is_some_and(|id| *id != old.id) {
                    return Err("Dependencias de servidor incompatibles".into());
                }
                continue;
            }
            if depth > MAX_DEPENDENCY_DEPTH || plan.len() >= 128 {
                return Err("Demasiadas dependencias de servidor".into());
            }
            if depth > 0 && pin.is_none() && installed.contains_key(&project) {
                continue;
            }
            let version = self
                .server_build(&project, pin.as_deref(), req.mc_version, req.loader)
                .await?;
            for dep in required_dependencies(&version) {
                let id = self
                    .dependency_project_id(dep)
                    .await?
                    .ok_or("Dependencia requerida sin proyecto")?;
                pending.push((id, dep.version_id.clone(), depth + 1));
            }
            plan.push(version);
        }
        for version in plan.into_iter().rev() {
            let files = download_version_files(req.instance_name, &version, req.kind).await?;
            if let Some(old) = installed.get(&version.project_id) {
                for file in old {
                    if !files.contains(file) {
                        remove_file(req.instance_name, req.kind, file).await?;
                    }
                }
            }
        }
        Ok(())
    }

    async fn install_recursive(
        &self,
        ctx: &InstallContext<'_>,
        project_id: &str,
        explicit_version_id: Option<&str>,
        depth: u8,
        seen: &mut HashSet<String>,
    ) -> Result<(), String> {
        let req = ctx.request;
        if depth > MAX_DEPENDENCY_DEPTH || !seen.insert(project_id.to_string()) {
            return Ok(());
        }

        let version = if let Some(vid) = explicit_version_id {
            self.provider.get_version(vid).await?
        } else {
            match self
                .latest_version(
                    project_id,
                    req.mc_version,
                    req.kind.loader_filter(req.loader),
                )
                .await?
            {
                Some(v) => v,
                None => {
                    tracing::warn!(
                        "No hay versión de {project_id} compatible con {}/{}, se omite",
                        req.mc_version,
                        req.loader
                    );
                    return Ok(());
                }
            }
        };

        // Una dependencia que el usuario ya tiene (de cualquier versión) no se
        // vuelve a bajar: antes se instalaba otra build al lado y el mod quedaba
        // duplicado — el loader se queja de "duplicate mod" y la lista lo muestra
        // dos veces. Solo se pisa si la dependencia exige una versión puntual.
        if depth > 0
            && explicit_version_id.is_none()
            && ctx.installed.contains_key(&version.project_id)
        {
            return Ok(());
        }

        emit(AppEvent::DownloadProgress {
            task: format!("{}:{}", req.kind.subdir(), version.name),
            stage: "downloading".into(),
            item_current: 0,
            item_total: 1,
            bytes_current: 0,
            bytes_total: 0,
            current_item: Some(version.name.clone()),
        });
        let new_files = download_version_files(req.instance_name, &version, req.kind).await?;

        // Si ya había OTRA build de este mismo proyecto instalada (incluye sus
        // `-sources.jar` de instalaciones viejas), se saca: instalar otra
        // versión de un mod es reemplazar, no sumar un segundo jar.
        if let Some(old_files) = ctx.installed.get(&version.project_id) {
            for old in old_files {
                if !new_files.contains(old) {
                    let _ = remove_file(req.instance_name, req.kind, old).await;
                }
            }
        }

        let mut had_required_dep = false;
        for dep in required_dependencies(&version) {
            let Some(dep_project) = self.dependency_project_id(dep).await? else {
                continue;
            };
            had_required_dep = true;
            Box::pin(self.install_recursive(
                ctx,
                &dep_project,
                dep.version_id.as_deref(),
                depth + 1,
                seen,
            ))
            .await?;
        }

        for dep_project in self
            .supplementary_dependency_projects(project_id, had_required_dep)
            .await
        {
            Box::pin(self.install_recursive(ctx, &dep_project, None, depth + 1, seen)).await?;
        }

        Ok(())
    }
}
