import { useLayoutEffect, useRef } from 'react';
import type { Component } from 'svelte';
import { mountLegacy } from './legacy.svelte';

export function LegacyView<Props extends Record<string, unknown>>({
	component,
	props
}: {
	component: Component<Props>;
	props: NoInfer<Props>;
}) {
	const target = useRef<HTMLDivElement>(null);
	const current = useRef<ReturnType<typeof mountLegacy<Props>>>(null);
	useLayoutEffect(() => {
		if (!target.current) return;
		const view = mountLegacy(component, target.current, props);
		current.current = view;
		return () => {
			view.destroy();
			current.current = null;
		};
	}, [component]);
	useLayoutEffect(() => {
		current.current?.update(props);
	}, [props]);
	return <div ref={target} className="tfl-legacy-view" />;
}
