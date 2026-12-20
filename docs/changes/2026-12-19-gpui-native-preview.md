# TFL Client — GPUI Native Preview

Rama experimental: `feat/gpui-native`. Base: `feat/frontend-reimagined`, commit
`1c9b1fc196a0415162d0fdc039921c65873b1897`, que culmina la publicación de 0.16.0-rc.8.
No se modifica main, el updater firmado ni los recursos de la versión publicada.

## Qué se implementa

- Ejecutable propio en `native/`, con GPUI 0.2.2 y GPUI Component 0.4.2 para campos de entrada;
  sin activar su WebView opcional. Workspace independiente.
- Ventana nativa, navegación, inicio, biblioteca, creación de instancias, ajustes, cuenta local y Microsoft (sesión temporal),
  actividad y consola reciente, temas claro/oscuro/OLED y acentos. La home utiliza
  una escena existente del repositorio, renderizada de manera nativa.
- Reutilización de `aqua` para Java, Minecraft y loaders y `launchwerk`/`zellkern` para procesos.
  El backend corre en Tokio fuera del hilo de render; el UI recibe eventos acotados y progreso real.
- Perfil aislado, persistencia de ajustes y manifiestos compatibles con el formato RC8, bloqueo
  de segunda instancia de la vista previa, validación de nombres, pruebas de persistencia.
- Vanilla/Fabric/Quilt; Forge/NeoForge con versión de loader explícita. La compatibilidad de
  lanzamiento de cada combinación debe probarse en Windows.
- Build/test Windows x64 y comprobación de dependencias normales sin Tauri/Wry/WebView2.
  El artefacto contiene el ejecutable, licencia, lockfile resuelto por CI y SHA256.

## Ejecutar

En Windows x64 con rustup y VS Build Tools (MSVC y Windows SDK):

```powershell
cd native
cargo run --release
cargo test --release
```

Se usa el toolchain fijado del repositorio. El primer build genera `native/Cargo.lock`;
conservar el lockfile de una compilación exitosa antes de fijar una release reproducible.
El workflow no publica releases ni instala nada en el perfil normal.

Perfil experimental: `%LOCALAPPDATA%\TFLClient-GPUI-Preview`.
Los usuarios de RC8 deben conservar su instalación normal para usar cualquier función no migrada.
No copiar/mover los datos de producción al perfil experimental.

## Contrato de migración

| Área | Estado de implementación | Cierre requerido |
|---|---|---|
| Ventana y UI nativa | Implementada, pendiente build y revisión visual | Win x64, layout y DPI 100/150/200% |
| Instancias | Crear/listar/editar nombre y memoria/abrir carpeta/archivar de forma reversible, guardar compatible | Duplicar, recuperar archivo por UI, importación, iconos |
| Launchwerk/Aqua | Adaptador directo y gestión de proceso | Verificar ejecución real, errores, cancelación, Java, todos los loaders |
| Cuenta | Local y Microsoft mediante código de dispositivo en navegador, sesión temporal | Verificar Microsoft real, aislamiento de almacén seguro, sesiones persistentes y cambio de cuentas |
| Descargas | Progreso real, errores, cancelación cooperativa de Aqua y entre etapas | Reintento, recuperación al reiniciar, cola y cancelación de procesos de instalación externos |
| TFL Selection | No migrado | Catálogo firmado, integridad, reparación, identidad, instalación |
| Mods/contenido | Gestión local de JAR/ZIP con selector nativo, activar/desactivar y archivar | Modrinth/CurseForge, dependencia, rollback, export/import, detalles, validación de compatibilidad |
| Servidores y mundos | No migrado | Consola interactiva, tareas, copias, EULA, permisos, túneles |
| Experiencia | Reconstrucción RC8, modos Modern/Pixel, temas, acentos, escena animada nativa y modelo 3D | Validar visualmente, animaciones de personaje, skins/capas reales, traducciones, accesibilidad, menús y diálogos |
| Plataforma | Vista previa Windows | Instalador firmado, shortcuts, tray, updater, macOS/Linux |
| Seguridad | Perfil aislado, sin secretos almacenados | Auditoría de permisos, credenciales, rutas y ejecución concurrente |
| Rendimiento | Sin WebView por diseño | Comparar RAM, CPU en reposo, arranque, min/restore y frametime con RC8 |

No se declara paridad, compatibilidad universal ni mejoras porcentuales de rendimiento
hasta medirlas. El workflow comprueba el arranque de una ventana, no el funcionamiento
de Minecraft ni los flujos de juego. Pruebas reales adicionales son necesarias.

## Siguiente paso

Separar los módulos de `src-tauri/src/services` y `core` de AppHandle/comandos/IPC,
pasando a interfaces comunes de eventos, apertura de archivos/enlaces, auth y preferencias.
Migrar funcionalidad detrás de esas interfaces para evitar mantener dos backends distintos.
No se debe ligar la UI nativa a un runtime Tauri oculto ni a un servidor HTTP local.



## RC8 visual parity pass

The initial native shell was only a functional proof, not a visual target.
Frontend Reimagined RC8 at `1c9b1fc196a0415162d0fdc039921c65873b1897`
is the visual contract. The native shell now uses the RC8 rail (86 px), title
bar (56/44 px), compact library cards (60 px; minimum 300 px; split play
target), settings navigation, character workspace, and instance header/tabs.
Dark, light, OLED, Modern and Pixel share geometry; the Pixel frame is painted
from the original stepped corner/bevel coordinates, and appearance has the RC8
accent palette and persistent home component toggles. Hiding all three feed
widgets expands the lobby without leaving a blank side panel.

The original Dusk still and Eldervale 4.1 scene geometry and colour palette
are reused. Eldervale is animated in Rust with the original 80-second day/night
cycle, reflections, waves, cloud shapes, flags and wind. The build-time
generator extracts indexed layers from the original owned asset; the launcher
itself has no JS, browser, or canvas runtime. Frame production is bounded to
Home, runs away from the UI thread with at most one frame in flight, and
releases old GPU textures. A native textured cuboid renderer replaces
the flat Steve approximation, with mouse rotation in Studio. RC8’s original
name-derived offline skin atlas is generated natively rather than using Steve
as a generic substitution. The original
Inter and Nunito fonts and the original engine icon assets are packaged.
The RC8 hardware inventory provider is reused, outside the render path, with
its existing bounded GPU lookup and cache; the widget queries only while visible.

These ports still require Windows screenshot review and real-user testing.
Some visual features are incomplete, including skin/cape fetching, exact pose
and motion, theme details of inputs, dialogs, keyboard and accessibility.
The remaining feature adapters are documented in the migration table above.

A reproducible screenshot workflow captures the active RC8 React frontend and
the actual Windows GPUI window separately on matched 1280x820 test fixtures.
The React reference is a build-time QA tool only, not part of the native
executable. Screenshots are evidence for iteration, not an assertion of
pixel-perfect parity. The native fixture refuses backend commands and is only
enabled by the explicit TFL_GPUI_VISUAL_FIXTURE environment variable.
