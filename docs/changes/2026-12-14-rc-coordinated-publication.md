# TFL Client 0.16.0-rc.1: validación y publicación coordinadas

## Alcance

Preparación de `v0.16.0-rc.1` sobre `feat/frontend-reimagined`, en el HEAD técnico
`b88fb5aba798963b3e4e6d9fabb5b336e6dc1096`. Esta preparación no publica una
estable, no fusiona con `main` y no cambia el identificador de aplicación, las
rutas de datos, la clave pública del updater ni sus endpoints.

## Cambios

- Se alinearon `package.json`, `src-tauri/tauri.conf.json`,
  `src-tauri/Cargo.toml` y la entrada del crate en `Cargo.lock` con
  `0.16.0-rc.1`.
- Se añadieron notas de release completas y breves, con las limitaciones de
  validación conocidas en Technical Hardening.
- Los tags `-rc.*` ya no reciben una release ni suben paquetes desde cada runner
  de la matriz. Los jobs compilan Windows, Linux y macOS en paralelo, validan
  cada paquete en el runner nativo y almacenan los paquetes firmados como
  artifacts de la ejecución.
- El job coordinador exige los tres artifacts, verifica cada firma con la clave
  pública versionada, valida nombres y metadatos de formatos, exige las ocho
  entradas de `latest.json`, limita sus URLs a assets preparados del tag y
  genera sumas SHA-256.
- El coordinador reutiliza el updater smoke: verifica el paquete inicial,
  rechaza un paquete alterado sin modificar la instalación ni un sentinel de
  perfil, y aplica el paquete candidato. Después crea o actualiza la release en
  borrador y comprueba los digests de GitHub. Solo entonces la cambia a
  prerelease publicada y comprueba que `releases/latest` siga apuntando a la
  estable anterior.
- Las betas anteriores conservan su ruta automática y las estables conservan
  su preparación actual en borrador con promoción manual.
- Los checks nativos RC contemplan instalación NSIS, WebView2 y apertura/cierre
  en Windows; metadatos e instalación DEB, extracción RPM y AppImage con
  WebKitGTK/Xvfb en Linux; y DMG, `app.tar.gz`, codesign disponible y apertura/
  cierre en macOS 15 Apple Silicon. Comprueban recursos de frontend, MCP y
  licencias dentro de los paquetes.
- El chequeo RPM compara la versión semver prerelease en la representación del
  formato (`~rc.1`); conserva los nombres originales de los paquetes.

## Validación local y traslado

- El agente original informó que pasaron las comprobaciones de versión,
  notas y sintaxis YAML, además de seis pruebas de notas; no ejecutó las
  suites completas por falta de Bun y Cargo.
- Se trasladó la preparación desde el patch local al repositorio por GitHub
  API, manteniendo los cambios de versión y publicación. Se conservan las
  compuertas frontend y Rust en todos los tags, sin saltarlas por el mensaje
  del commit. Se añade la descarga de iconos al empaquetado oficial.
- Se corrigen la ruta absoluta del RPM para extracción, nombres de sidecar
  con o sin triple de destino, aislamiento de perfil y validación de URLs.
- El lanzamiento y publicación requieren que Actions termine correctamente.
  No se afirma que las pruebas nativas hayan pasado antes de su ejecución.

## Límites que se mantienen

- Las pruebas de perfil existentes cubren fixtures sintéticos de preferencias
  y grupos de `0.15.4` y `0.15.5-beta.1`; falta recorrer perfiles completos con
  cuentas, mundos, instancias y copias de seguridad.
- Algunos motores de servidor, planes por versión, recuperación y cancelación
  completa necesitan pruebas manuales con perfiles de prueba.
- No se probarán credenciales personales ni perfiles de producción.
- macOS permanece ad-hoc; no se afirma notarización, Developer ID ni Intel.
