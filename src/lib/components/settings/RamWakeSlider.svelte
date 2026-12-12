<script lang="ts">
	import { createElement } from 'react';
	import { createRoot } from 'react-dom/client';
	import WakeSlider from '../../../react/controls/WakeSlider';

	let {
		value,
		max,
		label,
		onChange
	}: { value: number; max: number; label: string; onChange: (value: number) => void } = $props();
	let target: HTMLDivElement;
	let root = $state<ReturnType<typeof createRoot>>();

	$effect(() => {
		const view = createRoot(target);
		root = view;
		return () => queueMicrotask(() => view.unmount());
	});

	$effect(() =>
		root?.render(
			createElement(WakeSlider, {
				value,
				max,
				min: 512,
				step: 256,
				ariaLabel: label,
				onChange,
				height: 32,
				restHeight: 8,
				fillColor: 'var(--accent)',
				trackColor: 'var(--border)',
				crestColor: 'var(--text-accent)',
				showValue: true,
				formatValue: (mb) => mb + ' MB'
			})
		)
	);
</script>

<div bind:this={target} class="ram-wake"></div>

<style>
	.ram-wake {
		margin-block: 12px;
	}
</style>
