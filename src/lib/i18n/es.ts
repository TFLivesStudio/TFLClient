// Diccionario base — español, el idioma por defecto del launcher. Cada
// namespace corresponde más o menos a un componente, para que agregar o
// tocar textos de una pantalla no obligue a bucear todo el archivo.
export const es = {
	selectionLibrary: {
		title: 'Biblioteca oficial de TFLives',
		description:
			'TFL Selection es la biblioteca de clientes modificados de TFLives. TFLClient es el cliente que instalas; TFL Client es el launcher que estás utilizando.',
		empty: 'Todavía no hay versiones de clientes publicadas en esta biblioteca.',
		install: 'Instalar {{name}}',
		installing: 'Instalando {{name}}…',
		installError: 'Error al instalar TFLClient: {{error}}',
		chooseSource: 'Elige un cliente de TFL Selection o un modpack de Modrinth.',
		libraryDescription: 'Biblioteca de clientes modificados de TFLives, como TFLClient.'
	},
	common: {
		cancel: 'Cancelar',
		back: 'Volver',
		continue: 'Continuar',
		copy: 'Copiar',
		copied: 'Copiado',
		install: 'Instalar'
	},
	// Namespace de los componentes compartidos de src/lib/components/ui/
	// (Entrega A — Visual Foundation). Textos propios de un primitivo
	// genérico (ej. el botón de cerrar de Dialog), no de una pantalla.
	ui: {
		close: 'Cerrar',
		retry: 'Reintentar'
	},
	onboarding: {
		tagline: 'Inicia sesión para empezar a jugar',
		microsoftTitle: 'Cuenta Microsoft',
		microsoftSub: 'Acceso completo, multijugador incluido',
		offlineTitle: 'Cuenta sin conexión',
		offlineSub: 'Cuenta sin conexión',
		usernameLabel: 'Nombre de usuario',
		offlineHint: 'El acceso depende de la autenticación del servidor.',
		fetchingCode: 'Obteniendo código...',
		goTo: 'Ve a',
		enterCode: 'e ingresá el código:',
		waitingConfirmation: 'Esperando confirmación...',
		copyCodeFailed: 'No se pudo copiar. Selecciona el código y cópialo manualmente.'
	},
	settings: {
		language: 'Idioma',
		title: 'Configuración',
		close: 'Cerrar',
		tabs: {
			appearance: 'Estilo',
			general: 'General',
			performance: 'Rendimiento',
			system: 'Sistema',
			accounts: 'Cuentas',
			java: 'Java'
		},
		theme: {
			label: 'Tema',
			dark: 'Oscuro',
			light: 'Claro',
			lightDisabledTitle: 'Modo claro no compatible con superficie OLED'
		},
		quality: {
			label: 'Perfil de calidad',
			reduceMotion: {
				label: 'Reducir animaciones',
				hint: 'Desactiva las animaciones y transiciones decorativas sin cambiar el perfil de calidad. El perfil Lite activa esta opción automáticamente.',
				on: 'Reducir animaciones: Activado',
				off: 'Reducir animaciones: Desactivado'
			}
		},
		ram: {
			label: 'Memoria (RAM) global',
			detected: '— {{gb}} GB detectados',
			min: 'Mínima (MB)',
			max: 'Máxima (MB)',
			save: 'Guardar'
		},
		storage: {
			label: 'Almacenamiento',
			clearCache: 'Limpiar caché temporal',
			cacheCleared: 'Liberados {{mb}} MB.',
			clearCacheFailed: 'No se pudo limpiar: {{error}}'
		},
		multiInstance: {
			label: 'Aviso de varias instancias',
			hint: 'Recibe un aviso al abrir otra instancia. Usar la misma cuenta puede afectar el multijugador. Ejecutar varias instancias aumenta el uso de CPU y memoria.',
			on: 'Avisar: Activado',
			off: 'Avisar: Desactivado'
		},
		updates: {
			betaEnabled: 'Versiones beta: Activadas',
			betaDisabled: 'Versiones beta: Desactivadas',
			betaHint:
				'Las versiones beta incluyen novedades antes de la publicación estable y pueden tener errores. Puedes desactivarlas en cualquier momento.',
			currentVersion: 'Versión instalada: {{version}}',
			betaWarningTitle: '¿Activar las versiones beta?',
			betaWarningMessage:
				'Las versiones beta pueden tener errores o cierres inesperados. Respalda tus mundos antes de probarlas. Si desactivas las betas, el launcher conservará la versión instalada hasta que se publique una versión estable más reciente.',
			betaWarningConfirm: 'Activar betas',
			label: 'Actualizaciones',
			autoEnabled: 'Auto-actualizar: Activado',
			autoDisabled: 'Auto-actualizar: Desactivado',
			hint: 'Al abrir el launcher, las actualizaciones se buscan y descargan en segundo plano. Elige cuándo reiniciar para instalarlas. Con la opción desactivada, puedes comprobarlas desde esta sección.',
			check: 'Buscar actualizaciones',
			upToDate: 'Ya tienes la última versión.',
			available: 'Actualización disponible: v{{version}}',
			download: 'Descargar actualización',
			downloading: 'Descargando actualización… {{percent}}%',
			downloadingUnknown: 'Descargando actualización…',
			ready: 'Actualización v{{version}} lista para instalar.',
			restart: 'Reiniciar para actualizar',
			installing: 'Instalando…',
			retry: 'Reintentar'
		},
		accent: {
			label: 'Color de acento',
			orange: 'Naranja',
			violet: 'Violeta',
			teal: 'Verde azulado',
			blue: 'Azul eléctrico',
			rose: 'Rosa plasma',
			lime: 'Lima',
			iris: 'Iris',
			jade: 'Jade',
			crimson: 'Carmesí',
			cyan: 'Cian',
			grass: 'Césped',
			plum: 'Ciruela'
		},
		surface: {
			label: 'Superficie',
			incompatibleTitle: 'Superficie OLED no compatible con modo claro',
			obsidian: 'Obsidiana',
			midnight: 'Medianoche',
			slate: 'Pizarra',
			oled: 'OLED'
		},
		ambience: {
			label: 'Efecto ambiental',
			aurora: 'Aurora',
			cosmic: 'Cósmico',
			minimal: 'Minimal',
			particles: 'Partículas'
		},
		wallpaper: {
			label: 'Fondo de pantalla',
			yourImage: 'Tu imagen',
			change: 'Cambiar tu imagen',
			upload: 'Subir tu imagen',
			items: {
				none: 'Ninguno',
				voidNight: 'Noche vacía',
				nether: 'Nether',
				end: 'El End',
				deepOcean: 'Océano',
				auroraGradient: 'Aurora',
				animatedAurora: 'Aurora animada',
				obsidianSolid: 'Obsidiana',
				charcoal: 'Carbón',
				savanna: 'Sabana',
				goldenSunset: 'Atardecer dorado',
				lakeNight: 'Noche en el lago',
				neonArcade: 'Arcade nocturno',
				redCanyon: 'Cañón rojo',
				enchantedValley: 'Valle encantado',
				snowyPeak: 'Cumbre nevada',
				stoneBridge: 'Puente de piedra',
				mistyFortress: 'Fortaleza en la niebla',
				villageTower: 'Torre del pueblo',
				deepCave: 'Cueva profunda',
				sunsetCoast: 'Costa al atardecer',
				abstractBlocks: 'Cubos abstractos',
				beeSky: 'Abeja en las nubes',
				mossyCreeper: 'Creeper cubierto de musgo',
				mountainVista: 'Vista de montañas',
				skyHearts: 'Cielo de corazones',
				colorCubes: 'Cubos de colores',
				anniversary15: '15.º aniversario',
				tinyAxolotls: 'Axolotes diminutos',
				tinyBees: 'Abejitas',
				chaosCubed: 'Chaos Cubed',
				chaseSkies: 'Chase the Skies',
				blocksObsidian: 'Bloques sobre obsidiana',
				villageLeap: 'Salto en la aldea',
				bedrockEdition: 'Bedrock Edition',
				lavenderBalloons: 'Globos sobre lavanda',
				javaEdition: 'Java Edition',
				forestAdventure: 'Aventura en el bosque',
				mountsMayhem: 'Mounts of Mayhem',
				copperAge: 'The Copper Age',
				wildernessBound: 'Wilderness Bound',
				tinyTakeover: 'Tiny Takeover'
			}
		},
		density: {
			label: 'Densidad de interfaz',
			comfortable: 'Cómoda',
			compact: 'Compacta'
		},
		cardStyle: {
			label: 'Estilo de tarjeta',
			rich: 'Rica',
			minimal: 'Minimal'
		},
		font: {
			label: 'Fuentes',
			system: 'Sistema',
			hint: 'Se aplica al instante, sin reiniciar el launcher.'
		},
		accounts: {
			saved: 'Cuentas guardadas',
			use: 'Usar',
			active: 'Activa',
			remove: 'Quitar cuenta',
			addMicrosoft: 'Agregar cuenta Microsoft',
			microsoftEnter: 'e ingresá:',
			waitingConfirmation: 'Esperando confirmación…',
			copyCode: 'Copiar código',
			startMicrosoft: 'Iniciar con Microsoft',
			addOffline: 'Agregar cuenta offline'
		},
		java: {
			label: 'Runtimes de Java',
			hint: 'Java se instala automáticamente cuando una instancia lo requiere por primera vez.',
			major: 'Java {{major}}',
			installed: 'Instalado',
			notInstalled: 'No instalado'
		}
	},
	sidebar: {
		offline: 'Sin conexión — juega lo que ya tienes instalado',
		yourInstances: 'Tus instancias',
		createInstance: 'Crear instancia',
		search: 'Buscar…',
		noInstancesYet: 'Todavía no creaste ninguna instancia',
		createFirst: 'Crear la primera',
		noResultsFor: 'Sin resultados para "{{query}}"',
		offlineAccountType: 'Cuenta sin conexión',
		openSettings: 'Configuración',
		logout: 'Cerrar sesión',
		joinServer: 'Unirse a servidor',
		contextOpen: 'Abrir',
		home: 'Home',
		collapse: 'Colapsar',
		expand: 'Expandir'
	},
	joinServer: {
		favorites: 'Favoritos',
		offline: 'Sin respuesta',
		saveFavorite: 'Guardar en favoritos',
		alreadyFavorite: 'Ya está en favoritos',
		removeFavorite: 'Quitar de favoritos',
		favoriteNamePlaceholder: 'Nombre (opcional)',
		saveFavoriteConfirm: 'Guardar',
		title: 'Unirse a servidor',
		addressLabel: 'Dirección del servidor',
		addressPlaceholder: 'ejemplo.com:25565',
		modeExisting: 'Una instancia mía',
		modeQuick: 'Quick Join',
		noInstances: 'No tienes ninguna instancia de cliente todavía — usa Quick Join.',
		quickHint:
			'Crea (o reusa) una instancia Vanilla con esa versión y te conecta directo, sin pasar por el menú de Multijugador.',
		quickPlayUnsupported:
			'Esta versión es anterior a 1.20.2 y no admite la conexión directa. Inicia el juego y conéctate desde el menú Multijugador.',
		crackedBlocked: 'Selecciona una cuenta para intentar conectarte al servidor.',
		join: 'Unirse',
		joining: 'Conectando…'
	},
	createInstance: {
		importTitle: 'Importar de otro launcher',
		importDesc: 'Revisa los formatos compatibles y el contenido que puedes importar.',
		title: 'Nueva instancia',
		chooserSubtitle: '¿Qué tipo de instancia quieres crear?',
		customTitle: 'Personalizada',
		customDesc: 'Crea tu propia instancia con los mods que elijas.',
		modpackTitle: 'Clientes y modpacks',
		modpackDesc: 'Instala un cliente oficial o un modpack en una instancia nueva.',
		serverTitle: 'Servidor',
		serverDesc: 'Crea tu propio servidor de Minecraft para jugar con otros.',
		nameLabel: 'Nombre',
		namePlaceholder: 'Mi mundo',
		versionLabel: 'Versión de Minecraft',
		loadingVersions: 'Cargando versiones…',
		loaderLabel: 'Loader',
		loaderHint:
			'Se selecciona automáticamente una versión compatible y recomendada del cargador (Fabric, Forge, NeoForge o Quilt).',
		experimentalToggle:
			'Mostrar versiones experimentales (snapshots, pre-releases, release candidates)',
		create: 'Crear'
	},
	createServer: {
		title: 'Nuevo servidor',
		serverTypeLabel: 'Tipo de servidor',
		vanillaDesc: 'El servidor oficial de Mojang, sin plugins.',
		paperDesc: 'Servidor optimizado con compatibilidad con plugins.',
		purpurDesc: 'Basado en Paper, con más opciones de personalización.',
		versionLabel: 'Versión de Minecraft',
		noVersionsForType: 'No hay versiones disponibles para este tipo de servidor todavía.',
		loadingVersions: 'Cargando versiones…',
		create: 'Crear servidor',
		creating: 'Descargando el servidor…'
	},
	worldBackups: {
		title: 'Copias de seguridad de mundos',
		hint: 'Las copias de seguridad se crean automáticamente antes de actualizar los mods. Puedes crear y restaurar copias manualmente. Se conservan las 10 más recientes.',
		create: 'Crear copia ahora',
		created: 'Copia creada.',
		noWorlds: 'Esta instancia todavía no tiene mundos para respaldar.',
		empty: 'Todavía no hay copias.',
		restore: 'Restaurar',
		delete: 'Borrar copia',
		restored: 'Mundos restaurados. Antes se guardó una copia del estado anterior.',
		restoreTitle: '¿Restaurar esta copia?',
		restoreMessage:
			'Los mundos actuales se reemplazarán con los de la copia del {{date}}. Se creará una copia de seguridad del estado actual antes de restaurar.'
	},
	importInstance: {
		title: 'Importar instancia',
		subtitle: 'Encontramos estas instancias en otros launchers instalados en tu equipo.',
		searching: 'Buscando instancias…',
		none: 'No se encontraron instancias de Prism, MultiMC, PolyMC, CurseForge ni Modrinth en las ubicaciones habituales.',
		unknownVersion: 'versión desconocida',
		modCount: '{{count}} mods',
		nameLabel: 'Nombre en TFL Client',
		hint: 'Se crea una instancia nueva con sus mods, configs, mundos y packs. La original no se toca. El loader se instala en su última versión para esa versión de Minecraft.',
		import: 'Importar',
		importing: 'Importando…',
		orDivider: 'o',
		mrpackButton: 'Importar archivo .mrpack',
		mrpackPreviewTitle: 'Confirmar modpack',
		mrpackFileCount: '{{count}} archivos',
		mrpackConfirm: 'Importar modpack',
		mrpackImporting: 'Importando modpack…',
		dropHint: 'Suelta para importar el modpack'
	},
	contentManager: {
		manageTab: 'Gestionar',
		downloadTab: 'Descargar',
		categories: 'Categorías',
		selectNone: 'Ninguno',
		selectAll: 'Seleccionar todos',
		addByFile: 'Añadir por archivo',
		checkUpdates: 'Buscar actualizaciones',
		remove: 'Quitar',
		allUpToDate: 'Todo al día — no hay actualizaciones.',
		noChangelogNotes: 'Sin notas de cambios.',
		changelogLoadFailed: 'No se pudo cargar: {{error}}',
		partialLocalAdd:
			'Se agregaron {{added}} de {{total}} archivos — el resto no tenía la extensión esperada o no se pudo copiar.',
		removeFailedPartial: 'No se pudieron quitar {{failed}} de {{total}}: {{names}}',
		duplicateOne: 'Hay un mod',
		duplicateMany: 'Hay {{count}} mods',
		duplicateWarning:
			'instalado dos veces (versiones distintas del mismo mod a la vez) — puede causar cierres inesperados. Revisa: {{list}}',
		updateAll: 'Actualizar todos',
		notInstalledYet: 'Todavía no instalaste ningún {{kind}} aquí.',
		noneMatchCategories: 'Ningún {{kind}} instalado coincide con esas categorías.',
		select: 'Seleccionar',
		changelogButton: 'Novedades',
		searchPlaceholder: 'Buscar {{noun}} en Modrinth…',
		favorites: 'Favoritos',
		results: 'Resultados',
		favorite: 'Favorito',
		viewVersions: 'Ver versiones',
		alreadyInstalled: 'Ya instalado',
		noCompatibleVersions: 'No hay versiones compatibles con esta instancia.',
		cleanDuplicates: 'Limpiar duplicados',
		duplicatesCleaned: 'Se quitaron {{count}} archivos duplicados.',
		enable: 'Activar',
		disable: 'Desactivar',
		disabledTag: 'desactivado',
		rollbackButton: 'Deshacer última actualización ({{count}})',
		rollbackHint: 'Devuelve los mods a la versión que tenían antes de "Actualizar todos".',
		rolledBack: '{{count}} mods volvieron a su versión anterior.',
		exploreWide: 'Explorar en vista amplia',
		viewDetail: 'Ver ficha completa',
		backToResults: 'Volver a los resultados',
		errorNetwork: 'No se pudo conectar con Modrinth — revisa tu conexión.',
		errorTimeout: 'Modrinth tardó demasiado en responder.',
		errorInvalid: 'Modrinth devolvió algo que no se pudo leer.',
		errorProviderDown: 'Modrinth no responde en este momento.',
		errorRateLimited: 'Demasiadas solicitudes — espera un momento y vuelve a intentar.',
		retry: 'Reintentar',
		noResults: 'Sin resultados para esta búsqueda.',
		clearCategories: 'Limpiar filtros'
	},
	instanceDetail: {
		playTimeHours: '{{h}} h {{m}} min jugadas',
		playTimeMinutes: '{{m}} min jugadas',
		playTimeTitle: 'Tiempo total que esta instancia estuvo abierta',
		changeIcon: 'Cambiar ícono de la instancia',
		rename: 'Renombrar',
		duplicate: 'Duplicar',
		duplicateTitle: 'Duplicar instancia',
		exportMrpack: 'Exportar como .mrpack',
		verifyIntegrity: 'Verificar integridad',
		delete: 'Eliminar',
		deleteTitle: 'Eliminar instancia',
		deleteMessage:
			'"{{name}}" y todos sus archivos (mundos, mods, configs) se eliminarán. Esta acción es irreversible.',
		exported: 'Exportado: {{path}}',
		integrityOk: 'Todo en orden — no falta ningún archivo instalado.',
		integrityMissing: 'Faltan {{count}} archivo{{plural}} que un modpack instaló: {{list}}',
		neverPlayed: 'Nunca jugada',
		playedToday: 'Hoy',
		playedYesterday: 'Ayer',
		playedDaysAgo: 'Hace {{days}} días',
		preparing: 'Preparando…',
		play: 'Jugar',
		otherInstanceRunning: 'También corriendo ahora: {{names}}',
		multiInstanceTitle: 'Ya hay otra instancia corriendo',
		multiInstanceSameAccount:
			'Esta cuenta ya está en uso. Ejecutar dos instancias con la misma cuenta puede impedir la conexión multijugador y aumentar el consumo de CPU y RAM. ¿Deseas continuar?',
		multiInstanceDifferentAccount:
			'Ejecutar dos instancias con cuentas diferentes aumenta el consumo de CPU y RAM. ¿Deseas continuar?',
		multiInstanceProceed: 'Abrir igual',
		multiInstanceDontAskAgain: 'No volver a preguntarme (editable en Ajustes)',
		modsNotSupportedVanilla: 'No soportado en Vanilla',
		loading: 'Cargando…',
		modsInstalledCount: '{{count}} instalados',
		folder: 'Carpeta',
		instanceFiles: 'Archivos de la instancia',
		createShortcut: 'Crear acceso directo',
		createShortcutHint: 'Ábrela sin abrir el launcher primero',
		shortcutCreated: 'Creado en el Escritorio',
		tabs: {
			details: 'Detalles',
			mods: 'Mods',
			shaders: 'Shaders',
			resourcePacks: 'Resource Packs',
			modpacks: 'Modpacks',
			screenshots: 'Capturas'
		},
		ram: {
			sectionLabel: 'Memoria (esta instancia)',
			hint: 'Vacío usa el valor global de Ajustes{{recommended}}.',
			recommendedSuffix: ' (recomendado: {{mb}} MB)',
			globalPlaceholder: 'Global'
		}
	},
	instanceIconPicker: {
		title: 'Ícono de la instancia',
		uploadOwn: 'Subir mi propia imagen'
	},
	instanceLogWindow: {
		suspectsTitle: 'Posibles mods culpables',
		suspectsHint:
			'Según el informe del cierre. Desactivarlos no los borra — se pueden volver a activar desde Mods.',
		disableMod: 'Desactivar',
		suspectDisabled: 'Desactivado',
		rollbackHint: 'Si el juego empezó a fallar justo después de actualizar los mods:',
		rollbackMods: 'Volver a las versiones anteriores',
		rolledBackDone: 'Se restauraron las versiones anteriores de los mods.',
		stopFailed: 'No se pudo detener: {{error}}',
		running: 'Corriendo…',
		exited: 'Proceso finalizado{{codeSuffix}}',
		exitedCodeSuffix: ' (código {{code}})',
		gauges: {
			cpu: 'CPU',
			ram: 'RAM',
			disk: 'Disco'
		},
		stop: 'Detener',
		closeNotice: 'Cerrar aviso',
		waitingOutput: 'Esperando salida del juego…',
		errors: {
			outOfMemory: 'Se quedó sin memoria RAM asignada — prueba subir la RAM máxima en Ajustes.',
			unsupportedJavaVersion:
				'Esta versión de Minecraft necesita una versión de Java más reciente que la instalada.',
			insufficientSystemRam:
				'La memoria RAM solicitada supera la memoria disponible. Reduce el límite en Configuración.',
			jniError: 'Conflicto entre mods, o una versión de Java incompatible con esta instancia.',
			mixinConflict: 'Un mod (mixin) chocó con otro — prueba sacar el último mod que instalaste.',
			missingDependency:
				'Falta una dependencia que un mod necesita — revisa si instalaste todo lo que pedía.',
			duplicateMod:
				'Tienes el mismo mod instalado dos veces — revisa la lista de mods de la instancia.',
			nativeCrash:
				'La JVM presentó un error nativo. Puede deberse a controladores gráficos desactualizados o a memoria RAM insuficiente. Consulta el archivo hs_err_pid*.log en la carpeta de la instancia.'
		},
		crashSummary: 'La JVM presentó un error nativo. Resumen del informe:\n{{summary}}',
		exitOom:
			'El sistema operativo detuvo el juego por memoria RAM insuficiente. Cierra otras aplicaciones o reduce el límite de memoria en Configuración.',
		exitNullCode:
			'El juego se cerró de golpe sin avisar — normalmente es el sistema operativo cortando el proceso por falta de RAM. Prueba subir la memoria máxima en Ajustes.',
		exitOtherCode:
			'El juego se cerró con código {{code}} sin un error reconocible en el log — con varios mods instalados, suele ser falta de RAM. Prueba subir la memoria máxima en Ajustes.'
	},
	screenshotsPanel: {
		hint: 'Capturas de esta instancia (F2 en el juego las guarda aquí). El launcher no saca capturas por sí mismo, solo las muestra y las administra.',
		openFolder: 'Abrir carpeta',
		empty: 'Sin capturas todavía. Juega y presiona F2 para guardar una.',
		copyImage: 'Copiar imagen',
		delete: 'Borrar'
	},
	tflSelection: {
		eyebrow: 'Contenido destacado',
		subtitle:
			'Explora paquetes seleccionados e instálalos en una instancia compatible o en una nueva.',
		allTab: 'Todos',
		empty: 'Todavía no hay modpacks en la selección.',
		createNewOption: '＋ Crear instancia nueva — {{mcVersion}} ({{loader}})',
		needsLoaderInstance:
			'Necesitas una instancia con Fabric, Forge, NeoForge o Quilt para instalar este pack.',
		noMatchingInstance: 'Ninguna instancia tuya coincide con las versiones de este pack.',
		added: 'Añadido',
		add: 'Añadir',
		noVersionBuild: 'No hay un build de este pack para esa versión',
		noInstanceBuild: 'No hay un build de este pack para esa instancia'
	},
	modpacksPanel: {
		vanillaNotSupported:
			'Vanilla no soporta modpacks — elige Fabric, Forge, NeoForge o Quilt al crear la instancia.',
		hint: 'La instalación de un modpack incorpora sus mods y archivos de configuración. Al desinstalarlo, solo se eliminan los archivos que incorporó.',
		installedCount: 'Instalados ({{count}})',
		update: 'Actualizar',
		overwriteWarningTitle: 'Ya hay un modpack instalado',
		overwriteWarningMessage:
			'Esta instancia ya tiene un modpack instalado. Instalar otro puede sobrescribir archivos de configuración compartidos. ¿Continuar?',
		overwriteWarningConfirm: 'Instalar igual'
	},
	pagination: {
		showing: 'Mostrando {{start}}–{{end}} de {{total}} resultados',
		prev: 'Anterior',
		next: 'Siguiente',
		pageOf: 'Página {{page}} de {{totalPages}}'
	},
	sort: {
		label: 'Ordenar por',
		relevance: 'Relevancia',
		downloads: 'Más descargados',
		follows: 'Más seguidos',
		newest: 'Más recientes',
		updated: 'Actualizados recientemente'
	},
	contentExplorer: {
		title: 'Explorando {{noun}} para {{instance}}',
		subtitle: '{{mcVersion}} · {{loader}}',
		back: 'Volver a la instancia',
		filters: 'Filtros',
		compatibilityAdvanced: 'Ver contenido de otras versiones',
		compatibilityAdvancedHint:
			'Solo para explorar — si instalas algo que no es compatible con esta instancia, el launcher te avisa antes.',
		incompatibleWithInstance: 'No compatible con esta instancia'
	},
	projectDetail: {
		downloads: '{{count}} descargas',
		followers: '{{count}} seguidores',
		updated: 'Actualizado: {{date}}',
		published: 'Publicado: {{date}}',
		versions: 'Versiones',
		changelog: 'Novedades',
		gallery: 'Galería',
		links: 'Enlaces',
		sourceLink: 'Código fuente',
		wikiLink: 'Wiki',
		discordLink: 'Discord',
		issuesLink: 'Reportar un problema',
		openOnModrinth: 'Ver en Modrinth',
		loadFailed: 'No se pudo cargar la ficha del proyecto.'
	},
	shadersPanel: {
		qualityLabel: 'Calidad gráfica (rápido)',
		presetLow: 'Bajo',
		presetMedium: 'Medio',
		presetHigh: 'Alto'
	},
	home: {
		exploreTflSelection: 'Explorar TFL Selection',
		title: 'Tu biblioteca Minecraft,\nbien organizada.',
		subtitle: 'Crea una instancia para jugar, instalar contenido y ajustar cada perfil.',
		modsCardTitle: 'Mods y modpacks',
		modsCardHint: 'Por instancia',
		javaCardTitle: 'Java automático',
		javaCardHint: 'Sin configuración manual',
		continuePlaying: 'Seguir jugando',
		play: 'Jugar',
		launching: 'Abriendo…',
		otherInstances: 'Otras instancias',
		createInstance: 'Crear instancia',
		openSkinManager: 'Abrir gestor de skins',
		yourServers: 'Tus servidores',
		seeAll: 'Ver todos →',
		noServersSaved: 'Sin servidores guardados todavía',
		recentActivity: 'Actividad reciente',
		noActivityYet: 'Todavía no jugaste ninguna sesión',
		systemStatus: 'Estado del sistema',
		javaInstalled: 'Java {{major}} instalado',
		javaMissing: 'Java sin instalar',
		ramStatus: 'RAM: {{assigned}} / {{total}} GB',
		diskStatus: 'Disco: {{free}} libres de {{total}}',
		scrollLeft: 'Ver anteriores',
		scrollRight: 'Ver siguientes',
		neverPlayed: 'Todavía no la jugaste',
		runningBadge: 'Corriendo',
		skinLoadError: 'No se pudo cargar la skin',
		noAccountCaption: 'Inicia sesión para ver tu personaje',
		noServersSavedHint: 'Guarda un servidor desde "Unirse a servidor" para verlo aquí.',
		noActivityYetHint: 'Cuando termines una sesión de juego, va a aparecer en esta lista.',
		systemStatusUnavailable: 'No se pudo leer el estado del sistema',
		systemStatusRetry: 'Reintentar'
	},
	whatsNewTips: {
		welcomeTitle: 'Bienvenido a TFL Client',
		updatesTitle: 'Novedades en v{{version}}',
		tip1: 'Ctrl+K (⌘K en Mac) abre una paleta para saltar entre instancias o acciones sin tocar el mouse.',
		tip2: '"TFL Selection" es la biblioteca de clientes modificados de TFLives. Allí encuentras TFLClient, el cliente que instalas desde este launcher.',
		tip3: 'Cada instancia tiene su propia pestaña de Mods, Shaders y Modpacks — nada se mezcla entre instancias.',
		tip4: 'En Ajustes → Estilo puedes cambiar acento, superficie, densidad y hasta el fondo animado.',
		updatedToVersionWithNotes: 'Se actualizó solo a la versión {{version}}:',
		viewTechnicalDetail: 'Ver el detalle técnico en GitHub',
		updatedToVersionNoNotes:
			'Se actualizó solo a la versión {{version}}. El detalle completo de qué cambió está en el Release de GitHub.',
		viewFullRelease: 'Ver el Release completo',
		gotIt: 'Entendido'
	},
	titleBar: {
		minimize: 'Minimizar',
		maximize: 'Maximizar',
		restore: 'Restaurar'
	},
	updateBadge: {
		available: 'Actualización disponible',
		availableSub: 'v{{version}}',
		download: 'Descargar',
		downloading: 'Descargando actualización…',
		downloadingSub: 'v{{version}} — {{percent}}%',
		downloadingSubUnknown: 'v{{version}}',
		ready: 'Actualización lista',
		readySub: 'v{{version}} — se aplica al reiniciar',
		restart: 'Reiniciar para actualizar',
		installing: 'Instalando…',
		error: 'No se pudo actualizar',
		retry: 'Reintentar'
	},
	commandPalette: {
		action: 'Acción',
		searchPlaceholder: 'Buscar instancias o acciones…',
		noResults: 'Sin resultados'
	},
	confirmDialog: {
		confirm: 'Confirmar'
	},
	downloadProgressBar: {
		resolving: 'Resolviendo…',
		library: 'Descargando librerías',
		asset: 'Descargando assets',
		native: 'Descargando nativos',
		client: 'Descargando cliente',
		verifying: 'Verificando',
		extracting: 'Extrayendo',
		processing: 'Procesando',
		jre: 'Descargando Java',
		downloading: 'Descargando',
		generic: 'Trabajando…'
	},
	modsPanel: {
		vanillaHint:
			'Vanilla no soporta mods — elige Fabric, Forge, NeoForge o Quilt al crear la instancia.',
		selectionHint:
			'Este cliente instalado desde la biblioteca TFL Selection administra sus mods solo: no se pueden agregar ni sacar a mano. Usa el ícono de escudo junto al nombre para verificar la integridad, y la página de TFL Selection en Explorar para reparar o actualizar.'
	},
	resourcePacksPanel: {
		hint: 'Activa los paquetes de recursos desde Opciones → Paquetes de recursos dentro de Minecraft.'
	},
	pluginsPanel: {
		vanillaHint: 'Vanilla no soporta plugins — elige Paper o Purpur al crear el servidor.'
	},
	serverConsole: {
		notRunning: 'El servidor no está corriendo.',
		waitingOutput: 'Esperando salida del servidor…',
		commandPlaceholder: 'Escribe un comando y presiona Enter…',
		send: 'Enviar'
	},
	serverWorlds: {
		hint: 'Mundos detectados en la carpeta del servidor.',
		empty:
			'Todavía no hay ningún mundo generado — se crea solo al iniciar el servidor por primera vez.',
		delete: 'Borrar mundo',
		confirmDelete: '¿Seguro? Borrar'
	},
	serverFileManager: {
		newFolder: 'Nueva carpeta',
		newFolderPrompt: 'Nombre de la carpeta',
		up: 'Subir un nivel',
		empty: 'Esta carpeta está vacía.',
		save: 'Guardar'
	},
	serverInstance: {
		start: 'Iniciar servidor',
		starting: 'Iniciando…',
		stop: 'Detener servidor',
		stopping: 'Deteniendo…',
		build: 'Build',
		tabPlugins: 'Plugins',
		tabWorlds: 'Mundos',
		tabFiles: 'Archivos',
		tabConsole: 'Consola',
		connectionLabel: 'Cómo conectarse',
		connectionLanHint:
			'Para jugar con otra PC en tu misma red Wi-Fi, pasales esa dirección tal cual.',
		connectionPublicReady:
			'Esta dirección ya sirve para cualquiera, esté donde esté — TFL Client abrió el puerto solo en tu router.',
		connectionPublicManual:
			'Para permitir conexiones externas, configura manualmente la redirección del puerto {{port}} en el enrutador.',
		connectionLanFallback:
			'Si están en la misma red Wi-Fi, también pueden usar {{address}} directamente.',
		connectionUnavailable:
			'No se pudo detectar la dirección de red — revisa que tengas conexión a internet o red local.',
		connectionTunnelReady:
			'Esta dirección ya sirve para cualquiera, esté donde esté — no depende de tu router.',
		playitPitch:
			'Si no puedes establecer la conexión, vincula una cuenta gratuita de playit.gg para obtener una dirección de conexión sin configurar el enrutador.',
		playitLinkButton: 'Vincular playit.gg',
		playitLinking: 'Esperando confirmación en el navegador…'
	},
	skinManager: {
		title: 'Skin y capa',
		tabSkin: 'Skin',
		tabCape: 'Capa',
		variantClassic: 'Clásico',
		variantSlim: 'Slim (brazos finos)',
		uploadSkin: 'Subir skin',
		resetSkin: 'Restaurar por defecto',
		noCapes: 'Esta cuenta no tiene ninguna capa — se consiguen con eventos/promociones de Mojang.',
		noCape: 'Sin capa',
		viewerHint: 'Arrastra para girar y usa la rueda del mouse para acercar o alejar',
		skinLoadError: 'No se pudo cargar la textura de la skin. Inténtalo de nuevo en un momento.'
	},
	serverConnectionInfo: {
		title: 'Cómo se conectan los demás a tu servidor',
		lead: 'Cuando inicies el servidor, TFL Client intenta que la dirección funcione sola. Esto es lo que puede pasar:',
		upnpTitle: 'Lo normal: automático',
		upnpSub:
			'Si el enrutador admite UPnP, TFL Client configura el puerto automáticamente. Copia la dirección de conexión.',
		playitTitle: 'Si tu router no coopera: playit.gg',
		playitSub:
			'Selecciona el botón para vincular una cuenta gratuita de playit.gg. Solo se requiere una vinculación.',
		gotIt: 'Entendido'
	}
};

export type Dictionary = typeof es;
