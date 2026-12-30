<script lang="ts">
	import type { AudioFormat, Difficulty, StudyKind } from '#lib/api.ts';
	import Choice from './Choice.svelte';
	import Dialog from './Dialog.svelte';
	import { t } from '#lib/i18n.svelte.ts';

	type Kind = Exclude<StudyKind, 'mindmap' | 'table' | 'infographic'>;

	let {
		oncreate
	}: {
		oncreate: (kind: Kind, count: number, difficulty: Difficulty, topic: string, format: AudioFormat) => void;
	} = $props();

	let dialog: Dialog;
	let kind = $state<Kind>('flashcards');
	let size = $state<'fewer' | 'standard' | 'more'>('standard');
	let difficulty = $state<Difficulty>('medium');
	let format = $state<AudioFormat>('deep-dive');
	let topic = $state('');

	const COUNTS = {
		flashcards: { fewer: 10, standard: 20, more: 30 },
		quiz: { fewer: 5, standard: 10, more: 15 },
		slides: { fewer: 6, standard: 10, more: 15 },
		audio: { fewer: 20, standard: 40, more: 70 }
	};
	/** A brief is short whatever length is picked. */
	const BRIEF_LINES = 12;
	const counts = $derived(COUNTS[kind]);
	const WORD_KEYS = {
		flashcards: {
			title: 'study.new_flashcards',
			items: 'study.items_cards',
			item: 'study.item_card',
			action: 'study.action_flashcards'
		},
		quiz: {
			title: 'study.new_quiz',
			items: 'study.items_questions',
			item: 'study.item_question',
			action: 'study.action_quiz'
		},
		slides: {
			title: 'study.new_slides',
			items: 'study.items_slides',
			item: 'study.item_slide',
			action: 'study.action_slides'
		},
		audio: {
			title: 'study.new_audio',
			items: 'study.items_length',
			item: 'study.item_line',
			action: 'study.action_audio'
		}
	};
	const words = (kind: Kind) => ({
		title: t(WORD_KEYS[kind].title),
		items: t(WORD_KEYS[kind].items),
		item: t(WORD_KEYS[kind].item),
		action: t(WORD_KEYS[kind].action)
	});
	const formatDesc = (format: AudioFormat) => t(`study.format_desc.${format}`);

	export function show(next: Kind) {
		kind = next;
		topic = '';
		dialog.show();
	}

	function submit(event: SubmitEvent) {
		event.preventDefault();
		const count = kind === 'audio' && format === 'brief' ? BRIEF_LINES : counts[size];
		oncreate(kind, count, difficulty, topic.trim(), format);
		dialog.close();
	}
</script>

<Dialog bind:this={dialog} title={words(kind).title}>
	<form class="form" onsubmit={submit}>
		<div class="field">
			<label for="study-topic">{t('report.topic')}</label>
			<input id="study-topic" bind:value={topic} placeholder={t('report.topic_placeholder')} />
		</div>
		{#if kind === 'audio'}
			<Choice
				legend={t('study.format_label')}
				name="audio-format"
				options={[
					{ value: 'deep-dive', label: t('study.format.deep-dive') },
					{ value: 'brief', label: t('study.format.brief') },
					{ value: 'critique', label: t('study.format.critique') },
					{ value: 'debate', label: t('study.format.debate') }
				]}
				bind:value={format}
			/>
		{/if}
		{#if kind !== 'audio' || format !== 'brief'}
			<Choice
				legend={words(kind).items}
				name="study-size"
				options={kind === 'audio'
					? [
							{ value: 'fewer', label: t('study.short') },
							{ value: 'standard', label: t('study.standard_min') },
							{ value: 'more', label: t('study.long') }
						]
					: [
							{ value: 'fewer', label: t('study.fewer', { count: counts.fewer }) },
							{ value: 'standard', label: t('study.standard', { count: counts.standard }) },
							{ value: 'more', label: t('study.more', { count: counts.more }) }
						]}
				bind:value={size}
			/>
		{/if}
		{#if kind === 'flashcards' || kind === 'quiz'}
			<Choice
				legend={t('study.difficulty')}
				name="study-difficulty"
				options={[
					{ value: 'easy', label: t('study.easy') },
					{ value: 'medium', label: t('study.medium') },
					{ value: 'hard', label: t('study.hard') }
				]}
				bind:value={difficulty}
			/>
		{/if}
		<p class="hint">
			{#if kind === 'audio'}
				{t('study.audio_hint', { format: formatDesc(format) })}
			{:else if kind === 'slides'}
				{t('study.slides_hint')}
			{:else}
				{t(`study.difficulty_hint.${difficulty}`)}
			{/if}
			{t('study.links_note', { item: words(kind).item })}
		</p>
		<button class="submit">{words(kind).action}</button>
	</form>
</Dialog>

<style>
	.form {
		display: flex;
		flex-direction: column;
		gap: 1.25rem;
	}
</style>
