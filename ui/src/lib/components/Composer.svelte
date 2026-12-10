<script lang="ts">
	import type { Thinking } from '#lib/api.ts';
	import { t } from '#lib/i18n.svelte.ts';

	let {
		sourceCount,
		busy = false,
		thinking,
		onthinking,
		onask,
		onstop,
		onsource
	}: {
		sourceCount: number;
		busy?: boolean;
		/** Current reasoning level; shown as a menu when `onthinking` is set. */
		thinking?: Thinking;
		onthinking?: (level: Thinking) => void;
		onask: (question: string, deep: boolean, web: boolean) => void;
		onstop: () => void;
		/** Opens the source dialog; left out where the page offers no sources. */
		onsource?: () => void;
	} = $props();

	let question = $state('');
	let deep = $state(false);
	let web = $state(false);
	let field: HTMLTextAreaElement;

	export function focus() {
		field.focus();
	}

	/** Puts a suggested question in the box and focuses it. */
	export function fill(text: string) {
		question = text;
		field.focus();
		requestAnimationFrame(grow);
	}

	/** Puts a question back after its answer failed, unless a new one is already typed. */
	export function restore(text: string) {
		if (question.trim()) return;
		question = text;
		requestAnimationFrame(grow);
	}

	/** Clears a restored question once it's asked again some other way. */
	export function forget(text: string) {
		if (question.trim() !== text) return;
		question = '';
		requestAnimationFrame(grow);
	}

	function grow() {
		field.style.height = 'auto';
		field.style.height = `${field.scrollHeight}px`;
	}

	function submit(event: SubmitEvent) {
		event.preventDefault();
		const q = question.trim();
		if (!q) return;
		queueMicrotask(() => onask(q, deep, web));
		question = '';
		deep = false;
		web = false;
		requestAnimationFrame(grow);
	}

	function keydown(event: KeyboardEvent) {
		if (event.key === 'Enter' && !event.shiftKey && !event.isComposing) {
			event.preventDefault();
			field.form?.dispatchEvent(new SubmitEvent('submit', { cancelable: true, bubbles: true }));
		}
	}
</script>

<form class="composer" onsubmit={submit}>
	<label class="visually-hidden" for="question">Question</label>
	<textarea
		id="question"
		rows="1"
		placeholder={sourceCount === 0 ? t('chat.placeholder') : sourceCount === 1 ? t('chat.placeholder.one_source') : t('chat.placeholder.with_sources', { count: sourceCount })}
		bind:value={question}
		bind:this={field}
		oninput={grow}
		onkeydown={keydown}
	></textarea>
	<div class="controls">
		<label class="web">
			<input class="check" type="checkbox" bind:checked={web} aria-describedby="web-hint" />
			{t('web')}
		</label>
		{#if sourceCount > 0}
			<label class="deep">
				<input class="check" type="checkbox" bind:checked={deep} aria-describedby="deep-hint" />
				{t('deep')}
			</label>
		{/if}
		{#if thinking && onthinking}
			<label class="reason" title={t('style.thinking_hint')}>
				<span class="visually-hidden">{t('style.thinking')}</span>
				<select
					value={thinking}
					onchange={(e) => onthinking(e.currentTarget.value as Thinking)}
				>
					<option value="off">{t('style.thinking_off')}</option>
					<option value="low">{t('style.thinking_low')}</option>
					<option value="medium">{t('style.thinking_medium')}</option>
					<option value="high">{t('style.thinking_high')}</option>
				</select>
			</label>
		{/if}
		{#if onsource}
			<button type="button" class="source" onclick={onsource}>
				{sourceCount === 0 ? t('add_sources') : t('sources_count', { count: sourceCount })}
			</button>
		{/if}
		<button type="submit" disabled={!question.trim()}>{t('send')}</button>
		{#if busy}
			<button type="button" class="stop" onclick={onstop}>{t('stop')}</button>
		{/if}
	</div>
</form>
<p id="web-hint" class={web ? 'hint' : 'visually-hidden'}>
	{t('web_hint')}
</p>
<p id="deep-hint" class={deep ? 'hint' : 'visually-hidden'}>
	{t('deep_hint')}
</p>

<style>
	.composer {
		display: flex;
		gap: 0.75rem;
		align-items: flex-end;
		padding: 0.55rem 0.55rem 0.55rem 1rem;
		border-radius: 6px;
		background: var(--raised);
		box-shadow: inset 0 0 0 1px var(--edge);
	}
	.composer:focus-within {
		box-shadow: inset 0 0 0 1px var(--ink);
	}
	textarea {
		flex: 1;
		min-width: 0;
		max-height: 12rem;
		padding: 0.4rem 0;
		border: 0;
		outline: 0;
		background: transparent;
		font-size: var(--t-m);
		line-height: 1.45;
		resize: none;
	}
	textarea::placeholder {
		color: var(--ink-2);
		font-style: italic;
	}
	.controls {
		display: flex;
		gap: 0.75rem;
		align-items: center;
	}
	.deep,
	.web {
		display: flex;
		gap: 0.45rem;
		align-items: center;
		padding: 0.45rem 0.1rem;
		font-size: var(--t-xs);
		font-style: italic;
		color: var(--ink-2);
		white-space: nowrap;
		cursor: pointer;
	}
	.deep:has(:checked),
	.web:has(:checked) {
		color: var(--ink);
	}
	button {
		padding: calc(0.45rem - var(--cap-lift)) 1rem calc(0.45rem + var(--cap-lift));
		border: 1px solid var(--rubric);
		border-radius: 4px;
		background: var(--rubric);
		color: var(--on-accent);
		font-size: var(--t-s);
		font-weight: 600;
		cursor: pointer;
	}
	button:disabled {
		border-color: var(--line);
		background: transparent;
		color: var(--ink-2);
		cursor: default;
	}
	button.source {
		border-color: var(--line);
		background: transparent;
		color: var(--ink-2);
		font-weight: 500;
	}
	button.source:hover {
		border-color: var(--rubric);
		color: var(--rubric);
	}
	.stop {
		background: transparent;
		color: var(--rubric);
	}
	.reason select {
		max-width: 9rem;
		padding: 0.2rem 0.35rem;
		border: 1px solid var(--line);
		border-radius: 4px;
		background: transparent;
		color: var(--ink-2);
		font: inherit;
		font-size: var(--t-xs);
		font-style: italic;
		cursor: pointer;
	}
	.reason select:hover {
		border-color: var(--rubric);
		color: var(--rubric);
	}
	.hint {
		margin: 0.45rem 0 0;
		font-size: var(--t-xs);
		font-style: italic;
		color: var(--ink-2);
	}

	/* Phones: the question gets the full width; options and the button go below. */
	@media (max-width: 719px) {
		.composer {
			flex-wrap: wrap;
			padding: 0.5rem 0.5rem 0.5rem 0.85rem;
		}
		textarea {
			flex-basis: 100%;
		}
		.controls {
			flex: 1;
			justify-content: space-between;
		}
		.controls::before {
			content: '';
			flex: 1;
		}
		button.source {
			order: -1;
		}
	}
</style>
