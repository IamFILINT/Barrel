<script lang="ts">
	import type { Citation, Source } from '#lib/api.ts';
	import { webRefs, type WebRef } from '#lib/webref.ts';

	let {
		citations,
		sources
	}: {
		citations: Citation[];
		sources: Map<string, Source>;
	} = $props();

	const refs = $derived(webRefs(citations, sources));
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

{#if refs.length}
	<nav class="web-sources" aria-label="Web sources">
		<div class="wide">
			<p class="heading">
				{@render stack()}
				<span class="count">{refs.length === 1 ? '1 source' : `${refs.length} sources`}</span>
			</p>
			{@render cards(refs)}
		</div>
		<details class="narrow">
			<summary>
				{@render stack()}
				<span class="count">Sources ({refs.length})</span>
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
