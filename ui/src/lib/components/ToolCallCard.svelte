<script lang="ts">
	import { api, describe } from '#lib/api.ts';
	import type { ToolResult } from '#lib/api.ts';
	import { t } from '#lib/i18n.svelte.ts';

	let {
		slug,
		name,
		args,
		initial,
		onresult
	}: {
		slug: string;
		name: string;
		args: unknown;
		/** Result already known from the chat stream, if any. */
		initial?: ToolResult;
		onresult?: (result: ToolResult) => void;
	} = $props();

	let running = $state(false);
	let result = $state<ToolResult | null>(initial ?? null);
	let error = $state<string | null>(null);

	async function confirm() {
		running = true;
		error = null;
		try {
			result = await api.runTool(slug, name, args, true);
			onresult?.(result);
		} catch (e) {
			error = describe(e);
		} finally {
			running = false;
		}
	}
</script>

<div class="tool-card">
	<p class="title">{name}</p>
	<pre class="args">{JSON.stringify(args, null, 2)}</pre>
	{#if result && !result.needs_confirmation}
		<p class="result" aria-live="polite" class:ok={result.ok} class:bad={!result.ok}>
			{result.ok ? result.summary : (result.error ?? t('tool.failed'))}
		</p>
	{:else}
		{#if result?.needs_confirmation}
			<p class="result">{result.summary}</p>
		{/if}
		<button type="button" class="confirm" disabled={running} onclick={confirm}>
			{running ? t('tool.running') : t('tool.confirm')}
		</button>
	{/if}
	{#if error}<p class="error">{error}</p>{/if}
</div>

<style>
	.tool-card {
		margin: 0.75rem 0;
		padding: 0.75rem 1rem;
		border: 1px solid var(--line);
		border-radius: 0.5rem;
		background: var(--raised);
	}
	.title {
		margin: 0 0 0.4rem;
		font-weight: 600;
		font-size: var(--t-xs);
		color: var(--rubric);
	}
	.args {
		margin: 0 0 0.6rem;
		font-size: var(--t-xs);
		white-space: pre-wrap;
		word-break: break-word;
	}
	.result {
		margin: 0;
		font-size: var(--t-xs);
	}
	.result.ok {
		color: var(--ink);
	}
	.result.bad {
		color: var(--danger);
	}
	.error {
		margin: 0.4rem 0 0;
		color: var(--danger);
		font-size: var(--t-xs);
	}
	.confirm {
		padding: 0.35rem 0.75rem;
		border: 1px solid var(--rubric);
		border-radius: 999px;
		background: var(--rubric);
		color: var(--on-accent);
		font-size: var(--t-xs);
		font-weight: 600;
		cursor: pointer;
	}
	@media (pointer: coarse) {
		.confirm {
			min-height: 2.75rem;
		}
	}
	.confirm:disabled {
		opacity: 0.6;
		cursor: default;
	}
</style>
