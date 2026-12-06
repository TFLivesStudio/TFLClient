# TFL Client Frontend Reimagined

Corte experimental de la rama `feat/frontend-reimagined`, basado en `338175a931134bb30dd57eb4c6cc4166f73492fb`. La transición de Svelte a React está en curso. Instalar, ejecutar y actualizar Minecraft siguen usando los contratos IPC de la base.

## Cambios

- React monta la aplicación, la navegación del shell, la barra de título, Inicio y su banner, Biblioteca, Explorar, Servidores y la coordinación de diálogos. Vite genera `build/index.html` directamente, con las rutas públicas y el puerto de Tauri existentes. SvelteKit y su adaptador estático salieron de la cadena de compilación.
- Biblioteca incorpora búsqueda, filtros, acciones cercanas y artes por versión. Servidores incorpora acceso directo a creación y conexión. Estudio de personaje tiene un acceso propio en la barra lateral.
- El lanzador usa el mismo estado de instancias, cuenta, preferencias y operaciones desde ambas tecnologías. Una proyección de solo lectura conecta Zustand con el estado anterior. El adaptador desmonta cada componente anterior y actualiza sus props en su contenedor original.
- Los diálogos pesados se cargan bajo demanda. La carga preserva Escape y el aislamiento del fondo. Los flujos nativos siguen delegados a Rust.
- El [sistema de diseño](../experience/DESIGN.md) define el material de la barra de herramientas, sus alternativas sólidas, la separación de fondo global y banners y el perfil Automático.

## Matriz de migración y paridad

| Área                                                                           | Implementación en esta rama                                                                                                       | Evidencia                                                      |
| ------------------------------------------------------------------------------ | --------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------- |
| Inicio, banner, Jugar, notificación de múltiples instancias, barra de título   | React, con paneles secundarios y visor existente montados mediante adaptador                                                      | Inicio, tamaño mínimo, iconos, actividad y escenas en Chromium |
| Biblioteca, filtros, vistas, colecciones y lanzamiento directo                 | React, con el mismo orden y persistencia                                                                                          | Smoke, estilo Pixel y navegación                               |
| Explorar, importación, TFL Selection y contenido contextual                    | Entrada React. Instalación, importación y fichas mantienen sus componentes anteriores                                             | Selección e instalación con IPC simulado                       |
| Servidores                                                                     | Espacio React. Conexión, preparación, consola y archivos siguen en los componentes existentes                                     | Filtro, apertura, conexión y estados de fixture                |
| Ajustes, escenas, personalización, cuentas y personaje                         | Flujos existentes cargados desde React. Se añadió Automático a Apariencia                                                         | Búsqueda y estados de ajuste, teclado, visor y perfiles        |
| Detalle de instancia, Mods, Resource packs, Shaders, mundos, copias y capturas | Componentes existentes dentro del shell React                                                                                     | Suites de espacios de trabajo y banners                        |
| Descargas, notificaciones, addons, MCP, logs y actualizador                    | Se conservó el despacho y la API existente. La ventana de log utiliza el mismo `index.html` y conserva su detección independiente | Pruebas de navegador y unitarias según la matriz de QA         |
| Tauri, Rust, instaladores, firma y datos persistidos                           | Configuración de empaquetado, IPC y código Rust conservados                                                                       | Compilación de depuración y pruebas de Rust en Linux           |

## Dependencias incorporadas

| Paquete                         | Versión resuelta | Licencia declarada | Uso                                                                          |
| ------------------------------- | ---------------- | ------------------ | ---------------------------------------------------------------------------- |
| React y React DOM               | 19.3.1           | MIT                | Render y gestión de la interfaz migrada                                      |
| Zustand                         | 5.1.0            | MIT                | Proyección de estado a React                                                 |
| Lucide React                    | 0.564.0          | ISC                | Iconos para las vistas nuevas                                                |
| Tailwind CSS y complemento Vite | 4.3.5            | MIT                | Utilidades con alcance al código React, sin reiniciar los estilos existentes |
| Complemento React de Vite       | 6.3.1            | MIT                | JSX y recarga durante desarrollo                                             |

Se verificaron las licencias declaradas de estas dependencias directas. Los materiales, iconos de marca y banners toman los recursos existentes del repositorio. El estado anterior mantiene Svelte 5 y su compilador durante el resto de la migración. El proyecto conserva GPL-3.0-only.

La auditoría actualizó DOMPurify a 3.5.0 y Vite a 8.3.3. También actualizó cuatro dependencias transitivas dentro de los rangos autorizados. `bun audit --production` informó 0 avisos en 80 paquetes. La auditoría completa mantiene dos avisos de `minimatch` en la cadena de ESLint y typescript-eslint. Los rangos de esas herramientas no admiten la versión mayor corregida.

## Desarrollo y comprobación

```sh
bun install --frozen-lockfile
bun run check
bun run lint
bun run build
bun run release:version --check
node --test tests/unit/*.test.mjs
bun run preview --host 127.0.0.1 --port 1423
```

Las pruebas de navegador se ejecutan con `node tests/visual/reimagined.mjs` y las suites existentes. Instala Playwright fuera del proyecto y configura `PLAYWRIGHT_MODULE` y `VISUAL_URL` como en `.github/workflows/ci.yml`. Para la aplicación de escritorio usa `bunx tauri dev` tras instalar las dependencias de Tauri y su toolchain Rust fijada. La vista web necesita el entorno de prueba de IPC para probar las operaciones.

## Resultados

- Instalación con lockfile congelado, compilación, verificación de TypeScript, formato, lint y consistencia de versión completados. Svelte conserva ocho avisos de componentes heredados.
- 72 pruebas unitarias de frontend correctas tanto con Node como con Bun. Las suites del launcher en Chromium incluyen navegación, diálogo y foco, arranque con perfiles, fondos, editor de consola, apariencia Pixel, contenido, cuentas simuladas y addons. La [vista previa](../qa/frontend-reimagined/preview.webp) usa el frontend de producción con IPC simulado.
- Los crates Rust independientes aprobaron 59 pruebas. En `tflclient`, 250 aprobaron, 4 estaban marcadas como ignoradas y 1 de telemetría falló. El entorno carece de `/sys/class/net`, por lo que el proveedor de métricas de red no devolvió datos. El ejecutable Linux compiló con `cargo build --locked -p tflclient --features tauri/custom-protocol`. El intento de abrir el WebView quedó bloqueado por los permisos del socket de D-Bus en el entorno.
- El código Rust, sus manifiestos, los permisos de Tauri y las configuraciones de instaladores y firma son los de la revisión base. Este corte no incluye instaladores nuevos.

## Svelte, React y Preact

Las medianas finales usan cinco pasadas intercaladas por runtime, en Chromium
143.0.7499.0 a 1280 × 720, con perfil Balanced y datos de IPC idénticos. Cada
pasada abrió un contexto nuevo. Se sirvió el build estático de producción y se
midió el momento en que Jugar quedó visible, el heap de JavaScript y la primera
apertura de Ajustes. El trabajo inactivo registra el tiempo de tareas de
Chromium durante 700 ms. La instalación completa en escritorio queda fuera
de esta comparación.

| Build                           | Inicio listo |   Heap JS | Trabajo inactivo | Primera apertura de Ajustes | JavaScript emitido, gzip |
| ------------------------------- | -----------: | --------: | ---------------: | --------------------------: | -----------------------: |
| SvelteKit de main               |       169 ms | 10,08 MiB |        111,76 ms |                       84 ms |                416,8 KiB |
| React y Svelte heredado         |       200 ms | 10,99 MiB |        105,61 ms |                      119 ms |                483,7 KiB |
| Preact compat y Svelte heredado |       447 ms |  8,93 MiB |        112,02 ms |                       94 ms |                426,8 KiB |

La cifra en gzip suma todos los archivos JavaScript emitidos y comprimidos por
separado, incluidos los módulos diferidos. La base de main conservó su propio
lockfile. React y Preact usaron el mismo frontend y la misma versión de Vite.
El build experimental se creó con Preact 10.29.8 instalado fuera del proyecto y
alias por coincidencia exacta para `react`, `react-dom`, `react-dom/client` y
ambos runtimes JSX.

La primera medición mostró una mediana de 375 ms al abrir Ajustes en React con
Balanced. Ajustes ahora monta su UI al resolverse su módulo, con carga visible
y captura de foco durante la espera. En la repetición la mediana quedó en
119 ms. Véanse las [muestras individuales](../qa/frontend-reimagined/comparison.json).

Preact confirmó búsqueda, filtros, apertura de Ajustes, despacho de lanzamiento
simulado, Servidores, personaje y perfiles en el flujo nuevo. Su menor tamaño
y heap coexistieron con mayor tiempo de arranque en Balanced. React sigue
siendo el runtime de la rama. El experimento queda fuera de las dependencias de
producción.

## Alcance pendiente

Aún quedan por portar el detalle de instancia, las herramientas de contenido, los ajustes, las pantallas de autenticación y el visor. La capa de montaje es temporal. Las pruebas con IPC simulado dejan pendientes el login real de Microsoft, el juego real, una actualización sobre archivos de usuario y la validación en WebView2, WKWebView y WebKitGTK. La rama mantiene React como implementación principal.
