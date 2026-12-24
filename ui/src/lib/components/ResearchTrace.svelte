<script lang="ts">
	import { t } from '#lib/i18n.svelte.ts';
	import { siteName } from '#lib/webref.ts';
	import { summarizeTrace, type AnswerOutcome, type ResearchEvidence } from '#lib/research-trace.ts';

	let { evidence, outcome, writing, total, unverified }: {
		evidence: ResearchEvidence; outcome: AnswerOutcome; writing: boolean; total: number; unverified: number;
	} = $props();
	const steps = $derived(summarizeTrace(evidence, outcome, writing, { total, unverified }));
	const status = $derived(outcome === 'completed' && (evidence.warnings.length || unverified) ? 'partial' : outcome);
</script>

<details class="trace">
	<summary>
		<span>{t('trace.title')}</span>
		<span class="status" data-status={status}>{t('trace.status.' + status)}</span>
	</summary>
	<ol>
		{#each steps as step (step.id)}
			<li data-phase={step.id}>
				<div class="line">
					<strong>{t('trace.step.' + step.id, { count: step.count ?? 0 })}</strong>
					<span class="status" data-status={step.status}>{t('trace.status.' + step.status)}</span>
				</div>
				{#if step.id === 'request'}
					<p class="detail">{t('composer.scope_' + evidence.scope)} · {t('composer.depth_' + evidence.depth)}</p>
				{/if}
				{#if step.unverified}
					<p class="detail">{t('trace.unverified', { count: step.unverified })}</p>
				{/if}
				{#if step.items?.length}
					<ul>
						{#each step.items as item (item)}
							<li dir="auto">{step.id === 'fetch' ? siteName(item) : item}</li>
						{/each}
					</ul>
				{/if}
			</li>
		{/each}
	</ol>
</details>

<style>
	.trace { margin-block: 0.6rem; padding: 0.65rem 0.85rem; border: 1px solid var(--line); border-radius: 0.65rem; background: var(--raised); font-size: var(--t-s); }
	summary { cursor: pointer; color: var(--ink); }
	summary .status { margin-inline-start: 0.5rem; }
	ol { margin: 0.6rem 0 0; padding-inline-start: 1.15rem; }
	ol > li { padding-block: 0.45rem; border-block-start: 1px solid var(--line); }
	.line { display:flex; flex-wrap:wrap; align-items:baseline; gap:0.35rem 0.65rem; justify-content:space-between; }
	.status { color:var(--ink-2); font-size:var(--t-xs); }
	.status[data-status="failed"], .status[data-status="partial"] { color:var(--danger); }
	.detail, ul { margin-block:0.2rem 0; color:var(--ink-2); overflow-wrap:anywhere; }
	ul { padding-inline-start:1.05rem; }
</style>
