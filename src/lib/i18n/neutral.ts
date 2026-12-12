// Editorial presentation is intentionally independent of the public translation IDs.
// Preserve installed language addons, placeholders and user-generated content.
const spanish:Record<string,string>={
  "Override independiente del perfil de calidad: apaga animaciones/transiciones decorativas sin tener que bajar a Lite. Elegir Lite lo activa igual que siempre; esto te deja pedirlo a mano en Balanced o Experience.": "Desactiva las animaciones y transiciones decorativas sin cambiar el perfil de calidad. El perfil Lite activa esta opción automáticamente.",
  "Esta versión es anterior a 1.20.2 y no soporta conexión directa — el juego va a abrir normal, conectate a mano desde el menú de Multijugador.": "Esta versión es anterior a 1.20.2 y no admite la conexión directa. Inicia el juego y conéctate desde el menú Multijugador.",
  "¿Se sigue complicando la conexión? Vinculá una cuenta gratis de playit.gg (un click, sin tarjeta) y la dirección va a andar siempre, sin depender del router.": "Si no puedes establecer la conexión, vincula una cuenta gratuita de playit.gg para obtener una dirección de conexión sin configurar el enrutador.",
  "Si tu router soporta UPnP (la mayoría), TFL Client abre el puerto solo — copiás la dirección y listo, no hay que hacer nada más.": "Si el enrutador admite UPnP, TFL Client configura el puerto automáticamente. Copia la dirección de conexión.",
  "Aparece un botón para vincular una cuenta gratis de playit.gg — un solo click, una sola vez, nunca más hace falta repetirlo.": "Selecciona el botón para vincular una cuenta gratuita de playit.gg. Solo se requiere una vinculación.",
  "Esta dirección sirve para cualquiera, pero tu router no dejó abrirla sola: hay que abrir (port forward) el puerto {{port}} a mano — busca \"port forwarding\" + el modelo de tu router.": "Para permitir conexiones externas, configura manualmente la redirección del puerto {{port}} en el enrutador.",
  "Los mundos actuales se van a reemplazar por los de la copia del {{date}}. Antes se guarda una copia de cómo están ahora, por si te arrepentís.": "Los mundos actuales se reemplazarán con los de la copia del {{date}}. Se creará una copia de seguridad del estado actual antes de restaurar.",
  "Listo: los mods volvieron a la versión que tenían antes de actualizar.": "Se restauraron las versiones anteriores de los mods.",
  "Le pediste más RAM de la que tiene disponible tu compu — reduce el máximo en Ajustes.": "La memoria RAM solicitada supera la memoria disponible. Reduce el límite en Configuración.",
  "La JVM crasheó de forma nativa (no es un error de un mod puntual) — puede ser drivers de video desactualizados, o falta de RAM real de la compu. Java dejó un hs_err_pid*.log con el detalle en la carpeta de la instancia.": "La JVM presentó un error nativo. Puede deberse a controladores gráficos desactualizados o a memoria RAM insuficiente. Consulta el archivo hs_err_pid*.log en la carpeta de la instancia.",
  "El sistema operativo cortó el juego por falta de memoria RAM (no solo la asignada al juego — memoria real de la compu). Cierra otros programas o reduce la memoria máxima en Ajustes.": "El sistema operativo detuvo el juego por memoria RAM insuficiente. Cierra otras aplicaciones o reduce el límite de memoria en Configuración.",
  "Es la misma cuenta que estás por usar aquí — el multijugador puede fallar (no puedes estar en dos lados con el mismo jugador) y suma carga de CPU/RAM. ¿Igual quieres abrir esta también?": "Esta cuenta ya está en uso. Ejecutar dos instancias con la misma cuenta puede impedir la conexión multijugador y aumentar el consumo de CPU y RAM. ¿Deseas continuar?",
  "Es otra cuenta, así que no hay problema de \"mismo jugador\" — pero dos instancias a la vez pesan más en CPU/RAM y solo se puede jugar una por vez con una persona. ¿Igual quieres abrir esta también?": "Ejecutar dos instancias con cuentas diferentes aumenta el consumo de CPU y RAM. ¿Deseas continuar?",
  "Instalar un modpack agrega sus mods y configuración a esta instancia — no reemplaza lo que ya tenías. Quitarlo borra exactamente lo que trajo, nada más.": "La instalación de un modpack incorpora sus mods y archivos de configuración. Al desinstalarlo, solo se eliminan los archivos que incorporó.",
  "Todo al día": "Sin tareas pendientes",
  "Tu Home": "Página de inicio",
  "Artwork de instancia": "Imagen de la instancia",
  "Tus mundos. Tu próxima historia.": "Tus instancias de Minecraft",
  "Un espacio para todas tus aventuras.": "Administra tus instancias y colecciones.",
  "Encuentra tu siguiente aventura.": "Explorar contenido",
  "Contenido para tus mundos, seleccionado con intención.": "Contenido compatible con tus instancias.",
  "Tu identidad, en primer plano.": "Personalización del personaje",
  "Skins y capas de tu cuenta, con las mismas herramientas de siempre.": "Administra las skins y capas de tu cuenta.",
  "Preparando tu aventura": "Preparando la instancia",
  "Es bueno verte de nuevo": "Bienvenido",
  "Continúa tu historia": "Continuar jugando",
  "Cambia el filtro o crea una nueva aventura.": "Modifica los filtros o crea una instancia.",
  "Vista de tu skin. En Lite, puedes activar 3D manualmente.": "Vista previa tridimensional de la skin.",
  "Lite es estático. Balanced prioriza respuesta. Experience añade profundidad y movimiento.": "Los perfiles visuales ajustan los efectos decorativos y el rendimiento.",
  "Ajustes": "Configuración",
  "Cuenta offline": "Cuenta sin conexión",
  "Cuentas offline": "Cuentas sin conexión",
  "No hay descargas en ejecución.": "No hay descargas en curso.",
  "Cargando…": "Cargando…",
  "No encontramos instancias de Prism, MultiMC, PolyMC, CurseForge ni la app de Modrinth en las carpetas habituales.": "No se encontraron instancias de Prism, MultiMC, PolyMC, CurseForge ni Modrinth en las ubicaciones habituales."
};
const english:Record<string,string>={
  "Real samples every second while the process is running and the console is visible. Missing data leaves a gap. History remains after stopping, during this console session.": "Real samples every two seconds while the process is running and the console is visible. Missing data leaves a gap. History is retained during this console session.",
  "Still fighting with the connection? Link a free playit.gg account (one click, no card) and the address will always work, no router needed.": "If the connection fails, link a free playit.gg account to obtain a connection address without configuring the router.",
  "A button appears to link a free playit.gg account — one click, once, never needed again after that.": "Select the button to link a free playit.gg account. Linking is required only once.",
  "All caught up": "No pending tasks",
  "Your worlds. Your next story.": "Your Minecraft instances",
  "A place for every adventure.": "Manage instances and collections.",
  "Change the filter or create a new adventure.": "Change the filters or create an instance.",
  "Find your next adventure.": "Explore content",
  "Content for your worlds, selected with intention.": "Content compatible with your instances.",
  "Your identity, center stage.": "Character customization",
  "Your account skins and capes, with all your familiar tools.": "Manage your account skins and capes.",
  "Good to see you again": "Welcome",
  "Your Home": "Home page",
  "Your skin preview. In Lite, you can enable 3D manually.": "Three-dimensional skin preview.",
  "Couldn't load the skin texture — try again in a moment": "Could not load the skin texture. Try again.",
  "You're on the latest version.": "The latest version is installed.",
  "You don't have any client instance yet — use Quick Join.": "No client instances are available. Use Quick Join to create one.",
  "Modrinth sent back something that couldn't be read.": "Modrinth returned an unreadable response.",
  "Preparing your adventure": "Preparing the instance",
  "It's the same account you're about to use here — multiplayer might break (can't be the same player in two places) and it adds CPU/RAM load. Open this one anyway?": "This account is already in use. Running two instances with the same account may prevent multiplayer connections and increase CPU and RAM usage. Continue?"
};
const esTerms:readonly (readonly [string,string])[]=[
  [
    "acá",
    "aquí"
  ],
  [
    "allá",
    "allí"
  ],
  [
    "compu",
    "equipo"
  ],
  [
    "computadora",
    "equipo"
  ],
  [
    "ordenador",
    "equipo"
  ],
  [
    "crasheó",
    "presentó un error"
  ],
  [
    "crashes",
    "cierres inesperados"
  ],
  [
    "click",
    "clic"
  ],
  [
    "a mano",
    "manualmente"
  ],
  [
    "conectate",
    "conéctate"
  ],
  [
    "vinculá",
    "vincula"
  ],
  [
    "copiás",
    "copias"
  ],
  [
    "podés",
    "puedes"
  ],
  [
    "tenés",
    "tienes"
  ],
  [
    "querés",
    "quieres"
  ],
  [
    "elegí",
    "elige"
  ],
  [
    "seleccioná",
    "selecciona"
  ],
  [
    "arrepentís",
    "arrepientes"
  ],
  [
    "chequear",
    "comprobar"
  ],
  [
    "chequeo",
    "comprobación"
  ],
  [
    "backups",
    "copias de seguridad"
  ],
  [
    "backup",
    "copia de seguridad"
  ],
  [
    "wallpaper",
    "fondo"
  ],
  [
    "configs",
    "archivos de configuración"
  ],
  [
    "drivers de video",
    "controladores gráficos"
  ],
  [
    "bajá",
    "descarga"
  ],
  [
    "subí",
    "sube"
  ],
  [
    "loguearse",
    "iniciar sesión"
  ],
  [
    "logueado",
    "con sesión iniciada"
  ],
  [
    "Ajustes",
    "Configuración"
  ]
];
function applyTerms(value:string,terms:readonly (readonly [string,string])[]){
 for(const [from,to] of terms){
  // Unicode boundaries are important for regional words ending in an accent.
  const pattern=new RegExp('(?<![\\p{L}\\p{N}_])'+from+'(?![\\p{L}\\p{N}_])','gu');
  value=value.split(/(\{\{[A-Za-z_][A-Za-z0-9_]*\}\})/g).map((part,index)=>index%2?part:part.replace(pattern,to)).join('');
 }
 return value;
}
export function neutralBuiltin(value:string,locale:'es-419'|'en-US'):string {
 if(locale==='es-419')return applyTerms((spanish[value]??value).replace(/\buna (?:computadora|compu)\b/gi,'un equipo').replace(/\bla (?:computadora|compu)\b/gi,'el equipo'),esTerms);
 return (english[value]??value)
  .replace(/\bCouldn['’]t\b/g,'Could not').replace(/\bcouldn['’]t\b/g,'could not')
  .replace(/\bDon['’]t\b/g,'Do not').replace(/\bdon['’]t\b/g,'do not')
  .replace(/\bcan['’]t\b/g,'cannot').replace(/\bdidn['’]t\b/g,'did not')
  .replace(/\bwon['’]t\b/g,'will not').replace(/\bYou['’]re\b/g,'You are')
  .replace(/\byou['’]re\b/g,'you are').replace(/\bIt['’]s\b/g,'It is')
  .replace(/\bby hand\b/g,'manually').replace(/\bwhilst\b/g,'while');
}
