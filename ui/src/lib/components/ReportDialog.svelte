<script lang="ts">
	import type { ReportKind } from '#lib/api.ts';
	import Choice from './Choice.svelte';
	import Dialog from './Dialog.svelte';
	import { t } from '#lib/i18n.svelte.ts';

	let {
		oncreate
	}: {
		oncreate: (kind: ReportKind, topic: string, instructions: string) => void;
	} = $props();

	const INSTRUCTIONS_MAX = 5_000;
	const about = (kind: ReportKind) => t(`report.about.${kind}`);

	let dialog: Dialog;
	let kind = $state<ReportKind>('study-guide');
	let topic = $state('');
	let instructions = $state('');
	let topicField = $state<HTMLInputElement>();

	export function show() {
		topic = '';
		dialog.show();
		topicField?.focus();
	}

	function submit(event: SubmitEvent) {
		event.preventDefault();
		oncreate(kind, topic.trim(), instructions.trim());
		dialog.close();
	}
</script>

<Dialog bind:this={dialog} title={t('report.title')}>
	<form class="form" onsubmit={submit}>
		<Choice
			legend={t('report.kind')}
			name="report-kind"
			options={[
				{ value: 'study-guide', label: t('report.study_guide') },
				{ value: 'briefing', label: t('report.briefing') },
				{ value: 'timeline', label: t('report.timeline') },
				{ value: 'faq', label: t('report.faq') },
				{ value: 'custom', label: t('report.custom') }
			]}
			bind:value={kind}
		/>
		<p class="hint">{about(kind)} {t('report.about_suffix')}</p>
		{#if kind === 'custom'}
			<div class="field">
				<label for="report-instructions">{t('report.describe')}</label>
				<textarea
					id="report-instructions"
					rows="4"
					maxlength={INSTRUCTIONS_MAX}
					bind:value={instructions}
					placeholder={t('report.describe_placeholder')}
				></textarea>
			</div>
		{/if}
		<div class="field">
			<label for="report-topic">{t('report.topic')}</label>
			<input
				id="report-topic"
				bind:this={topicField}
				bind:value={topic}
				placeholder={t('report.topic_placeholder')}
			/>
		</div>
		<button class="submit" disabled={kind === 'custom' && !instructions.trim()}
			>{t('report.submit')}</button
		>
	</form>
</Dialog>

<style>
	.form {
		display: flex;
		flex-direction: column;
		gap: 1.25rem;
	}
	.submit:disabled {
		border-color: var(--line);
		background: transparent;
		color: var(--ink-2);
		cursor: default;
	}
</style>
