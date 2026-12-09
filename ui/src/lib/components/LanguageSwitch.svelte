<script lang="ts">
	import { lang, t } from '#lib/i18n.svelte.ts';

	function toggle() {
		lang.value = lang.value === 'fa' ? 'en' : 'fa';
	}
</script>

<button class="lang" onclick={toggle} aria-label={t('language')} title={t('language')}>
	{lang.value === 'fa' ? t('language.en') : t('language.fa')}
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