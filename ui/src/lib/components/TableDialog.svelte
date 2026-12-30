<script lang="ts">
	import Dialog from './Dialog.svelte';
	import { t } from '#lib/i18n.svelte.ts';

	let {
		oncreate
	}: {
		oncreate: (describe: string, topic: string) => void;
	} = $props();

	let dialog: Dialog;
	let describe = $state('');
	let topic = $state('');
	let field = $state<HTMLTextAreaElement>();

	export function show() {
		describe = '';
		topic = '';
		dialog.show();
		field?.focus();
	}

	function submit(event: SubmitEvent) {
		event.preventDefault();
		oncreate(describe.trim(), topic.trim());
		dialog.close();
	}
</script>

<Dialog bind:this={dialog} title={t('table.title')}>
	<form class="form" onsubmit={submit}>
		<div class="field">
			<label for="table-describe">{t('table.describe_label')}</label>
			<textarea
				id="table-describe"
				rows="3"
				bind:this={field}
				bind:value={describe}
				placeholder={t('table.describe_placeholder')}
			></textarea>
		</div>
		<div class="field">
			<label for="table-topic">{t('report.topic')}</label>
			<input id="table-topic" bind:value={topic} placeholder={t('report.topic_placeholder')} />
		</div>
		<p class="hint">{t('table.hint')}</p>
		<button class="submit" disabled={!describe.trim()}>{t('table.submit')}</button>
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
