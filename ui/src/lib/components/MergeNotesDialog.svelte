<script lang="ts">
	import { api, describe, type Note, type NoteSummary } from '#lib/api.ts';
	import Dialog from './Dialog.svelte';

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

	const intoTitle = $derived(notes.find((n) => n.id === into)?.title || 'Untitled note');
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

<Dialog bind:this={dialog} title="Merge notes">
	{#if others.length === 0}
		<p class="hint">This is the only note here. Save another answer or start a second note first.</p>
	{:else}
		<form class="form" onsubmit={submit}>
			<fieldset>
				<legend class="visually-hidden">Notes to merge into {intoTitle}</legend>
				{#each others as note (note.id)}
					<label class="choice">
						<input type="checkbox" value={note.id} bind:group={chosen} />
						<span class="title">{note.title || 'Untitled note'}</span>
					</label>
				{/each}
			</fieldset>
			<p class="hint">
				Each note you pick is added to the end of “{intoTitle}”, under its own title, and then removed. This can't be undone.
			</p>
			<button class="submit" disabled={busy || chosen.length === 0}>{busy ? 'Merging…' : 'Merge notes'}</button>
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