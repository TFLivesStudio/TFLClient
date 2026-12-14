# TFL Client · Revisión técnica del 14 de diciembre de 2026

Rama `feat/frontend-reimagined`, base visual `795c43a`. La comparación inicial con main abarcó 384 archivos modificados. Se priorizaron las fronteras de descarga, almacenamiento e IPC. La revisión es parcial y la rama sigue en evaluación. Se conserva la versión actual.

## Cambios y alcance de las pruebas

- **CurseForge.** El registro por instancia `.tfl-curseforge.json` conserva proyecto, versión, hash, tamaño y dependencias. La sustitución desde Versiones prepara el archivo antes de reemplazar el anterior y prevé reversión. Se verifica la compatibilidad y se exigen dependencias obligatorias registradas y activas. Las opcionales quedan a elección del usuario. Se comprueban incompatibilidades en ambos sentidos. La clave se limita a la API. Se mantiene la descarga manual cuando el autor restringe la distribución. Diez pruebas aisladas con sustitutos de Tauri cubrieron el proveedor, registro y descarga. Faltan API autorizada en vivo, reconocimiento entre proveedores, actualización masiva y resolución automática de dependencias.
- **Exportación.** Un JAR desconocido podía copiarse en overrides. El exportador exige coincidencia de hashes, tamaño y URL HTTPS admitida para referencias de Modrinth. Bloquea contenido sin procedencia admitida e informa del motivo. Limita rutas, profundidad, cantidad, tamaño y configuración UTF-8. Serializa mutaciones y prepara el ZIP antes de la sustitución. Revisar los archivos de configuración por posibles datos privados antes de compartirlos. El diálogo permite cancelar antes de empezar. Falta cancelación durante el trabajo y probar el ciclo completo de sobrescritura, fallo y reimportación en Windows.
- **Servidores.** El catálogo y la instalación distinguen contenido de servidor, versión, loader y dependencias. Se exige detener el servidor antes de modificarlo. Seis pruebas aisladas cubrieron funciones auxiliares. MCJars restringe orígenes y redirecciones, nombres, destinos reservados, EULA y expansión acumulada. Los pasos de descarga pueden comprobar SHA-512, SHA-256 o SHA-1 si el plan aporta el valor. Sin hash confiable el tamaño solo comprueba longitud. Falta validar planes reales, bibliotecas, argumentos, cancelación y recuperación por distribución.
- **Persistencia.** Se corrigió la recuperación de preferencias de ilustraciones. Fixtures sintéticos de 0.15.4 y 0.15.5-beta.1 comprueban preferencias, grupos e identificadores. Falta actualizar perfiles completos con cuentas, mundos, copias y Selection.
- **Rendimiento.** El reloj de animación usa la marca de tiempo del frame. El temporizador de respaldo pasa de 40 a 100 ms con frames activos, de 25 a 10 activaciones nominales por segundo. Conserva 40 ms ante bloqueo. Home evita consultas de servidores cuando se ocultan ambos accesos. Falta perfilar CPU, RAM y GPU en uso real y minimizado.

## Disponibilidad por motor

| Motor             | Gestión de contenido                  | Evidencia y límites                                                        |
| ----------------- | ------------------------------------- | -------------------------------------------------------------------------- |
| Vanilla           | Sin mods ni plugins                   | Arranque aislado del JAR oficial 1.21.1 con Java 21 hasta EULA sin aceptar |
| Paper             | Plugins                               | Arranque directo 1.21.4 build 232 hasta EULA                               |
| Purpur            | Plugins                               | Arranque directo 1.21.4 build 2416 hasta EULA                              |
| DivineMC y Leaf   | Plugins                               | Validación de reglas, falta arranque por motor                             |
| Folia             | Plugins con compatibilidad explícita  | Falta prueba real por plugin                                               |
| Fabric            | Mods de servidor                      | Arranque directo 1.21.1 hasta EULA                                         |
| Forge y NeoForge  | Mods de servidor filtrados por loader | Falta instalación y arranque por versión                                   |
| Mohist y Arclight | Gestión de mods y plugins bloqueada   | Falta acreditar capacidades por distribución y versión                     |

Vanilla se ejecutó directamente fuera del launcher. El JAR de 51 627 615 bytes coincidió con el SHA-1 oficial `59353fb40c36d304f2035d51e7d6e6baa98dc05c`. La parada por EULA delimita la prueba.

## Integración externa y correcciones tras CI

Se consultaron el catálogo y el plan latest de MCJars para Fabric, Forge, NeoForge, Arclight, Leaf y DivineMC 1.21.1, Mohist 1.20.2 y Folia 26.3. En los ocho casos coincidieron tipo, versión, UUID del catálogo y tamaño descargado. Se verificaron CRC y Main-Class, también en el JAR interno de los ZIP de Forge y NeoForge. Estas comprobaciones se hicieron fuera del launcher. Los ocho planes solo incluían tamaño junto a la ruta y URL.

Folia coincidió con el SHA-256 del objeto Paper. El JAR de Fabric coincidió byte por byte con la descarga oficial por SHA-256. Con Java 21 cargó Fabric Loader 0.20.1 y llegó al aviso de EULA sin aceptarla. No se ejecutaron los otros seis JAR de MCJars. Se añadió verificación del SHA-1 de Mojang y del SHA-256 de objetos Paper, además de restricciones en redirecciones de servidores directos. El primer Clippy detectó incompatibilidad de LowerHex con los resultados de digest. Se corrigió mediante hex::encode.

Se comprobaron también Paper y Purpur en directorios aislados con Java 21 y EULA desactivada. Se comprobó SHA-256 en Paper y MD5 en Purpur. El MD5 de Purpur solo sirve como control básico de corrupción.

En la segunda ejecución, la prueba de permisos del log intentó abrir el componente Svelte eliminado. Ahora inspecciona InstanceLogWindow.tsx y exige al menos seis comandos, manteniendo la igualdad exacta con los permisos concedidos. La prueba aislada pasó. También pasaron las seis suites de regresión en Chromium y las pruebas Rust del exportador, incluida la reapertura del ZIP y la limpieza tras un fallo de sustitución.

## Validación antes del envío

Instalación congelada con Bun 1.4.5, TypeScript, ESLint, Prettier y build Vite superados. Se normalizó el formato previo de la rama para cumplir Prettier y rustfmt. Pasaron los mismos 86 casos con Node y Bun, cuatro pruebas del CLI MCP y las referencias Chromium de instancias, biblioteca y Pixel. Bun audit indicó dos avisos moderados de minimatch 10.2.6 en herramientas de desarrollo de ESLint. Pendiente evaluar una actualización compatible.

Clippy y las pruebas completas de Rust quedaron bloqueadas localmente por la ausencia de glib-2.0.pc. Consultar CI y Windows Preview del commit para los resultados remotos. Los pushes de esta rama ejecutan los trabajos frontend y Rust de CI junto con la preview React. Las comprobaciones de PR y main se conservan.

## Seguimiento de CI

En `d69e4aa` pasaron 345 pruebas del workspace (cuatro omitidas por configuración), el caso adicional de exportación e importación de Paper, MCP por stdio y las seis suites de Chromium. La prueba nativa comprobó la ventana visible del launcher por proceso y título, descartando la ventana auxiliar de instancia única. La medición de animaciones de WebView2 quedó inconclusa en la detección del objetivo CDP.

Cargo audit detectó tres vulnerabilidades en serde_json 1.0.151. Se actualiza únicamente esa entrada del lockfile a 1.0.157, verificando el SHA-256 del paquete contra el índice de crates.io. Los cambios del lockfile también disparan la preview para comprobar el ejecutable con las versiones bloqueadas.

## Comprobaciones pendientes para el propietario

- [ ] Probar inicio Microsoft, renovación, cierre de sesión y modo offline en perfil de prueba. Confirmar que las credenciales quedan fuera de logs y exportaciones.
- [ ] Duplicar, importar, reparar Selection y restaurar una copia. Comparar mundos, identificadores y preferencias tras reiniciar.
- [ ] Instalar y actualizar contenido directo y manual autorizado. Probar dependencias ausentes, hash incorrecto y archivo desactivado.
- [ ] Exportar un pack conocido, reimportarlo y comprobar rechazo de un JAR desconocido sin alterar el destino anterior.
- [ ] Probar instalación interrumpida, consola, parada, reinicio y backups en cada motor habilitado. La aceptación de EULA corresponde al usuario.
- [ ] Revisar Modern y Pixel en los tres temas, Home sin paneles, personaje y capa. Comparar consumo en reposo, minimizado y tras reabrir.
- [ ] Completar pruebas de addons, permisos, MCP, actualizador firmado y lanzamiento real de los loaders antes de considerar una publicación estable.
