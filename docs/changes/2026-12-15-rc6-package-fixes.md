# RC6 — comprobaciones contra los paquetes reales

Se inspeccionó el artifact Linux firmado de RC5 (run 49596286776, artifact 16911075447). El DEB contiene `usr/bin/tflclient`, `usr/bin/tflclient-mcp` y `usr/lib/tflclient/mcp-licenses`. La prueba anterior exigía una barra inicial en la salida de dpkg-deb; el archivo estaba presente. La cabecera RPM contiene VERSION=0.16.0-rc.5, ARCH=x86_64, y los ejecutables bajo /usr/bin. Se validan archivos extraídos y las dos representaciones admitidas de versión sin relajar la coincidencia de versión.

Los builds de RC empiezan junto a CI, no después. El coordinador exige el éxito de ambos y mantiene las pruebas nativas de todas las plataformas, verificación de firmas, prueba del updater y promoción coordinada. Se evita repetir CI y Windows Preview en el push de preparación del tag, puesto que el workflow del tag ejecuta las comprobaciones completas.

RC5 superó las comprobaciones de frontend, Rust, UI y Windows. Su job macOS fue cancelado sin pasos ni logs disponibles; no se atribuye una causa no verificada. El nuevo pipeline reduce la espera antes de solicitar runners y permite reintentar únicamente trabajos fallidos.

No se modifica main, el canal estable, las claves, el código del launcher ni los tags anteriores. La disponibilidad de RC6 solo se confirma tras la publicación.
