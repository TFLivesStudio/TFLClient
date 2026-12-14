# Release Candidate 2 — correcciones de validación

La primera RC no llegó a publicarse. Se conserva su tag como registro del intento y se prepara una versión superior.

- Se corrige YAML de Windows Preview sin omitir pruebas.
- Los addons declarativos API 1 con un mínimo prerelease abierto pueden continuar en series posteriores; rangos exactos, acotados, API y permisos siguen estrictos. Se añade una prueba de límites.
- CI migra el conjunto de pruebas visuales al contrato React aprobado: seis suites de preview (instancias, biblioteca, Pixel, idiomas, animaciones y layouts), más recorridos de navegación, autenticación, addons, MCP, consola y escenas. Se conservan los scripts históricos del frontend anterior; no se declara que pasen sobre React. Se reemplazan comprobaciones de componentes retirados (cuadrícula antigua, materiales configurables, escenas antiguas) por las de sus sustitutos. Las comprobaciones de seguridad Rust, auditorías, instalación nativa y firma continúan siendo obligatorias.
- Se mantienen todas las compuertas de publicación coordinada. El tag RC2 se creará mediante el workflow autorizado, sin mover el tag anterior.

La ejecución remota debe confirmar los resultados. No se afirma una migración completa de todas las pruebas históricas ni aceptación manual multiplataforma.
