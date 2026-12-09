<script lang="ts">
	import type { ChatStyle, Goal, Length, Thinking } from '#lib/api.ts';
	import Choice from './Choice.svelte';
	import Dialog from './Dialog.svelte';
	import { t } from '#lib/i18n.svelte.ts';

	let {
		onsave
	}: {
		/** Resolves to an error message, or null once saved. */
		onsave: (style: ChatStyle) => Promise<string | null>;
	} = $props();

	const CUSTOM_MAX = 10_000;
	let dialog: Dialog;
	let goal = $state<Goal>('default');
	let custom = $state('');
	let length = $state<Length>('default');
	let thinking = $state<'' | Thinking>('');
	let problem = $state<string | null>(null);
	let saving = $state(false);

	export function show(style: ChatStyle) {
		goal = style.goal;
		custom = style.custom ?? '';
		length = style.length;
		thinking = style.thinking ?? '';
		problem = null;
		dialog.show();
	}

	async function submit(event: SubmitEvent) {
		event.preventDefault();
		saving = true;
		problem = await onsave({
			goal,
			custom: custom.trim(),
			length,
			...(thinking ? { thinking } : {})
		});
		saving = false;
		if (!problem) dialog.close();
	}
</script>

<Dialog bind:this={dialog} title={t('style.title')}>
	<form class="form" onsubmit={submit}>
		<p class="hint">{t('style.hint')}</p>
		<Choice
			legend={t('style.legend')}
			name="goal"
			options={[
				{ value: 'default', label: t('style.default') },
				{ value: 'tutor', label: t('style.tutor') },
				{ value: 'custom', label: t('style.custom') }
			]}
			bind:value={goal}
		/>
		{#if goal === 'default'}
			<p class="hint">{t('style.default_hint')}</p>
		{:else if goal === 'tutor'}
			<p class="hint">{t('style.tutor_hint')}</p>
		{:else}
			<div class="field">
				<label for="custom-style">{t('style.custom_label')}</label>
				<textarea
					id="custom-style"
					rows="5"
					maxlength={CUSTOM_MAX}
					bind:value={custom}
					placeholder={t('style.custom_placeholder')}
				></textarea>
				<p class="hint">{custom.length.toLocaleString()} {t('style.char_of')} {CUSTOM_MAX.toLocaleString()} {t('style.characters')}</p>
			</div>
		{/if}
		<Choice
			legend={t('style.length')}
			name="length"
			options={[
				{ value: 'shorter', label: t('style.shorter') },
				{ value: 'default', label: t('style.default') },
				{ value: 'longer', label: t('style.longer') }
			]}
			bind:value={length}
		/>
		<div class="field">
			<label for="notebook-thinking">{t('style.thinking')}</label>
			<select id="notebook-thinking" bind:value={thinking}>
				<option value="">{t('style.thinking_default')}</option>
				<option value="default">{t('style.thinking_model')}</option>
				<option value="off">{t('style.thinking_off')}</option>
				<option value="low">{t('style.thinking_low')}</option>
				<option value="medium">{t('style.thinking_medium')}</option>
				<option value="high">{t('style.thinking_high')}</option>
			</select>
		</div>
		{#if problem}<p class="problem" role="alert">{problem}</p>{/if}
		<button class="submit" disabled={saving || (goal === 'custom' && !custom.trim())}>{saving ? t('saving') : t('save')}</button>
	</form>
</Dialog>

<style>
	.form {
		display: flex;
		flex-direction: column;
		gap: 1.25rem;
	}
	select {
		padding: 0.45rem 0.65rem;
		border: 0;
		border-radius: 4px;
		background: var(--page);
		box-shadow: inset 0 0 0 1px var(--edge);
		color: var(--ink);
		font-size: var(--t-s);
	}
	.submit:disabled {
		border-color: var(--line);
		background: transparent;
		color: var(--ink-2);
		cursor: default;
	}
</style>
