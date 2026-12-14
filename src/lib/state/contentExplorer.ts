import { createStore } from 'zustand/vanilla';
import { coalesceInstall } from '$lib/visual/installGuard';
import type {
	InstanceData,
	ModSearchHit,
	ModVersionSummary,
	ContentProjectDetail,
	SortIndex
} from '$lib/types/types';
import {
	searchMods,
	installMod,
	getModVersions,
	getModProjectDetail,
	searchShaders,
	installShader,
	getShaderVersions,
	getShaderProjectDetail,
	searchResourcepacks,
	installResourcepack,
	getResourcepackVersions,
	getResourcepackProjectDetail,
	searchPlugins,
	installPlugin,
	getPluginVersions,
	getPluginProjectDetail,
	DEFAULT_PAGE_SIZE
} from '$lib/api/content';
import { searchModpacks, installModpack, getModpackProjectDetail } from '$lib/api/modpacks';

export type ExplorerKind = 'mod' | 'shader' | 'resourcepack' | 'plugin' | 'modpack';

/** Causa de un error de búsqueda, para mostrar el mensaje/acción correctos
 * — ver `ModrinthProvider::search` en Rust, que antepone uno de estos
 * prefijos al error según el tipo de falla HTTP antes de propagarlo. */
export type SearchErrorKind = 'network' | 'timeout' | 'invalid' | 'rate-limited' | 'provider-down';

const ERROR_PREFIXES: Record<string, SearchErrorKind> = {
	'RATE_LIMITED:': 'rate-limited',
	'PROVIDER_DOWN:': 'provider-down',
	'TIMEOUT:': 'timeout',
	'INVALID_RESPONSE:': 'invalid'
};

function classifyError(e: unknown): { kind: SearchErrorKind; message: string } {
	const raw = String(e instanceof Error ? e.message : e);
	for (const [prefix, kind] of Object.entries(ERROR_PREFIXES)) {
		if (raw.startsWith(prefix)) {
			return { kind, message: raw.slice(prefix.length).trim() || raw };
		}
	}
	return { kind: 'network', message: raw };
}

/** La clave de `t()` a mostrar para cada causa de error — centralizado acá
 * porque tanto ContentManager.svelte como ContentExplorerView.svelte
 * necesitan el mismo mapeo. */
export function errorMessageKey(
	kind: SearchErrorKind
):
	| 'contentManager.errorNetwork'
	| 'contentManager.errorTimeout'
	| 'contentManager.errorInvalid'
	| 'contentManager.errorRateLimited'
	| 'contentManager.errorProviderDown' {
	switch (kind) {
		case 'network':
			return 'contentManager.errorNetwork';
		case 'timeout':
			return 'contentManager.errorTimeout';
		case 'invalid':
			return 'contentManager.errorInvalid';
		case 'rate-limited':
			return 'contentManager.errorRateLimited';
		case 'provider-down':
			return 'contentManager.errorProviderDown';
	}
}

/** Contexto que el composable necesita en cada operación — se pide vía
 * función (no un valor fijo tomado una sola vez) porque `instance` puede
 * cambiar mientras el componente sigue montado (el launcher no remonta
 * ContentManager/ContentExplorerView al cambiar de instancia activa, solo
 * actualiza el prop — ver el `$effect` equivalente que ya existía antes de
 * esta refactorización). */
export interface ContentExplorerContext {
	instance: InstanceData;
	kind: ExplorerKind;
}
type GetContext = () => ContentExplorerContext;

export function serverModLoader(instance: InstanceData) {
	const engine = instance.server_type;
	return engine === 'fabric' || engine === 'forge' || engine === 'neoforge' ? engine : null;
}

export function supportsServerPlugins(instance: InstanceData) {
	return ['paper', 'purpur', 'folia', 'divinemc', 'leaf'].includes(instance.server_type ?? '');
}

function serverTypeFor(instance: InstanceData) {
	return instance.server_type ?? 'paper';
}

function dispatchSearch(
	ctx: ContentExplorerContext,
	query: string,
	categories: string[],
	offset: number,
	index: SortIndex
) {
	const { instance, kind } = ctx;
	switch (kind) {
		case 'mod':
			return searchMods(
				query,
				instance.mc_version,
				serverModLoader(instance) ?? instance.loader,
				categories,
				offset,
				DEFAULT_PAGE_SIZE,
				index,
				!!instance.server_type
			);
		case 'shader':
			return searchShaders(
				query,
				instance.mc_version,
				categories,
				offset,
				DEFAULT_PAGE_SIZE,
				index
			);
		case 'resourcepack':
			return searchResourcepacks(
				query,
				instance.mc_version,
				categories,
				offset,
				DEFAULT_PAGE_SIZE,
				index
			);
		case 'plugin':
			return searchPlugins(
				query,
				instance.mc_version,
				serverTypeFor(instance),
				categories,
				offset,
				DEFAULT_PAGE_SIZE,
				index
			);
		case 'modpack':
			return searchModpacks(
				query,
				instance.mc_version,
				instance.loader,
				categories,
				offset,
				DEFAULT_PAGE_SIZE,
				index
			);
	}
}

function dispatchInstall(
	ctx: ContentExplorerContext,
	projectId: string,
	versionId: string | undefined
) {
	const { instance, kind } = ctx;
	switch (kind) {
		case 'mod':
			return installMod(
				instance.name,
				projectId,
				instance.mc_version,
				serverModLoader(instance) ?? instance.loader,
				versionId
			);
		case 'shader':
			return installShader(instance.name, projectId, instance.mc_version, versionId);
		case 'resourcepack':
			return installResourcepack(instance.name, projectId, instance.mc_version, versionId);
		case 'plugin':
			return installPlugin(
				instance.name,
				projectId,
				instance.mc_version,
				serverTypeFor(instance),
				versionId
			);
		case 'modpack':
			// Los modpacks no tienen dropdown de versiones (ver
			// ModpacksPanel.svelte original) — siempre la última compatible,
			// `versionId` nunca llega poblado para este kind.
			return installModpack(instance.name, projectId, instance.mc_version, instance.loader);
	}
}

function dispatchVersions(
	ctx: ContentExplorerContext,
	projectId: string
): Promise<ModVersionSummary[]> {
	const { instance, kind } = ctx;
	switch (kind) {
		case 'mod':
			return getModVersions(
				projectId,
				instance.mc_version,
				serverModLoader(instance) ?? instance.loader
			);
		case 'shader':
			return getShaderVersions(projectId, instance.mc_version);
		case 'resourcepack':
			return getResourcepackVersions(projectId, instance.mc_version);
		case 'plugin':
			return getPluginVersions(projectId, instance.mc_version, serverTypeFor(instance));
		case 'modpack':
			// Sin dropdown de versiones para modpacks — ver dispatchInstall.
			return Promise.resolve([]);
	}
}

function dispatchProjectDetail(
	ctx: ContentExplorerContext,
	projectId: string
): Promise<ContentProjectDetail> {
	switch (ctx.kind) {
		case 'mod':
			return getModProjectDetail(projectId);
		case 'shader':
			return getShaderProjectDetail(projectId);
		case 'resourcepack':
			return getResourcepackProjectDetail(projectId);
		case 'plugin':
			return getPluginProjectDetail(projectId);
		case 'modpack':
			return getModpackProjectDetail(projectId);
	}
}

const DETAIL_CACHE_TTL_MS = 10 * 60 * 1000;

export interface ExplorerSnapshot {
	query: string;
	selectedCategories: Set<string>;
	sortIndex: SortIndex;
	offset: number;
	results: ModSearchHit[];
	totalHits: number;
	loading: boolean;
	errorKind: SearchErrorKind | null;
	errorMessage: string | null;
	installingId: string | null;
	pendingIds: string[];
	installError: string | null;
	openVersionsFor: string | null;
	versionOptions: ModVersionSummary[];
	loadingVersions: boolean;
	detailProjectId: string | null;
	detailHit: ModSearchHit | null;
	detail: ContentProjectDetail | null;
	detailLoading: boolean;
	detailError: string | null;
}

export class ContentExplorer {
	readonly store = createStore<ExplorerSnapshot>(() => ({
		query: '',
		selectedCategories: new Set(),
		sortIndex: 'downloads',
		offset: 0,
		results: [],
		totalHits: 0,
		loading: false,
		errorKind: null,
		errorMessage: null,
		installingId: null,
		pendingIds: [],
		installError: null,
		openVersionsFor: null,
		versionOptions: [],
		loadingVersions: false,
		detailProjectId: null,
		detailHit: null,
		detail: null,
		detailLoading: false,
		detailError: null
	}));
	private disposed = false;
	dispose() {
		this.disposed = true;
		clearTimeout(this.debounceTimer);
		this.searchToken++;
		this.versionsToken++;
		this.closeDetail();
	}

	private getCtx: GetContext;

	// ── Búsqueda / paginación / orden ──────────────────────────────────
	get query() {
		return this.store.getState().query;
	}
	set query(value: ExplorerSnapshot['query']) {
		this.store.setState({ query: value });
	}
	get selectedCategories() {
		return this.store.getState().selectedCategories;
	}
	set selectedCategories(value: ExplorerSnapshot['selectedCategories']) {
		this.store.setState({ selectedCategories: value });
	}
	/** Sin búsqueda de texto, Relevancia no significa nada — se arranca en
	 * "más descargados" (pedido del cliente) y se corrige sola si el
	 * usuario tipea algo (ver `setQuery`). */
	get sortIndex() {
		return this.store.getState().sortIndex;
	}
	set sortIndex(value: ExplorerSnapshot['sortIndex']) {
		this.store.setState({ sortIndex: value });
	}
	get offset() {
		return this.store.getState().offset;
	}
	set offset(value: ExplorerSnapshot['offset']) {
		this.store.setState({ offset: value });
	}
	readonly limit = DEFAULT_PAGE_SIZE;
	get results() {
		return this.store.getState().results;
	}
	set results(value: ExplorerSnapshot['results']) {
		this.store.setState({ results: value });
	}
	get totalHits() {
		return this.store.getState().totalHits;
	}
	set totalHits(value: ExplorerSnapshot['totalHits']) {
		this.store.setState({ totalHits: value });
	}
	get loading() {
		return this.store.getState().loading;
	}
	set loading(value: ExplorerSnapshot['loading']) {
		this.store.setState({ loading: value });
	}
	get errorKind() {
		return this.store.getState().errorKind;
	}
	set errorKind(value: ExplorerSnapshot['errorKind']) {
		this.store.setState({ errorKind: value });
	}
	get errorMessage() {
		return this.store.getState().errorMessage;
	}
	set errorMessage(value: ExplorerSnapshot['errorMessage']) {
		this.store.setState({ errorMessage: value });
	}

	// ── Instalación / versiones ────────────────────────────────────────
	get installingId() {
		return this.store.getState().installingId;
	}
	set installingId(value: ExplorerSnapshot['installingId']) {
		this.store.setState({ installingId: value });
	}
	get pendingIds() {
		return this.store.getState().pendingIds;
	}
	set pendingIds(value: ExplorerSnapshot['pendingIds']) {
		this.store.setState({ pendingIds: value });
	}
	get installError() {
		return this.store.getState().installError;
	}
	set installError(value: ExplorerSnapshot['installError']) {
		this.store.setState({ installError: value });
	}
	get openVersionsFor() {
		return this.store.getState().openVersionsFor;
	}
	set openVersionsFor(value: ExplorerSnapshot['openVersionsFor']) {
		this.store.setState({ openVersionsFor: value });
	}
	get versionOptions() {
		return this.store.getState().versionOptions;
	}
	set versionOptions(value: ExplorerSnapshot['versionOptions']) {
		this.store.setState({ versionOptions: value });
	}
	get loadingVersions() {
		return this.store.getState().loadingVersions;
	}
	set loadingVersions(value: ExplorerSnapshot['loadingVersions']) {
		this.store.setState({ loadingVersions: value });
	}

	// ── Ficha de proyecto (sub-vista de detalle) ───────────────────────
	get detailProjectId() {
		return this.store.getState().detailProjectId;
	}
	set detailProjectId(value: ExplorerSnapshot['detailProjectId']) {
		this.store.setState({ detailProjectId: value });
	}
	/** Snapshot del `ModSearchHit` desde el que se abrió — ver `openDetail`. */
	get detailHit() {
		return this.store.getState().detailHit;
	}
	set detailHit(value: ExplorerSnapshot['detailHit']) {
		this.store.setState({ detailHit: value });
	}
	get detail() {
		return this.store.getState().detail;
	}
	set detail(value: ExplorerSnapshot['detail']) {
		this.store.setState({ detail: value });
	}
	get detailLoading() {
		return this.store.getState().detailLoading;
	}
	set detailLoading(value: ExplorerSnapshot['detailLoading']) {
		this.store.setState({ detailLoading: value });
	}
	get detailError() {
		return this.store.getState().detailError;
	}
	set detailError(value: ExplorerSnapshot['detailError']) {
		this.store.setState({ detailError: value });
	}
	private detailCache = new Map<string, { fetchedAt: number; detail: ContentProjectDetail }>();

	private searchToken = 0;
	private versionsToken = 0;
	private debounceTimer: ReturnType<typeof setTimeout> | undefined;

	constructor(getCtx: GetContext) {
		this.getCtx = getCtx;
	}

	get hasQuery() {
		return this.query.trim().length > 0;
	}

	get page() {
		return Math.floor(this.offset / this.limit) + 1;
	}

	get totalPages() {
		return Math.max(1, Math.ceil(this.totalHits / this.limit));
	}

	get hasNextPage() {
		return this.offset + this.limit < this.totalHits;
	}

	get hasPrevPage() {
		return this.offset > 0;
	}

	/** `null` cuando no hubo error — ver `errorKind` para distinguir cuál. */
	private async runSearch() {
		if (this.disposed) return;
		clearTimeout(this.debounceTimer);
		const token = ++this.searchToken;
		this.loading = true;
		this.errorKind = null;
		this.errorMessage = null;
		try {
			const page = await dispatchSearch(
				this.getCtx(),
				this.query,
				[...this.selectedCategories],
				this.offset,
				this.sortIndex
			);
			if (token !== this.searchToken) return;
			this.results = page.hits;
			this.totalHits = page.total_hits;
		} catch (e) {
			if (token !== this.searchToken) return;
			const { kind, message } = classifyError(e);
			this.errorKind = kind;
			this.errorMessage = message;
			this.results = [];
			this.totalHits = 0;
		} finally {
			if (token === this.searchToken) this.loading = false;
		}
	}

	/** Debounce de 300ms, igual al que ya tenía ContentManager.svelte — se
	 * dispara igual con `query` vacío (así se ve el listado "populares" por
	 * defecto al entrar, sin que el usuario tenga que escribir nada; ver
	 * pedido del cliente de "exploración sin búsqueda"). */
	private scheduleSearch() {
		this.searchToken++;
		clearTimeout(this.debounceTimer);
		this.debounceTimer = setTimeout(() => this.runSearch(), 300);
	}

	/** Llamar una vez al montar la vista — trae el listado inicial sin que
	 * el usuario tenga que tocar nada. */
	init() {
		this.runSearch();
	}

	/** Instancia/kind cambiaron bajo la misma vista montada — vuelve a
	 * página 1 e invalida resultados viejos (pedido explícito del
	 * cliente). */
	resetForNewContext() {
		this.offset = 0;
		this.results = [];
		this.versionsToken++;
		this.openVersionsFor = null;
		this.closeDetail();
		this.runSearch();
	}

	setQuery(q: string) {
		this.query = q;
		this.offset = 0;
		// Con query vacío, "Relevancia" no tiene sentido (regla del
		// cliente) — si el usuario borra todo el texto, se vuelve al
		// default de descubrimiento en vez de dejar un orden que ya no
		// aplica.
		if (!q.trim() && this.sortIndex === 'relevance') this.sortIndex = 'downloads';
		this.scheduleSearch();
	}

	toggleCategory(cat: string) {
		const next = new Set(this.selectedCategories);
		if (next.has(cat)) next.delete(cat);
		else next.add(cat);
		this.selectedCategories = next;
		this.offset = 0;
		this.scheduleSearch();
	}

	clearCategories() {
		if (this.selectedCategories.size === 0) return;
		this.selectedCategories = new Set();
		this.offset = 0;
		this.scheduleSearch();
	}

	setSort(index: SortIndex) {
		this.sortIndex = index;
		this.offset = 0;
		this.scheduleSearch();
	}

	goToNextPage() {
		if (!this.hasNextPage || this.loading) return;
		this.offset += this.limit;
		this.runSearch();
	}

	goToPrevPage() {
		if (!this.hasPrevPage || this.loading) return;
		this.offset = Math.max(0, this.offset - this.limit);
		this.runSearch();
	}

	/** `onInstalled` para que el caller refresque su propia lista de
	 * instalados (`ContentManager.svelte` ya tiene `refreshInstalled` —
	 * no se duplica esa lógica acá). */
	async install(
		projectId: string,
		versionId: string | undefined,
		onInstalled?: () => void | Promise<void>
	) {
		if (this.pendingIds.includes(projectId)) return;
		this.pendingIds = [...this.pendingIds, projectId];
		this.installingId = projectId;
		this.installError = null;
		try {
			const ctx = this.getCtx();
			await coalesceInstall(`${ctx.instance.uuid}/${ctx.kind}/${projectId}`, () =>
				dispatchInstall(ctx, projectId, versionId)
			);
			this.openVersionsFor = null;
			await onInstalled?.();
		} catch (e) {
			this.installError = String(e);
		} finally {
			this.pendingIds = this.pendingIds.filter((id) => id !== projectId);
			this.installingId = this.pendingIds.at(-1) ?? null;
		}
	}

	/** Lista de versiones compatibles para la ficha de proyecto — separado
	 * de `toggleVersions` a propósito: ese método maneja el estado
	 * compartido `openVersionsFor`/`versionOptions` del dropdown inline de
	 * cada fila, y esto no debería pisarlo ni depender de él. */
	getVersionsFor(projectId: string): Promise<ModVersionSummary[]> {
		return dispatchVersions(this.getCtx(), projectId);
	}

	async toggleVersions(projectId: string) {
		if (this.openVersionsFor === projectId) {
			this.versionsToken++;
			this.openVersionsFor = null;
			return;
		}
		this.openVersionsFor = projectId;
		this.versionOptions = [];
		this.loadingVersions = true;
		const token = ++this.versionsToken;
		try {
			const options = await dispatchVersions(this.getCtx(), projectId);
			if (token === this.versionsToken) this.versionOptions = options;
		} catch {
			if (token === this.versionsToken) this.versionOptions = [];
		} finally {
			if (token === this.versionsToken) this.loadingVersions = false;
		}
	}

	/** Abre la ficha de detalle — sub-vista interna, no desmonta nada de la
	 * búsqueda (query/filtros/orden/página quedan intactos para cuando se
	 * cierre). Caché de 10 min en memoria, misma duración que la del
	 * backend (ver `project_cache.rs`) — evita pedir de nuevo si se
	 * abre/cierra el mismo proyecto varias veces en la misma sesión.
	 *
	 * `hit` es opcional: si se tiene a mano el `ModSearchHit` del que se
	 * abrió la ficha (desde una fila de resultados), se guarda para poder
	 * mostrar su `author` — `GET /project/{id}` de Modrinth no lo expone
	 * (ver `ContentProjectDetail` en Rust). Sin `hit` (ej. se llega por
	 * otro camino) la ficha simplemente no muestra autor. */
	async openDetail(projectId: string, hit?: ModSearchHit) {
		this.detailProjectId = projectId;
		this.detailHit = hit ?? null;
		this.detailError = null;
		const cached = this.detailCache.get(projectId);
		if (cached && Date.now() - cached.fetchedAt < DETAIL_CACHE_TTL_MS) {
			this.detail = cached.detail;
			this.detailLoading = false;
			return;
		}
		this.detail = null;
		this.detailLoading = true;
		try {
			const d = await dispatchProjectDetail(this.getCtx(), projectId);
			this.detailCache.set(projectId, { fetchedAt: Date.now(), detail: d });
			if (this.detailProjectId === projectId) this.detail = d;
		} catch (e) {
			if (this.detailProjectId === projectId) this.detailError = String(e);
		} finally {
			if (this.detailProjectId === projectId) this.detailLoading = false;
		}
	}

	closeDetail() {
		this.detailProjectId = null;
		this.detailHit = null;
		this.detail = null;
		this.detailError = null;
	}
}

export function createContentExplorer(getCtx: GetContext): ContentExplorer {
	return new ContentExplorer(getCtx);
}
