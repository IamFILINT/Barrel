<script lang="ts">
	import type { Thinking } from '#lib/api.ts';
	import { t } from '#lib/i18n.svelte.ts';

	export type SearchScope = 'web' | 'notebook' | 'hybrid';
	export type ResearchDepth = 'quick' | 'deep' | 'comprehensive';

	let {
		sourceCount,
		busy = false,
		thinking,
		onthinking,
		onask,
		onstop,
		onsource,
		scope = 'hybrid',
		onscope,
		depth = 'quick',
		ondepth
	}: {
		sourceCount: number;
		busy?: boolean;
		/** Current reasoning level; shown as a menu when `onthinking` is set. */
		thinking?: Thinking;
		onthinking?: (level: Thinking) => void;
		/** Called with (question, scope, depth) when the user submits. */
		onask: (question: string, scope: SearchScope, depth: ResearchDepth) => void;
		onstop: () => void;
		/** Opens the source dialog; left out where the page offers no sources. */
		onsource?: () => void;
		/** Current search scope. */
		scope?: SearchScope;
		/** Called when scope changes. */
		onscope?: (scope: SearchScope) => void;
		/** Current research depth. */
		depth?: ResearchDepth;
		/** Called when depth changes. */
		ondepth?: (depth: ResearchDepth) => void;
	} = $props();

	let question = $state('');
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
		queueMicrotask(() => onask(q, scope, depth));
		question = '';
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
	<label class="visually-hidden" for="question">{t('composer.question')}</label>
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
		<!-- Scope selector: Web / Notebook / Hybrid -->
		<div class="scope-selector" role="group" aria-label={t('composer.scope_label')}>
			<button
				type="button"
				class="scope-btn" class:active={scope === 'web'}
				onclick={() => onscope?.('web')}
				aria-pressed={scope === 'web'}
				title={t('composer.scope_web_hint')}
			>
				<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" width="16" height="16" aria-hidden="true"><circle cx="12" cy="12" r="10"/><path d="M2 12h20"/><path d="M12 2a15.3 15.3 0 0 1 4 10 15.3 15.3 0 0 1-4 10 15.3 15.3 0 0 1-4-10 15.3 15.3 0 0 1 4-10z"/></svg>
				<span class="scope-label">{t('composer.scope_web')}</span>
			</button>
			<button
				type="button"
				class="scope-btn" class:active={scope === 'notebook'}
				onclick={() => onscope?.('notebook')}
				aria-pressed={scope === 'notebook'}
				title={t('composer.scope_notebook_hint')}
			>
				<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" width="16" height="16" aria-hidden="true"><path d="M4 19.5A2.5 2.5 0 0 1 6.5 17H20"/><path d="M6.5 2H20v20H6.5A2.5 2.5 0 0 1 4 19.5v-15A2.5 2.5 0 0 1 6.5 2z"/></svg>
				<span class="scope-label">{t('composer.scope_notebook')}</span>
			</button>
			<button
				type="button"
				class="scope-btn" class:active={scope === 'hybrid'}
				onclick={() => onscope?.('hybrid')}
				aria-pressed={scope === 'hybrid'}
				title={t('composer.scope_hybrid_hint')}
			>
				<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" width="16" height="16" aria-hidden="true"><circle cx="12" cy="12" r="10"/><path d="M2 12h20"/><path d="M12 2a15.3 15.3 0 0 1 4 10 15.3 15.3 0 0 1-4 10 15.3 15.3 0 0 1-4-10 15.3 15.3 0 0 1 4-10z"/><path d="M4 19.5A2.5 2.5 0 0 1 6.5 17H20"/><path d="M6.5 2H20v20H6.5A2.5 2.5 0 0 1 4 19.5v-15A2.5 2.5 0 0 1 6.5 2z"/></svg>
				<span class="scope-label">{t('composer.scope_hybrid')}</span>
			</button>
		</div>

		<!-- Research depth: Quick / Deep / Comprehensive -->
		<div class="depth-selector" role="group" aria-label={t('composer.depth_label')}>
			<button
				type="button"
				class="depth-btn" class:active={depth === 'quick'}
				onclick={() => ondepth?.('quick')}
				aria-pressed={depth === 'quick'}
				title={t('composer.depth_quick_hint')}
			>
				<span>{t('composer.depth_quick')}</span>
			</button>
			<button
				type="button"
				class="depth-btn" class:active={depth === 'deep'}
				onclick={() => ondepth?.('deep')}
				aria-pressed={depth === 'deep'}
				title={t('composer.depth_deep_hint')}
			>
				<span>{t('composer.depth_deep')}</span>
			</button>
			<button
				type="button"
				class="depth-btn" class:active={depth === 'comprehensive'}
				onclick={() => ondepth?.('comprehensive')}
				aria-pressed={depth === 'comprehensive'}
				title={t('composer.depth_comprehensive_hint')}
			>
				<span>{t('composer.depth_comprehensive')}</span>
			</button>
		</div>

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
				{sourceCount === 0
					? t('add_sources')
					: sourceCount === 1
						? t('sources_one', { count: sourceCount })
						: t('sources_count', { count: sourceCount })}
			</button>
		{/if}
		<button type="submit" disabled={!question.trim()}>{t('send')}</button>
		{#if busy}
			<button type="button" class="stop" onclick={onstop}>{t('stop')}</button>
		{/if}
	</div>
</form>

<style>
	.composer {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		gap: 0.55rem;
		padding: 0.55rem 0.75rem;
		border-radius: 6px;
		background: var(--raised);
		box-shadow: inset 0 0 0 1px var(--edge);
	}
	.composer:focus-within {
		box-shadow: inset 0 0 0 1px var(--ink);
	}
	textarea {
		box-sizing: border-box;
		width: 100%;
		min-width: 0;
		min-height: 2.25rem;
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
		gap: 0.5rem;
		align-items: center;
		flex-wrap: wrap;
	}

	/* Scope selector */
	.scope-selector {
		display: inline-flex;
		gap: 0.25rem;
		padding: 0.15rem;
		background: var(--sunken);
		border-radius: 6px;
	}
	.scope-btn {
		display: inline-flex;
		align-items: center;
		gap: 0.35rem;
		padding: 0.35rem 0.6rem;
		border: none;
		background: transparent;
		color: var(--ink-2);
		font-size: var(--t-xs);
		font-weight: 500;
		border-radius: 4px;
		cursor: pointer;
		transition: all 0.15s;
		white-space: nowrap;
	}
	.scope-btn:hover {
		color: var(--ink);
		background: var(--page);
	}
	.scope-btn.active {
		background: var(--rubric);
		color: var(--on-accent);
	}
	.scope-btn:focus-visible {
		outline: 2px solid var(--rubric);
		outline-offset: 2px;
	}
	.scope-label {
		display: none;
	}
	@media (min-width: 600px) {
		.scope-label {
			display: inline;
		}
	}

	/* Depth selector */
	.depth-selector {
		display: inline-flex;
		gap: 0.25rem;
		padding: 0.15rem;
		background: var(--sunken);
		border-radius: 6px;
	}
	.depth-btn {
		display: inline-flex;
		align-items: center;
		gap: 0.35rem;
		padding: 0.35rem 0.6rem;
		border: none;
		background: transparent;
		color: var(--ink-2);
		font-size: var(--t-xs);
		font-weight: 500;
		border-radius: 4px;
		cursor: pointer;
		transition: all 0.15s;
		white-space: nowrap;
	}
	.depth-btn:hover {
		color: var(--ink);
		background: var(--page);
	}
	.depth-btn.active {
		background: var(--rubric);
		color: var(--on-accent);
	}
	.depth-btn:focus-visible {
		outline: 2px solid var(--rubric);
		outline-offset: 2px;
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

	/* Fingers need full-size targets for the options and the send button. */
	@media (pointer: coarse) {
		button,
		.reason select {
			min-height: 2.75rem;
		}
	}

	/* Phones: the question gets the full width; options and the button go below. */
	@media (max-width: 719px) {
		.composer {
			padding: 0.5rem 0.75rem;
		}
		.controls {
			flex: 1;
			justify-content: space-between;
			width: 100%;
		}
		.controls::before {
			content: '';
			flex: 1;
		}
		button.source {
			order: -1;
		}
		.scope-selector,
		.depth-selector {
			flex: 1;
			justify-content: center;
		}
		.scope-btn,
		.depth-btn {
			padding: 0.35rem 0.5rem;
			font-size: var(--t-xs);
		}
	}
</style>