<script lang="ts">
	import type { Citation, Source, WebSource } from '#lib/api.ts';
	import { t } from '#lib/i18n.svelte.ts';
	import { webRefs, type WebRef } from '#lib/webref.ts';

	let {
		citations,
		sources,
		ephemeral = [],
		onsaveweb
	}: {
		citations: Citation[];
		sources: Map<string, Source>;
		/** Pages a search cited that aren't notebook sources yet. */
		ephemeral?: WebSource[];
		/** Saves one such page into the notebook. Resolves to an error, or null. */
		onsaveweb?: (url: string) => Promise<string | null>;
	} = $props();

	const refs = $derived(webRefs(citations, sources));

	/** Pages saved from this card row, and the one currently saving, by address. */
	let savedUrls = $state<Record<string, boolean>>({});
	let savingUrl = $state<string | null>(null);
	let saveError = $state<string | null>(null);

	const isEphemeral = (ref: WebRef) => ephemeral.some((page) => page.id === ref.source.id);
	/** Saved here, or already among the notebook's sources under its own letter. */
	const isSaved = (ref: WebRef) =>
		savedUrls[ref.href] === true ||
		[...sources.values()].some((source) => source.url === ref.href && !isEphemeral({ ...ref, source }));

	async function savePage(ref: WebRef) {
		if (!onsaveweb || savingUrl) return;
		savingUrl = ref.href;
		saveError = null;
		const error = await onsaveweb(ref.href);
		savingUrl = null;
		if (error) saveError = error;
		else savedUrls = { ...savedUrls, [ref.href]: true };
	}
</script>

{#snippet cards(list: WebRef[])}
	<ol class="list">
		{#each list as ref (ref.source.id)}
			<li>
				<a
					class="card"
					href={ref.href}
					target="_blank"
					rel="noopener noreferrer"
					title="{ref.source.title} — {ref.host}"
				>
					<span class="num">{ref.number}</span>
					<span class="avatar" aria-hidden="true">{ref.site.charAt(0).toUpperCase()}</span>
					<span class="text">
						<span class="title">{ref.source.title}</span>
						<span class="host">{ref.site}</span>
					</span>
					<span class="open" aria-hidden="true">↗</span>
				</a>
				{#if onsaveweb && isEphemeral(ref)}
					{#if isSaved(ref)}
						<button type="button" class="save done" disabled aria-label="{t('web.saved')}: {ref.source.title}">
							{t('web.saved')}
						</button>
					{:else}
						<button
							type="button"
							class="save"
							disabled={savingUrl === ref.href}
							aria-label="{t('web.save')}: {ref.source.title}"
							onclick={() => savePage(ref)}
						>
							{savingUrl === ref.href ? t('web.saving') : t('web.save')}
						</button>
					{/if}
				{/if}
			</li>
		{/each}
	</ol>
{/snippet}

{#snippet stack()}
	<span class="stack" aria-hidden="true">
		{#each refs.slice(0, 4) as ref (ref.source.id)}
			<span class="avatar">{ref.site.charAt(0).toUpperCase()}</span>
		{/each}
		{#if refs.length > 4}<span class="avatar rest">+{refs.length - 4}</span>{/if}
	</span>
{/snippet}

{#if saveError}
	<p class="save-error" role="alert">{saveError}</p>
{/if}

{#if refs.length}
	<nav class="web-sources" aria-label={t('web.sources_label')}>
		<div class="wide">
			<p class="heading">
				{@render stack()}
				<span class="count">
					{refs.length === 1 ? t('web.source_one') : t('sources_count', { count: refs.length })}
				</span>
			</p>
			{@render cards(refs)}
		</div>
		<details class="narrow">
			<summary>
				{@render stack()}
				<span class="count">{t('web.sources_count', { count: refs.length })}</span>
			</summary>
			{@render cards(refs)}
		</details>
	</nav>
{/if}

<style>
	.web-sources {
		margin: 0.75rem 0 0;
	}
	.heading,
	summary {
		display: flex;
		gap: 0.5rem;
		align-items: center;
		margin: 0 0 0.4rem;
		color: var(--ink-2);
		font-size: var(--t-xs);
	}
	.count {
		font-style: italic;
	}
	/* A small stack of site badges, as in a search answer's source row. */
	.stack {
		display: flex;
	}
	.stack .avatar {
		width: 1.25rem;
		height: 1.25rem;
		border: 2px solid var(--page);
		font-size: 0.65rem;
	}
	.stack .avatar + .avatar {
		margin-inline-start: -0.4rem;
	}
	.avatar {
		display: grid;
		flex: none;
		place-items: center;
		width: 1.5rem;
		height: 1.5rem;
		border-radius: 50%;
		background: var(--sunken);
		color: var(--rubric);
		font-family: var(--serif);
		font-size: var(--t-xs);
		font-weight: 700;
		text-transform: uppercase;
	}
	.avatar.rest {
		background: var(--rubric);
		color: var(--on-accent);
	}
	.list {
		display: flex;
		gap: 0.5rem;
		margin: 0;
		padding: 0 0 0.15rem;
		overflow-x: auto;
		list-style: none;
	}
	.card {
		display: flex;
		gap: 0.55rem;
		align-items: center;
		max-width: 19rem;
		padding: 0.45rem 0.6rem;
		border: 1px solid var(--line);
		border-radius: 8px;
		background: var(--raised);
		color: var(--ink);
		text-decoration: none;
	}
	.card:hover {
		border-color: var(--rubric);
	}
	.num {
		flex: none;
		min-width: 1.1rem;
		color: var(--rubric);
		font: italic 600 var(--t-s) / 1 var(--serif);
		text-align: center;
	}
	.text {
		display: flex;
		flex-direction: column;
		min-width: 0;
		line-height: 1.25;
	}
	.title {
		overflow: hidden;
		font-size: var(--t-s);
		text-overflow: ellipsis;
		white-space: nowrap;
	}
	.host {
		overflow: hidden;
		color: var(--ink-2);
		font-size: var(--t-xs);
		text-overflow: ellipsis;
		white-space: nowrap;
	}
	.open {
		flex: none;
		margin-inline-start: 0.15rem;
		color: var(--rubric);
		font-size: var(--t-s);
	}
	.list li {
		display: flex;
		align-items: stretch;
		gap: 0.35rem;
	}
	.save {
		flex: none;
		align-self: center;
		padding: 0.3rem 0.55rem;
		border: 1px solid var(--line);
		border-radius: 999px;
		background: var(--sunken);
		color: var(--ink);
		font-family: inherit;
		font-size: var(--t-xs);
		cursor: pointer;
	}
	.save:hover:not(:disabled) {
		border-color: var(--rubric);
		color: var(--rubric);
	}
	.save.done {
		color: var(--ink-2);
		cursor: default;
	}
	.save-error {
		margin: 0.4rem 0 0;
		color: var(--problem, var(--rubric));
		font-size: var(--t-xs);
	}
	.narrow {
		display: none;
	}
	.narrow summary {
		padding: 0.35rem 0;
		margin: 0;
		font-weight: 600;
		cursor: pointer;
	}
	@media (max-width: 719px) {
		.wide {
			display: none;
		}
		.narrow {
			display: block;
		}
		.card {
			max-width: 16rem;
		}
	}
</style>
