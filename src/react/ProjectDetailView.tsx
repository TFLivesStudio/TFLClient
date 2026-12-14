import { useEffect, useMemo, useRef, useState } from 'react';
import { marked } from 'marked';
import DOMPurify from 'dompurify';
import {
	ArrowLeft,
	Download,
	Check,
	Loader2,
	ExternalLink,
	Github,
	BookOpen,
	MessageCircle,
	AlertCircle
} from 'lucide-react';
import type { ModSearchHit, ContentProjectDetail, ModVersionSummary } from '$lib/types/types';
import { openContentProjectLink } from '$lib/api/content';
import { t } from '$lib/i18n/index';
import './content-project.css';
export type ProjectDetailProps = {
	kind: 'mod' | 'shader' | 'resourcepack' | 'plugin' | 'modpack';
	projectId: string;
	hit: ModSearchHit | null;
	detail: ContentProjectDetail | null;
	loading: boolean;
	error: string | null;
	installed: boolean;
	installing: boolean;
	onBack: () => void;
	onInstall: (versionId?: string) => void;
	loadVersions: (projectId: string) => Promise<ModVersionSummary[]>;
};
function date(iso: string) {
	if (!iso) return '';
	const time = Date.parse(iso);
	return Number.isNaN(time) ? iso : new Date(time).toLocaleDateString();
}
export function ProjectDetailView(p: ProjectDetailProps) {
	const [versions, setVersions] = useState<ModVersionSummary[]>([]);
	const [loadingVersions, setLoadingVersions] = useState(false);
	const [versionError, setVersionError] = useState('');
	const latest = useRef(p.loadVersions);
	latest.current = p.loadVersions;
	const html = useMemo(
		() =>
			p.detail ? DOMPurify.sanitize(marked.parse(p.detail.body, { async: false }) as string) : '',
		[p.detail?.body]
	);
	useEffect(() => {
		if (p.kind === 'modpack') return;
		let active = true;
		setVersions([]);
		setLoadingVersions(true);
		setVersionError('');
		void latest
			.current(p.projectId)
			.then((v) => {
				if (active) setVersions(v);
			})
			.catch((e) => {
				if (active) setVersionError(String(e));
			})
			.finally(() => {
				if (active) setLoadingVersions(false);
			});
		return () => {
			active = false;
		};
	}, [p.kind, p.projectId]);
	const d = p.detail;
	const links = d
		? ([
				[d.source_url, Github, t('projectDetail.sourceLink')],
				[d.wiki_url, BookOpen, t('projectDetail.wikiLink')],
				[d.discord_url, MessageCircle, t('projectDetail.discordLink')],
				[d.issues_url, AlertCircle, t('projectDetail.issuesLink')]
			] as const)
		: [];
	return (
		<div className="project-detail react-project-detail">
			<button type="button" className="back-btn" onClick={p.onBack}>
				<ArrowLeft size={14} />
				{t('contentManager.backToResults')}
			</button>
			{p.loading ? (
				<div className="centered" role="status">
					<Loader2 size={20} className="spin" />
				</div>
			) : p.error ? (
				<div className="centered error" role="alert">
					<AlertCircle size={16} />
					<span>
						{t('projectDetail.loadFailed')}: {p.error}
					</span>
				</div>
			) : (
				d && (
					<>
						<div className="header">
							{d.icon_url ? (
								<img className="icon" src={d.icon_url} alt="" />
							) : (
								<div className="icon icon-fallback" />
							)}
							<div className="header-info">
								<h2>{d.title}</h2>
								{p.hit?.author && <span className="author">{p.hit.author}</span>}
								<div className="stats">
									<span>{t('projectDetail.downloads', { count: d.downloads })}</span>
									<span>{t('projectDetail.followers', { count: d.followers })}</span>
								</div>
							</div>
							{p.installed ? (
								<span className="installed-badge" title={t('contentManager.alreadyInstalled')}>
									<Check size={16} />
								</span>
							) : (
								<button
									data-pixel-control="primary"
									type="button"
									className="install-btn"
									disabled={p.installing}
									onClick={() => p.onInstall()}
								>
									{p.installing ? <Loader2 size={16} className="spin" /> : <Download size={16} />}
									{t('common.install')}
								</button>
							)}
						</div>
						{d.categories.length > 0 && (
							<div className="chips">
								{d.categories.map((c) => (
									<span className="chip" key={c}>
										{c}
									</span>
								))}
							</div>
						)}
						<p className="dates">
							{t('projectDetail.published', { date: date(d.published) })} ·{' '}
							{t('projectDetail.updated', { date: date(d.updated) })}
						</p>
						{d.gallery.length > 0 && (
							<div className="gallery">
								{d.gallery.map((img) => (
									<img key={img.url} src={img.url} alt={img.title ?? ''} loading="lazy" />
								))}
							</div>
						)}
						<div
							className="description"
							dangerouslySetInnerHTML={{ __html: html }}
							onClick={(e) => {
								const a = (e.target as Element).closest('a');
								if (a) {
									e.preventDefault();
									void openContentProjectLink(a.href);
								}
							}}
						/>
						{p.kind !== 'modpack' && (
							<section className="versions-section">
								<h3>{t('projectDetail.versions')}</h3>
								{loadingVersions ? (
									<Loader2 size={14} className="spin" />
								) : versionError ? (
									<p role="alert">{versionError}</p>
								) : !versions.length ? (
									<p className="hint">{t('contentManager.noCompatibleVersions')}</p>
								) : (
									<div className="versions-list">
										{versions.map((v) => (
											<button
												key={v.id}
												type="button"
												className="version-row"
												disabled={p.installing}
												onClick={() => p.onInstall(v.id)}
											>
												<span>{v.version_number || v.name}</span>
												<span className="version-date">{date(v.date_published)}</span>
											</button>
										))}
									</div>
								)}
							</section>
						)}
						<section className="links-section">
							<h3>{t('projectDetail.links')}</h3>
							<div className="links">
								{links.map(
									([url, Icon, label]) =>
										url && (
											<button
												type="button"
												className="link-btn"
												key={label}
												onClick={() => void openContentProjectLink(url)}
											>
												<Icon size={13} />
												{label}
												<ExternalLink size={11} />
											</button>
										)
								)}
								<button
									type="button"
									className="link-btn"
									onClick={() =>
										void openContentProjectLink(
											'https://modrinth.com/' + p.kind + '/' + p.projectId
										)
									}
								>
									{t('projectDetail.openOnModrinth')}
									<ExternalLink size={11} />
								</button>
							</div>
						</section>
					</>
				)
			)}
		</div>
	);
}
