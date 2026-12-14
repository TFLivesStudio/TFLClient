import type { ReactNode } from 'react';
import { setting, isSettingVisible, type SettingId } from '$lib/settings/catalog';
import { experience } from '$lib/state/experience';
import { tr } from '$lib/i18n/experience';
import { useStore } from 'zustand';
import { projectState } from '$lib/state/observable';
import './console.css';
const modeState = projectState(() => experience.mode);
export function SettingGroup({
	id,
	hint = '',
	hideHeading = false,
	children
}: {
	id: SettingId;
	hint?: string;
	hideHeading?: boolean;
	children: ReactNode;
}) {
	const mode = useStore(modeState, (s) => s.value),
		item = setting(id);
	if (!isSettingVisible(id, mode)) return null;
	return (
		<section
			className="setting-group react-setting-group"
			data-setting={id}
			tabIndex={-1}
			aria-labelledby={'setting-' + id}
		>
			<header className={hideHeading ? 'visually-hidden' : undefined}>
				<h4 id={'setting-' + id}>{tr(item.label[0], item.label[1])}</h4>
				{hint && mode === 'advanced' && <p>{hint}</p>}
			</header>
			<div className="setting-content">{children}</div>
		</section>
	);
}
