# Dirección visual de TFL Client

TFL Client abre Minecraft y organiza todo lo que el jugador prepara antes de entrar. Inicio muestra un destino inmediato y un botón Jugar. Biblioteca, Explorar y Servidores tienen herramientas propias. La navegación principal permanece visible en ambos anchos de la barra lateral.

## Navegación y jerarquía

| Vista                | Composición                                                                                                                              | Acción primaria             |
| -------------------- | ---------------------------------------------------------------------------------------------------------------------------------------- | --------------------------- |
| Inicio               | Banner de la última instancia, versión, personaje y estado. Los paneles secundarios aparecen debajo según las preferencias.              | Jugar                       |
| Biblioteca           | Búsqueda y acciones arriba, filtros debajo y resultados en lista o cuadrícula.                                                           | Crear instancia             |
| Explorar             | TFL Selection ocupa el primer bloque. Los destinos de contenido compatible aparecen por instancia en Avanzado.                           | Abrir la biblioteca         |
| Servidores           | Espacio filtrado a instancias de servidor administradas. El diálogo de conexión conserva los servidores favoritos.                       | Crear servidor o conectarse |
| Estudio de personaje | Entrada directa en la barra lateral. La vista existente coloca el personaje junto a las operaciones de cuenta, skin y capa.              | Gestionar el personaje      |
| Ajustes              | La lista de categorías contiene el buscador. Cada búsqueda abre el ajuste exacto.                                                        | Editar el ajuste            |
| Instalador           | Las capturas mostraron tres estados separados de configuración, progreso y finalización. Se conserva el instalador actual en este corte. | Según el paso               |

La estructura toma de las capturas de LabyMod sus categorías estables, los controles junto al contenido y la separación entre configuración y progreso. Los componentes, el tono del azul, los iconos, el personaje y los banners son de TFL Client.

El shell y las vistas migradas comparten alineación entre título, herramientas y resultados. En 800 × 600 la barra se compacta mediante el umbral existente. Las herramientas pueden ocupar dos líneas y la lista conserva las acciones aun con nombres largos. Las etiquetas siguen disponibles para teclado y lectores de pantalla.

## Materiales

- `--tfl-panel` tiñe la superficie a partir del acento del usuario. `--tfl-panel-edge` y `--tfl-inner-light` definen el canto y el reflejo interior. La tarjeta se lee sobre un color estable. La cuadrícula dispone una capa de contraste sobre el banner.
- `data-tfl-material="toolbar"` emplea un desenfoque acotado y saturación del contenido posterior cuando el WebView lo admite. Glass con Experience aumenta la transparencia y el desenfoque. Matte, Pixel, Lite y la preferencia de desactivar desenfoque usan superficies sólidas.
- Los diálogos migrados de forma incremental siguen usando sus materiales compartidos. El estado de carga del diálogo bloquea la interacción con el fondo, permite Escape y devuelve el foco.
- Pixel usa bordes finos y relieve inferior. Las búsquedas usan un único marco alrededor del control. Los estados de foco conservan un contorno independiente.

## Escenas y perfiles

La escena dinámica se monta una vez debajo de la navegación y el contenido. El banner de Inicio y la miniatura de cada instancia se resuelven en la biblioteca de arte existente. Sus selecciones y el fondo global se guardan de forma independiente.

| Opción     | Política visual                                                                                                   |
| ---------- | ----------------------------------------------------------------------------------------------------------------- |
| Lite       | Superficies sólidas, animación decorativa detenida y personaje estático de inicio.                                |
| Balanced   | Perfil normal con composición y desenfoques selectivos.                                                           |
| Experience | Escenas y materiales de mayor fidelidad según el ajuste y las capacidades.                                        |
| Automático | Alterna entre Lite y Balanced. Reduce la calidad con Minecraft abierto, movimiento reducido o recursos limitados. |

Automático se guarda en las preferencias visuales. Su política usa procesadores lógicos, memoria aproximada si el navegador la expone, soporte de desenfoque y estado real del juego. El perfil manual subyacente conserva su valor. Seleccionar manualmente un perfil retoma el comportamiento tradicional. El resto de operaciones, incluidas descargas e IPC, sigue su ciclo de vida normal.

## Espacios de trabajo

Inicio centra la vista del personaje encima de la franja de instancia y Jugar. En ventanas anchas, los paneles de servidores, actividad y sistema forman una columna lateral. En compacto fluyen debajo de la vista principal.

Configuración y Estudio de personaje se abren desde la navegación principal con espacio propio para categorías, controles y vista previa. Las aperturas contextuales siguen disponibles donde el flujo necesita un diálogo. Servidores separa los guardados de las instancias locales. Seleccionar un servidor guardado rellena su dirección en el flujo de conexión.

Las [capturas de comprobación](../qa/frontend-reimagined/workspaces.webp) se obtuvieron con IPC simulado en Chromium a 800 × 600 y 1280 × 720.
