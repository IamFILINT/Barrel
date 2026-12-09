<script lang="ts">
	import { applyTheme, loadTheme, type ThemeChoice } from '#lib/theme.ts';
	import { t } from '#lib/i18n.svelte.ts';

	const options: { value: ThemeChoice; key: string }[] = [
		{ value: 'system', key: 'theme.auto' },
		{ value: 'light', key: 'theme.light' },
		{ value: 'dark', key: 'theme.dark' }
	];
	let choice = $state(loadTheme());
</script>

<fieldset>
	<legend class="visually-hidden">{t('theme')}</legend>
	{#each options as option (option.value)}
		<label class:on={choice === option.value}>
			<input
				class="visually-hidden"
				type="radio"
				name="theme"
				value={option.value}
				bind:group={choice}
				onchange={() => applyTheme(option.value)}
			/>
			{t(option.key)}
		</label>
	{/each}
</fieldset>

<style>
	fieldset {
		display: inline-flex;
		gap: 0.75rem;
		margin: 0;
		padding: 0;
		border: 0;
	}
	label {
		font-size: var(--t-xs);
		font-style: italic;
		color: var(--ink-2);
		cursor: pointer;
	}
	label.on {
		color: var(--ink);
		text-decoration: underline;
		text-decoration-color: var(--rubric);
		text-underline-offset: 0.25em;
	}
	label:has(:focus-visible) {
		outline: 2px solid var(--accent);
		outline-offset: 2px;
	}
</style>
