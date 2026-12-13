# Pulido visual de Reimagined · 13 de diciembre de 2026

Base `8ecb35d537fad411de876e1775fb33b47a21d585` de `feat/frontend-reimagined`. Versión de publicación pendiente. Se mantienen el diseño de Inicio, el visor y la capa, los logos y la versión del producto.

## Observaciones y correcciones

| Superficie y escenario | Evidencia y resultado local |
| --- | --- |
| Biblioteca, Modern y Pixel, 1366×820 | En Modern se leyeron 135,18 y 133,65 px en llamadas consecutivas. En el mismo fotograma las tres tarjetas compartían offsetTop 70 y la traslación estaba en la página. Tras esperar fuentes y animación, las tres quedaron en y=129 en ambos estilos. Se mantiene el umbral menor de 1 px. Capturas en `artifacts/library-reference/`. |
| Instancias cliente y servidor, claro y oscuro, 800×600 y 1366×768 | El título heredaba blanco en claro. Ahora usa el color del tema. Las pestañas usan varias filas cuando hace falta. Se ajustaron el ancho de navegación de ajustes y el formulario de nombre. |
| Mods, recursos, shaders, plugins y modpacks | La búsqueda Pixel perdía borde y fondo. El control de ordenación de modpacks ocupaba la columna central de una cuadrícula de tres con solo dos controles. Se corrigieron los campos, la selección de proveedor, las acciones con borde y la categoría repetida. A 800 px CurseForge reservaba dos columnas y dejaba 51 px al texto. Se verifica que el título no invada las acciones en `artifacts/instance-reference/`. |
| Creación e importación, servidores, Personajes, cuentas, avisos y ajustes | Se probaron diálogos con IPC simulado, tarjetas, formularios y estados vacíos. Se agruparon las acciones de navegación bajo los motores de servidor. La prueba de importación devuelve la lista vacía del contrato en lugar de null. Se añadieron versiones simuladas para acceder a configuración. |
| Barra y selector de idioma | Configuración se recortaba en español. Se ajustaron el espacio interior y la tipografía. Después de usar el ratón, Headless UI ignoraba el clic sintético de Enter. Se usa la ruta de teclado de la lista. Pasaron apertura, Escape, End, selección y cambio de diez idiomas en `artifacts/reimagined-languages/`. |
| Inicio y consola | La comprobación de maximizado podía aceptar el búfer inicial. Ahora espera crecimiento real antes de medir. DPR 1 pasó de 518×754 a 882×1284 y DPR 2 de 777×1131 a 1201×1748. Se mide el contraste tras la transición de 170 ms manteniendo 4,5 como mínimo. Pasaron las cuatro geometrías de consola. Evidencia en `artifacts/reimagined-layout/`. |

## Verificación y límites

- Bun 1.4.5 con lockfile congelado, check y build de producción correctos. Pasaron 14 pruebas de personaje y 10 de idiomas y layout internacional. Vite advierte sobre el tamaño del paquete y la importación estática y dinámica de ContentExplorerView. Revisar en Technical Hardening.
- Playwright 1.57 con Chromium 143 en Linux. Se compararon controles, medidas y capturas con datos iguales en ambos estilos, incluidos los paneles principales a 1920×1080. Se usó el visor de respaldo en los recorridos y WebGL en las pruebas de movimiento y tamaño. Los recorridos exploratorios se guardan localmente bajo `artifacts/`. Las seis suites del workflow conservan sus carpetas y se ejecutan aun si falla una de ellas. El paso final falla si se acumuló cualquier error.
- Las pruebas con fixture no validan servicios externos, autenticación, lectura de archivos reales ni instalación efectiva. El resultado de Windows, WebView2 y el ZIP debe verificarse en Actions para el SHA publicado. Estos resultados no se deducen de Chromium en Linux. No se ha publicado una versión.
