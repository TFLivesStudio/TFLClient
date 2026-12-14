// Browser-only IPC fixture. Never imported by production code.
import { readFileSync } from 'node:fs';

const appVersion = JSON.parse(
	readFileSync(new URL('../../package.json', import.meta.url), 'utf8')
).version;

export function withFixture(options, extend, args) {
	const setup = `(${installFixture})(${JSON.stringify({ appVersion, ...options })});`;
	const extension = extend ? `(${extend})(${JSON.stringify(args)});` : '';
	return { content: setup + extension };
}

function installFixture({
	quality = 'Balanced',
	appVersion,
	empty = false,
	language = 'es',
	theme = 'dark',
	mode = 'simple',
	premium = false,
	skin = false,
	username = 'Alex',
	collapsed = false,
	logWindow = false,
	telemetry = false,
	iconPresets = [],
	selectionFixtures = false
} = {}) {
	if (window !== window.top) return;
	if (logWindow) window.__TFL_LOG_INSTANCE__ = 'Horizontes';
	let samples = 0;
	const installedContent = new Map(),
		localMedia = [];
	window.__fixtureRunning = [];
	const user = {
		username,
		uuid: 'fixture-account',
		user_type: premium ? 'Microsoft' : 'Cracked'
	};
	const instance = (name, id, loader = 'fabric', server = null) => ({
		uuid: id,
		name,
		mc_version: '1.21.1',
		loader,
		loader_version: '0.16.10',
		launch_version_id: '1.21.1',
		last_played: 1729000000,
		play_time_secs: 12600,
		min_memory: null,
		max_memory: null,
		server_type: server,
		server_jar: server ? 'server.jar' : null,
		server_build: null
	});
	const instances = empty
		? []
		: [
				instance('Horizontes', 'horizons'),
				instance('Create · New beginnings', 'create', 'forge'),
				instance('Vanilla stories', 'vanilla', 'vanilla'),
				// Instancia administrada de TFL Selection — cubre el loader
				// 'ornithe-gen2' en las vistas visuales (ver LOADER_META en
				// InstanceDetail.svelte/Sidebar.svelte: sin esta entrada acá
				// nunca se hubiera notado que faltaba la del loader ahí).
				{
					...instance('TFL Client 1.8.9', 'tfl-selection', 'ornithe-gen2'),
					mc_version: '1.8.9',
					selection: {
						target_id: 'mc-1.8.9-ornithe',
						release: '0.1.0-preview.1',
						channel: 'beta',
						manifest_sha256: 'f0806d39879c5f625634d27530f2577bcc2e15cfc10d639d5ba202d031a6e155',
						installed_at: '1729000000',
						shader_support: true
					}
				},
				instance('TFL Friends', 'server', 'vanilla', 'paper')
			];
	if (selectionFixtures && !empty)
		instances.push(
			{
				...instance('TFL Client 26.3', 'selection-fabric', 'fabric'),
				mc_version: '26.3',
				selection: {
					target_id: 'mc-26.3-fabric',
					release: '0.0.0-test.1',
					channel: 'beta',
					manifest_sha256: 'a'.repeat(64),
					installed_at: '1729000000',
					shader_support: false
				}
			},
			instance('Personal Ornithe', 'normal-ornithe', 'ornithe-gen2')
		);
	let settings = {
		schema_version: 1,
		settings_revision: 0,
		ui_mode: mode,
		preference_origins: {},
		user: [user],
		active_user_idx: 0,
		min_memory: 2048,
		max_memory: 4096,
		jre8_path: '',
		jre17_path: '',
		jre21_path: '',
		jre25_path: '',
		language,
		theme,
		quality_profile: quality,
		discord_presence: false,
		onboarded: true,
		jvm_args: '',
		env_vars: {},
		reduce_animations: false,
		disable_blur_effects: false,
		disable_infinite_animations: false,
		auto_updates: false,
		beta_updates: false,
		native_dialog_mode: 'auto',
		native_dialog_mode_prompted: true,
		server_connection_info_shown: true,
		multi_instance_warning_dismissed: false,
		sidebar_collapsed: collapsed
	};
	const texture = document.createElement('canvas');
	texture.width = texture.height = 64;
	const ctx = texture.getContext('2d');
	ctx.fillStyle = '#e0b493';
	ctx.fillRect(0, 0, 64, 64);
	ctx.fillStyle = '#366cad';
	ctx.fillRect(16, 16, 24, 16);
	const skinUrl = texture.toDataURL();
	const callbacks = new Map(),
		listeners = new Map();
	let sequence = 0;
	window.__fixtureCommands = [];
	// `listen()` real de Tauri separa por nombre de evento — este mock tiene
	// que hacer lo mismo, si no cualquier listener nuevo (ej. los de
	// onDragDropEvent, que escuchan tauri://drag-*) recibe también los
	// `__fixtureEmit` pensados para 'app-event' con un payload que no
	// entiende y revienta (ver `new PhysicalPosition(undefined)`).
	window.__fixtureEmit = (type, data) => {
		for (const { event, cb } of listeners.values()) {
			if (event !== 'app-event') continue;
			callbacks.get(cb)?.({ event: 'app-event', id: 1, payload: { type, data } });
		}
	};
	window.__TAURI_EVENT_PLUGIN_INTERNALS__ = { unregisterListener: () => {} };
	window.__TAURI_INTERNALS__ = {
		metadata: { currentWindow: { label: 'main' }, currentWebview: { label: 'main' } },
		convertFileSrc: (p) => p,
		transformCallback: (fn) => {
			const id = ++sequence;
			callbacks.set(id, fn);
			return id;
		},
		unregisterCallback: (id) => callbacks.delete(id),
		invoke: async (cmd, args = {}) => {
			window.__fixtureCommands.push({ cmd, args });
			if (cmd === 'addons_list') return { safeMode: false, addons: [], errors: [] };
			if (cmd === 'mcp_quick_connect_targets') return [];
			if (cmd === 'addons_pick_file') return null;
			if (cmd === 'plugin:event|listen') {
				listeners.set(++sequence, { event: args.event, cb: args.handler });
				return sequence;
			}
			if (cmd === 'plugin:event|unlisten') {
				listeners.delete(args.eventId);
				return null;
			}
			if (cmd === 'get_console_metrics') {
				samples++;
				const available = telemetry && window.__fixtureStatsMode !== 'missing';
				return {
					ui_mode: settings.ui_mode,
					process: available
						? {
								cpu_core_percent: 360 + samples * 4,
								cpu_percent: (360 + samples * 4) / 8,
								logical_cores: 8,
								memory_mb: 2304 + samples * 8,
								disk_bytes_delta: 2097152,
								sampled_at_ms: Date.now(),
								sample_interval_ms: 2000,
								ready: samples > 1,
								process_count: 2,
								scope: 'process_tree'
							}
						: null,
					running: telemetry,
					sampled_at_ms: Date.now(),
					interval_ms: samples > 1 ? 2000 : 0,
					memory_total_mb: 16384,
					network: {
						scope: 'machine_interfaces',
						provider: 'Synthetic browser fixture',
						received_bytes_per_sec: samples > 1 ? 320 : null,
						transmitted_bytes_per_sec: samples > 1 ? 80 : null,
						total_received_bytes: 65536 + samples * 640,
						total_transmitted_bytes: 8192 + samples * 160,
						interval_ms: samples > 1 ? 2000 : 0,
						total_period: 'interface_uptime'
					},
					storage: {
						scope: 'instance_volume',
						provider: 'Synthetic browser fixture',
						used_bytes: 128 * 1073741824,
						total_bytes: 512 * 1073741824
					},
					io: available
						? {
								scope: 'machine_disks',
								provider: 'Synthetic browser fixture',
								read_bytes_per_sec: 1048576,
								write_bytes_per_sec: 262144,
								total_read_bytes: null,
								total_write_bytes: null,
								total_period: 'unavailable'
							}
						: null,
					gpus: available
						? [
								{
									name: 'Synthetic GPU',
									scope: 'machine_adapter',
									provider: 'Synthetic browser fixture',
									utilization_percent: 24,
									vram_used_bytes: 1073741824,
									vram_total_bytes: 8589934592
								}
							]
						: []
				};
			}
			if (cmd === 'get_running_instance_stats' || cmd === 'get_running_server_stats') {
				if (!telemetry || window.__fixtureStatsMode === 'missing') return null;
				samples++;
				return {
					cpu_core_percent: 250 + samples * 5,
					cpu_percent: (250 + samples * 5) / 8,
					logical_cores: 8,
					memory_mb: 2048 + samples * 16,
					disk_bytes_delta: 1048576,
					sampled_at_ms: Date.now(),
					sample_interval_ms: 1000,
					ready: samples > 1
				};
			}
			if (
				[
					'search_mods',
					'search_shaders',
					'search_resourcepacks',
					'search_plugins',
					'search_modpacks'
				].includes(cmd)
			) {
				const offset = args.offset ?? 0,
					limit = args.limit ?? 20;
				return {
					hits: Array.from({ length: Math.min(limit, 45 - offset) }, (_, i) => ({
						project_id: `project-${offset + i}`,
						title: `Fixture project ${offset + i + 1}`,
						description: 'Compatible content from the paginated catalogue.',
						icon_url: null,
						downloads: 10000,
						author: 'Fixture'
					})),
					total_hits: 45,
					offset,
					limit
				};
			}
			if (/^get_(mod|shader|resourcepack|plugin)_versions$/.test(cmd))
				return [{ id: 'explicit-version', version_number: '1.2.3', name: 'Compatible version' }];
			if (cmd.endsWith('_project_detail'))
				return {
					project_id: args.projectId,
					title: 'Fixture detail',
					description: 'Project description',
					body: '## Full project details\n\nSafe **Markdown** content.',
					categories: ['optimization'],
					game_versions: ['1.21.1'],
					loaders: ['fabric'],
					downloads: 10000,
					followers: 100,
					published: '2026-01-01',
					updated: '2026-10-01',
					source_url: null,
					wiki_url: null,
					discord_url: null,
					issues_url: null,
					gallery: []
				};
			if (cmd === 'get_modrinth_categories')
				return [
					{ name: 'adventure', header: 'categories', project_type: 'mod' },
					{ name: 'realistic', header: 'categories', project_type: 'shader' },
					{ name: '16x', header: 'resolutions', project_type: 'resourcepack' },
					{ name: 'adventure', header: 'categories', project_type: 'modpack' }
				];
			if (cmd === 'get_curseforge_categories') return [{ id: 1, name: 'Adventure and RPG' }];
			if (cmd === 'get_loader_versions') return ['0.20.1', '0.19.5'];
			if (cmd === 'search_curseforge_mods')
				return {
					hits: [
						{
							id: 123,
							title: 'CurseForge fixture',
							description: 'Compatible project',
							icon_url: null,
							downloads: 2000,
							slug: 'fixture'
						}
					],
					total: 1
				};
			if (cmd === 'get_curseforge_mod_files')
				return [
					{
						id: 456,
						name: 'Compatible release',
						filename: 'fixture.jar',
						direct: true,
						reason: null
					},
					{
						id: 457,
						name: 'Restricted release',
						filename: 'restricted.jar',
						direct: false,
						manual: true,
						reason: 'Distribution restricted by author'
					}
				];
			if (cmd === 'pick_content_files') return ['/fixture/restricted.jar'];
			if (cmd === 'import_curseforge_mod') {
				installedContent.set('curse-manual', {
					project_id: null,
					title: 'Restricted fixture',
					filename: 'restricted.jar',
					categories: [],
					disabled: false,
					icon_url: null,
					version_id: null
				});
				return null;
			}
			if (cmd === 'install_curseforge_mod') {
				installedContent.set('curse-fixture', {
					project_id: null,
					title: 'CurseForge fixture',
					filename: 'fixture.jar',
					categories: [],
					disabled: false,
					icon_url: null,
					version_id: null
				});
				return null;
			}
			if (cmd === 'get_running_instances') return window.__fixtureRunning;
			if (cmd === 'list_instance_icon_presets') return iconPresets;
			if (cmd === 'list_scene_media') return localMedia;
			if (cmd === 'pick_scene_video_file') return '/fixture/aurora.webm';
			if (cmd === 'import_scene_video') {
				if (window.__fixtureMediaError) throw new Error('Unsupported or oversized video');
				const item = {
					id: 'scene-123456abcdef',
					path: '/scenes/aurora.webm',
					bytes: 126000,
					mime: 'video/webm'
				};
				localMedia.push(item);
				return item;
			}
			if (cmd === 'remove_scene_media') {
				const index = localMedia.findIndex((m) => m.id === args.id);
				if (index >= 0) localMedia.splice(index, 1);
				return;
			}
			if (
				['install_mod', 'install_shader', 'install_resourcepack', 'install_plugin'].includes(cmd)
			) {
				await new Promise((r) => setTimeout(r, 180));
				if (window.__fixtureInstallFailure) throw new Error('Fixture install failed');
				installedContent.set(args.projectId, {
					project_id: args.projectId,
					filename: args.projectId + '.jar',
					display_name: args.projectId,
					title: args.projectId,
					categories: [],
					disabled: false,
					enabled: true,
					version_id: 'v1',
					version_number: '1',
					icon_url: null
				});
				return;
			}
			if (/^get_installed_(mods|shaders|resourcepacks|plugins)_info$/.test(cmd))
				return [...installedContent.values()];
			if (cmd === 'get_bundled_player_skin') return null;
			if (cmd === 'get_skin_texture_url') return skin ? skinUrl : null;
			if (cmd === 'get_settings') return settings;
			if (cmd === 'patch_settings') {
				if (args.expectedRevision !== settings.settings_revision)
					throw new Error('SETTINGS_CONFLICT');
				settings = {
					...settings,
					...args.patch,
					settings_revision: settings.settings_revision + 1
				};
				return settings;
			}
			if (cmd === 'update_settings') {
				settings = args.newSettings;
				return null;
			}
			if (cmd === 'set_quality_profile') {
				settings = { ...settings, quality_profile: args.profile };
				return settings;
			}
			if (cmd === 'switch_user') return user;
			if (cmd === 'get_current_user') return user;
			if (cmd === 'get_user_list') return [user];
			if (cmd === 'check_mod_updates' || cmd === 'find_duplicate_mods') return [];
			if (cmd === 'get_instances') return instances;
			if (cmd === 'get_system_status')
				return {
					cpu_model: 'Synthetic test CPU',
					gpu_adapters: [{ name: 'Synthetic test GPU', provider: 'Fixture', vram_bytes: null }],
					hardware_error: null,
					ram_assigned_mb: 4096,
					ram_total_mb: 16384,
					ram_available_mb: 8192,
					disk_free_gb: 120,
					disk_total_gb: 500,
					instances_dir: '/fixture/instances'
				};
			if (cmd.startsWith('get_recommended_ram'))
				return { total_mb: 16384, recommended_min_mb: 2048, recommended_max_mb: 4096 };
			if (cmd === 'get_recent_activity')
				return [
					{
						id: 'session-1',
						instance_name: 'Horizontes',
						mc_version: '1.21.1',
						loader: 'fabric',
						duration_secs: 3600,
						ended_at: 1729000000
					}
				];
			if (cmd === 'ping_server' && args.address === 'mc.hypixel.net')
				return {
					online: true,
					players_online: 12_003,
					players_max: 50_000,
					latency_ms: 42,
					favicon:
						'data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mP8/x8AAwMCAO+/aA0AAAAASUVORK5CYII='
				};
			if (cmd === 'ping_server')
				return {
					online: false,
					motd: null,
					players_online: null,
					players_max: null,
					version: null,
					latency_ms: null
				};
			if (cmd === 'get_favorite_servers')
				return [{ id: 'fav-1', name: 'Nuestra comunidad', address: 'play.example.test' }];
			if (cmd === 'get_mojang_profile' || cmd === 'get_character_profile')
				return {
					skins: skin
						? [{ id: 'fixture-skin', state: 'ACTIVE', url: skinUrl, variant: 'CLASSIC' }]
						: [],
					capes: []
				};
			if (cmd === 'get_selection_catalog')
				return [
					{
						targetId: 'mc-1.8.9-ornithe',
						displayName: 'TFL Selection 1.8.9',
						summary: 'Synthetic catalog fixture',
						minecraftVersion: '1.8.9',
						loader: 'ornithe-gen2',
						sortOrder: 1,
						channels: [
							{
								channel: 'beta',
								release: '0.1.0-preview.1',
								tag: 'selection-mc-1.8.9-ornithe-v0.1.0-preview.1',
								manifestSha256: 'f0806d39879c5f625634d27530f2577bcc2e15cfc10d639d5ba202d031a6e155'
							}
						],
						support: { state: 'supported' }
					}
				];
			if (cmd === 'check_selection_update') return null;
			if (cmd === 'verify_selection_integrity')
				return { is_valid: true, missing: [], corrupted: [], foreign_mods: [] };
			if (cmd === 'repair_selection_instance') return null;
			if (cmd === 'get_java_status')
				return [8, 17, 21, 25].map((major) => ({ major, installed: major === 21, path: null }));
			if (cmd === 'get_server_connection_info')
				return {
					local_ip: '192.0.2.1',
					public_ip: null,
					port: 25565,
					port_forwarded: false,
					tunnel_address: null
				};
			if (cmd === 'get_playit_status') return false;
			if (cmd === 'detect_importable_instances') return [];
			if (cmd === 'get_server_versions') return ['1.21.1', '1.20.6'];
			if (cmd === 'get_available_versions' || cmd === 'get_minecraft_versions')
				return [{ id: '1.21.1', type: 'release', release_time: '2024-08-08' }];
			if (cmd.includes('is_maximized') || cmd.includes('is_running')) return false;
			if (cmd.includes('icon_path') || cmd.includes('wallpaper') || cmd.includes('skin_texture'))
				return null;
			if (cmd.startsWith('get_') || cmd.startsWith('list_') || cmd.startsWith('search_')) return [];
			return null;
		}
	};
	localStorage.setItem('tfl-last-seen-version', appVersion);
	localStorage.setItem('tfl-locale', language);
}
