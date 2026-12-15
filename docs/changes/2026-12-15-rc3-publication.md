# TFL Client 0.16.0-rc.3

- Integra íntegramente los commits de `codex/rc-validation-fix` hasta `1b21d15000b50c62460cc1560941d54ae18bac01`. CI de ese commit: frontend, Rust, UI Chromium y aceptación Windows aprobados; macOS cancelado sin evidencia suficiente para identificar la causa.
- Conserva tags anteriores sin moverlos. Alinea los cuatro metadatos de versión y añade notas RC3.
- Mantiene Quality Gate y matriz de paquetes firmados. Usa CoreGraphics/NSRunningApplication para comprobar ventana y solicitar cierre en macOS sin depender de System Events; usa Openbox y wmctrl bajo Xvfb para solicitar cierre normal de Linux. Ninguna de estas nuevas pruebas se afirma superada antes de ejecutar Actions.
- La publicación exige el éxito de toda la matriz, verificación criptográfica, prueba del updater y manifest completo. El canal estable no se promociona.
- Las limitaciones de migración de perfiles reales, motores de servidor y firma/notarización macOS siguen documentadas.
