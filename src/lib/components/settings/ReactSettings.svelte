<script lang="ts">
	import { createElement } from 'react';
	import { createRoot, type Root } from 'react-dom/client';
	import { BackgroundSettings } from '../../../react/backgrounds/BackgroundSettings';
	import { HomeOrganization } from '../../../react/HomeOrganization';
	let { page, activeTab }: { page: 'home' | 'backgrounds'; activeTab?: 'static' | 'animated' } =
		$props();
	let host: HTMLDivElement;
	let root = $state<Root | null>(null);
	$effect(() => {
		const mounted = createRoot(host);
		root = mounted;
		return () => mounted.unmount();
	});
	$effect(() => {
		if (page === 'home') root?.render(createElement(HomeOrganization));
		else root?.render(createElement(BackgroundSettings, { activeTab }));
	});
</script>

<div class:library-host={page === 'backgrounds'} bind:this={host}></div>

<style>
	.library-host {
		display: flex;
		flex: 1;
		min-height: 0;
	}
</style>
