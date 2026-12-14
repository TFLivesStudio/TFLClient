import { useEffect, useRef, type MouseEvent } from 'react';
import { Download, Star, ChevronDown, Check, Info, Loader2 } from 'lucide-react';
import { tr } from '$lib/i18n/experience';
import { t } from '$lib/i18n/index';
import type { ModSearchHit, ModVersionSummary } from '$lib/types/types';
import './content-explorer.css';
type Props = {
	item: ModSearchHit;
	installed: boolean;
	installing: boolean;
	showFavorite?: boolean;
	isFavorite?: boolean;
	hasVersions?: boolean;
	quickInstall?: boolean;
	versionsOpen?: boolean;
	versionOptions?: ModVersionSummary[];
	loadingVersions?: boolean;
	onInstall: (versionId?: string) => void;
	onToggleFavorite?: () => void;
	onToggleVersions?: () => void;
	onOpenDetail: () => void;
};
function formatDownloads(n: number) {
	return n >= 1e6 ? (n / 1e6).toFixed(1) + 'M' : n >= 1e3 ? (n / 1e3).toFixed(1) + 'K' : String(n);
}
export function ContentResultRow({
	item,
	installed,
	installing,
	showFavorite = false,
	isFavorite = false,
	hasVersions = true,
	quickInstall = true,
	versionsOpen = false,
	versionOptions = [],
	loadingVersions = false,
	onInstall,
	onToggleFavorite,
	onToggleVersions,
	onOpenDetail
}: Props) {
	const timer = useRef<ReturnType<typeof setTimeout> | undefined>(undefined);
	useEffect(() => () => clearTimeout(timer.current), []);
	function detail(e: MouseEvent) {
		clearTimeout(timer.current);
		if (!quickInstall || e.detail === 0) {
			onOpenDetail();
			return;
		}
		if (e.detail < 2) timer.current = setTimeout(onOpenDetail, 550);
	}
	function quick(e: MouseEvent) {
		if (!quickInstall) return;
		clearTimeout(timer.current);
		e.preventDefault();
		e.stopPropagation();
		if (!installed && !installing) onInstall();
	}
	return (
		<div className="react-content-row">
			<div className="result-row anim-fade-in">
				<button
					type="button"
					className="result-icon-btn"
					onClick={detail}
					onDoubleClick={quick}
					aria-label={item.title}
				>
					{item.icon_url ? (
						<img src={item.icon_url} alt="" />
					) : (
						<div className="result-icon-fallback" />
					)}
				</button>
				<div className="result-info">
					<button
						type="button"
						className="result-title-btn"
						onClick={detail}
						onDoubleClick={quick}
						title={
							quickInstall
								? tr(
										'Doble clic para instalar; un clic abre la ficha',
										'Double-click to install; single click opens details'
									)
								: undefined
						}
					>
						<span className="result-title">{item.title}</span>
						<span className="result-meta">
							<Download size={10} />
							{formatDownloads(item.downloads)}
						</span>
					</button>
					<p className="result-desc">{item.description}</p>
				</div>
				<div className="result-actions">
					{showFavorite && (
						<button
							type="button"
							className={'favorite-btn' + (isFavorite ? ' active' : '')}
							onClick={onToggleFavorite}
							aria-label={t('contentManager.favorite')}
							aria-pressed={isFavorite}
						>
							<Star size={14} fill={isFavorite ? 'currentColor' : 'none'} />
						</button>
					)}
					<button
						type="button"
						className="detail-btn"
						onClick={onOpenDetail}
						aria-label={t('contentManager.viewDetail')}
						title={t('contentManager.viewDetail')}
					>
						<Info size={14} />
					</button>
					{hasVersions && (
						<button
							data-pixel-control
							type="button"
							className={'version-toggle' + (versionsOpen ? ' open' : '')}
							aria-expanded={versionsOpen}
							onClick={onToggleVersions}
							aria-label={t('contentManager.viewVersions')}
							title={t('contentManager.viewVersions')}
						>
							<ChevronDown size={13} />
						</button>
					)}
					{installed ? (
						<span className="installed-badge" title={t('contentManager.alreadyInstalled')}>
							<Check size={13} />
						</span>
					) : (
						<button
							data-pixel-control="primary"
							type="button"
							className="install-btn"
							aria-label={tr('Instalar', 'Install') + ' ' + item.title}
							disabled={installing}
							onClick={() => onInstall()}
						>
							{installing ? <Loader2 size={14} className="spin" /> : <Download size={14} />}
						</button>
					)}
				</div>
			</div>
			{hasVersions && versionsOpen && (
				<div className="version-row">
					{loadingVersions ? (
						<Loader2 size={13} className="spin" />
					) : !versionOptions.length ? (
						<span className="hint">{t('contentManager.noCompatibleVersions')}</span>
					) : (
						versionOptions.map((v) => (
							<button
								key={v.id}
								data-pixel-control
								type="button"
								className="version-option"
								disabled={installing}
								onClick={() => onInstall(v.id)}
							>
								{v.version_number || v.name}
							</button>
						))
					)}
				</div>
			)}
		</div>
	);
}
