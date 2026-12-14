export type AccountType = 'Cracked' | 'Microsoft' | 'Yggdrasil';

export interface MinecraftUser {
	username: string;
	uuid: string;
	user_type: AccountType;
	yggdrasil_server_url?: string | null;
	microsoft_client_id?: string | null;
	session_only?: boolean;
}

export type QualityProfile = 'Lite' | 'Balanced' | 'Experience';

export interface Settings {
	schema_version?: number;
	settings_revision?: number;
	ui_mode?: 'simple' | 'advanced';
	preference_origins?: Record<string, 'explicit' | 'existing-profile'>;
	user: MinecraftUser[];
	active_user_idx: number;
	min_memory: number;
	max_memory: number;
	jre8_path: string;
	jre17_path: string;
	jre21_path: string;
	jre25_path: string;
	language: string;
	locale?: string | null;
	theme: string;
	quality_profile: QualityProfile;
	discord_presence: boolean;
	onboarded: boolean;
	jvm_args: string;
	env_vars: Record<string, string>;
	reduce_animations: boolean;
	disable_blur_effects: boolean;
	disable_infinite_animations: boolean;
	auto_updates: boolean;
	beta_updates: boolean;
	native_dialog_mode: 'auto' | 'manual';
	native_dialog_mode_prompted: boolean;
	server_connection_info_shown: boolean;
	multi_instance_warning_dismissed: boolean;
	sidebar_collapsed: boolean;
}

export type Loader = 'vanilla' | 'fabric' | 'forge' | 'neoforge' | 'quilt' | 'ornithe-gen2';
export type ServerType =
	| 'vanilla'
	| 'paper'
	| 'purpur'
	| 'folia'
	| 'divinemc'
	| 'leaf'
	| 'mohist'
	| 'arclight'
	| 'fabric'
	| 'neoforge'
	| 'forge';

export interface SelectionIdentity {
	target_id: string;
	channel: string;
	release: string;
	manifest_sha256: string;
	installed_at: string;
	shader_support?: boolean;
}

export interface InstanceData {
	selection?: SelectionIdentity | null;
	uuid: string;
	name: string;
	mc_version: string;
	loader: Loader;
	loader_version: string | null;
	launch_version_id: string;
	last_played: number;
	last_activity?: number;
	preparation?: string | null;
	play_time_secs: number;
	min_memory: number | null;
	max_memory: number | null;
	server_type: ServerType | null;
	server_jar: string | null;
	server_build: string | null;
}

export interface WorldInfo {
	name: string;
	size_bytes: number;
}

export interface FileEntry {
	name: string;
	is_dir: boolean;
	size_bytes: number;
}

export interface ServerConnectionInfo {
	local_ip: string | null;
	public_ip: string | null;
	port: number;
	port_forwarded: boolean;
	tunnel_address: string | null;
}

export interface PlayitClaimInfo {
	code: string;
	url: string;
}

export interface MojangSkin {
	id: string;
	state: 'ACTIVE' | 'INACTIVE';
	url: string;
	variant: 'CLASSIC' | 'SLIM';
}

export interface MojangCape {
	id: string;
	state: 'ACTIVE' | 'INACTIVE';
	url: string;
	alias?: string | null;
}

export interface RunningInstanceInfo {
	name: string;
	account_uuid: string;
}

export interface MojangProfile {
	skins: MojangSkin[];
	capes: MojangCape[];
}

export interface MinecraftVersion {
	id: string;
	type: string;
	release_time: string;
}

export interface DeviceCode {
	user_code: string;
	device_code: string;
	verification_uri: string;
	expires_in: number;
	interval: number;
}

export interface RecommendedRam {
	total_mb: number;
	recommended_min_mb: number;
	recommended_max_mb: number;
}

export interface JavaStatus {
	major: number;
	installed: boolean;
	path: string | null;
}

export interface ModSearchHit {
	project_id: string;
	title: string;
	description: string;
	icon_url: string | null;
	downloads: number;
	author: string;
}

/** Una página de resultados de búsqueda — lo que devuelven ahora
 * `searchMods`/`searchShaders`/`searchResourcepacks`/`searchPlugins`/
 * `searchModpacks` en vez de un array plano. `total_hits` viene de la API,
 * no es un número inventado en el frontend. */
export interface ContentSearchPage {
	hits: ModSearchHit[];
	total_hits: number;
	offset: number;
	limit: number;
}

/** Índices de orden que Modrinth API v2 admite — ningún valor inventado. */
export type SortIndex = 'relevance' | 'downloads' | 'follows' | 'newest' | 'updated';

export interface ContentGalleryImage {
	url: string;
	title: string | null;
	featured: boolean;
}

/** Ficha completa de un proyecto — se pide a demanda al abrir el detalle
 * (`getModProjectDetail`/etc.), nunca durante una búsqueda. Sin `author`:
 * Modrinth no lo expone en este endpoint — usar el de `ModSearchHit` desde
 * el que se abrió la ficha. */
export interface ContentProjectDetail {
	project_id: string;
	title: string;
	icon_url: string | null;
	description: string;
	/** Markdown crudo — sanear antes de renderizar, ver `ProjectDetailView`. */
	body: string;
	categories: string[];
	game_versions: string[];
	loaders: string[];
	downloads: number;
	followers: number;
	published: string;
	updated: string;
	source_url: string | null;
	wiki_url: string | null;
	discord_url: string | null;
	issues_url: string | null;
	gallery: ContentGalleryImage[];
}

export interface InstalledModInfo {
	filename: string;
	project_id: string | null;
	title: string | null;
	version_id: string | null;
	icon_url: string | null;
	categories: string[];
	disabled: boolean;
}

export interface ModVersionSummary {
	id: string;
	name: string;
	version_number: string;
	date_published: string;
}

export interface ModUpdateAvailable {
	filename: string;
	project_id: string;
	title: string;
	new_version_id: string;
}

export interface InstalledModpack {
	project_id: string;
	version_id: string;
	title: string;
	file_count: number;
}

export interface ModpackUpdateInfo {
	version_id: string;
	new_mrpack_url: string;
}

export interface ModpackVersion {
	mc_version: string;
	loader: string;
	mrpack_url: string;
}

export interface TflSelectionEntry {
	id: string;
	title: string;
	description: string;
	icon_url: string | null;
	source: 'modrinth' | 'community';
	project_id: string | null;
	versions: ModpackVersion[];
	category: string | null;
}

export interface DownloadProgressEvent {
	type: 'DownloadProgress';
	data: {
		task: string;
		stage: string;
		item_current: number;
		item_total: number;
		bytes_current: number;
		bytes_total: number;
		current_item: string | null;
	};
}

export interface DownloadFinishedEvent {
	type: 'DownloadFinished';
	data: { task: string };
}

export interface DownloadFailedEvent {
	type: 'DownloadFailed';
	data: { task: string; error: string };
}

export type AppEvent =
	| DownloadProgressEvent
	| DownloadFinishedEvent
	| DownloadFailedEvent
	| { type: string; data: unknown };

export interface ScreenshotInfo {
	filename: string;
	path: string;
	modified_ms: number;
}

export interface CrashSuspect {
	filename: string;
	mod_id: string;
	mod_name: string | null;
}

export interface CrashDiagnosis {
	suspects: CrashSuspect[];
	rollback_available: boolean;
}

export interface ModRollbackInfo {
	created_at: number;
	count: number;
}

export interface WorldBackup {
	id: string;
	created_at: number;
	size_bytes: number;
}

export interface ImportCandidate {
	source: 'prism' | 'multimc' | 'polymc' | 'curseforge' | 'modrinth_app';
	name: string;
	path: string;
	mc_version: string | null;
	loader: Loader;
	mod_count: number;
}

export interface MrpackPreview {
	name: string;
	suggested_name: string;
	summary: string | null;
	version_id: string;
	mc_version: string;
	loader: 'vanilla' | 'fabric' | 'quilt' | 'forge' | 'neoforge';
	loader_version: string | null;
	file_count: number;
}

export interface ActivityEntry {
	id: string;
	instance_name: string;
	mc_version: string;
	loader: string;
	duration_secs: number;
	ended_at: number;
}

export interface SystemStatus {
	cpu_model: string | null;
	gpu_adapters: { name: string; provider: string; vram_bytes: number | null }[];
	hardware_error: string | null;
	ram_assigned_mb: number;
	ram_total_mb: number;
	ram_available_mb: number;
	disk_free_gb: number | null;
	disk_total_gb: number | null;
	instances_dir: string;
}

export interface FavoriteServer {
	id: string;
	name: string;
	address: string;
}

export interface ServerStatus {
	favicon?: string | null;
	online: boolean;
	motd: string | null;
	players_online: number | null;
	players_max: number | null;
	version: string | null;
	latency_ms: number | null;
}

export interface UpdateInfo {
	version: string;
	current_version: string;
	notes: string | null;
	is_beta: boolean;
}
