import { useEffect, useState } from 'react';
import { useStore } from 'zustand';
import { convertFileSrc } from '@tauri-apps/api/core';
import { getInstanceIconPath } from '$lib/api';
import { iconVersions } from '$lib/state/instanceState';
import { selectionFallbackIcon } from '$lib/selection-identity';
import { instanceEngineIcon } from './engineIcons';
import type { InstanceData } from '$lib/types/types';
import { projectState } from '$lib/state/observable';

const versions = projectState(() => ({ ...iconVersions }));

export function useInstanceIcon(instance: InstanceData) {
	const { uuid, name, selection } = instance;
	const version = useStore(versions, (state) => state.value[name] ?? 0);
	const [resolved, setResolved] = useState<{ key: string; url: string | null } | null>(null);
	const key = JSON.stringify([uuid, name, version]);
	useEffect(() => {
		let active = true;
		void getInstanceIconPath(name)
			.then((path) => {
				if (active) setResolved({ key, url: path ? `${convertFileSrc(path)}?v=${version}` : null });
			})
			.catch(() => {
				if (active) setResolved({ key, url: null });
			});
		return () => {
			active = false;
		};
	}, [key, name, version]);
	return (
		instanceEngineIcon(instance) ??
		(resolved?.key === key ? resolved.url : null) ??
		selectionFallbackIcon(selection)
	);
}
