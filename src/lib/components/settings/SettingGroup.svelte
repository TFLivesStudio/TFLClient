<script lang="ts">
	import type { Snippet } from 'svelte';
	import { setting, isSettingVisible, type SettingId } from '$lib/settings/catalog';
	import { experience } from '$lib/state/experience.svelte';
	import { tr } from '$lib/i18n/experience';
	let {
		id,
		hint = '',
		hideHeading = false,
		children
	}: { id: SettingId; hint?: string; hideHeading?: boolean; children: Snippet } = $props();
	const item = $derived(setting(id));
</script>

{#if isSettingVisible(id, experience.mode)}<section
		class="setting-group"
		data-setting={id}
		tabindex="-1"
		aria-labelledby={`setting-${id}`}
	>
		<header class:visually-hidden={hideHeading}>
			<h4 id={`setting-${id}`}>{tr(item.label[0], item.label[1])}</h4>
			{#if hint && experience.mode === 'advanced'}<p>{hint}</p>{/if}
		</header>
		<div class="setting-content">{@render children()}</div>
	</section>{/if}

<style>
	.visually-hidden {
		position: absolute;
		width: 1px;
		height: 1px;
		padding: 0;
		overflow: hidden;
		clip-path: inset(50%);
		white-space: nowrap;
	}
	.setting-group {
		min-width: 0;
		scroll-margin-top: 20px;
		padding: 0 0 26px;
		border-bottom: 1px solid var(--border);
	}
	header {
		margin-bottom: 14px;
	}
	h4 {
		margin: 0;
		font-size: 15px;
		font-weight: 650;
		color: var(--text-primary);
	}
	p {
		font-size: 12px;
		line-height: 1.65;
		color: var(--text-secondary);
		margin: 6px 0 0;
		max-width: 72ch;
	}
	.setting-content {
		min-width: 0;
	}
	.setting-group:focus-visible {
		outline: 2px solid var(--accent);
		outline-offset: 8px;
	}
	.setting-group:global([data-highlighted]) {
		outline: 2px solid var(--accent);
		outline-offset: 8px;
		background: color-mix(in srgb, var(--accent) 5%, transparent);
	}
	.setting-content :global(> section > .section-label) {
		display: none;
	}
</style>
