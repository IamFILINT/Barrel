<script lang="ts">
	import { lang, langAuto, t } from '#lib/i18n.svelte.ts';

	function cycle() {
		langAuto.cycle();
	}
</script>

<button class="lang" onclick={cycle} aria-label={t('language')} title={t('language')}>
	{#if langAuto.value}
		{t('language.auto')}
	{:else if lang.value === 'fa'}
		{t('language.en')}
	{:else}
		{t('language.fa')}
	{/if}
</button>

<style>
	.lang {
		padding: 0;
		border: 0;
		background: none;
		color: var(--ink-2);
		font-size: var(--t-xs);
		font-style: italic;
		cursor: pointer;
	}
	.lang:hover {
		color: var(--ink);
	}
</style>