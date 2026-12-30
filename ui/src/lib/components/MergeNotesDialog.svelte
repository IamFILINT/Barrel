<script lang="ts">
	import { api, describe, type Note, type NoteSummary } from '#lib/api.ts';
	import Dialog from './Dialog.svelte';
	import { t } from '#lib/i18n.svelte.ts';

	let {
		slug,
		notes,
		onmerged
	}: {
		slug: string;
		/** Every note in the notebook; the one being merged into is left out. */
		notes: NoteSummary[];
		onmerged: (note: Note) => void;
	} = $props();

	let dialog: Dialog;
	let into = $state('');
	let chosen = $state<string[]>([]);
	let busy = $state(false);
	let problem = $state<string | null>(null);

	const intoTitle = $derived(notes.find((n) => n.id === into)?.title || t('search.untitled_note'));
	const others = $derived(notes.filter((n) => n.id !== into));

	export function show(noteId: string) {
		into = noteId;
		chosen = [];
		problem = null;
		dialog.show();
	}

	async function submit(event: SubmitEvent) {
		event.preventDefault();
		busy = true;
		problem = null;
		try {
			const merged = await api.mergeNotes(slug, into, chosen);
			dialog.close();
			onmerged(merged);
		} catch (e) {
			problem = describe(e);
		} finally {
			busy = false;
		}
	}
</script>

<Dialog bind:this={dialog} title={t('merge.title')}>
	{#if others.length === 0}
		<p class="hint">{t('merge.only_note')}</p>
	{:else}
		<form class="form" onsubmit={submit}>
			<fieldset>
				<legend class="visually-hidden">{t('merge.legend', { title: intoTitle })}</legend>
				{#each others as note (note.id)}
					<label class="choice">
						<input type="checkbox" value={note.id} bind:group={chosen} />
						<span class="title">{note.title || t('search.untitled_note')}</span>
					</label>
				{/each}
			</fieldset>
			<p class="hint">{t('merge.hint', { title: intoTitle })}</p>
			<button class="submit" disabled={busy || chosen.length === 0}
				>{busy ? t('merge.merging') : t('note.merge')}</button
			>
			{#if problem}<p class="problem" role="alert">{problem}</p>{/if}
		</form>
	{/if}
</Dialog>

<style>
	.form {
		display: flex;
		flex-direction: column;
		gap: 1.25rem;
	}
	fieldset {
		display: flex;
		flex-direction: column;
		gap: 0.5rem;
		margin: 0;
		padding: 0;
		border: 0;
	}
	.choice {
		display: flex;
		align-items: center;
		gap: 0.65rem;
		font-size: var(--t-s);
	}
	.choice input[type='checkbox'] {
		width: 1rem;
		height: 1rem;
		margin: 0;
		padding: 0;
		box-shadow: none;
		accent-color: var(--rubric);
	}
	.choice .title {
		font-style: italic;
	}
	.hint {
		margin: 0;
		font-size: var(--t-xs);
		font-style: italic;
		color: var(--ink-2);
	}
</style>