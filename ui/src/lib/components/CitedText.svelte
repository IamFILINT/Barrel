<script lang="ts">
	import type { Citation, Piece, Source } from '#lib/api.ts';
	import { citeRuns, joinPieces, parse } from '#lib/markdown.ts';
	import { domain, siteName, webRefs } from '#lib/webref.ts';
	import { t } from '#lib/i18n.svelte.ts';
	import Mark, { clip } from './Mark.svelte';
	import Rich from './Rich.svelte';

	let {
		pieces,
		citations,
		sources,
		active,
		apparatus = true,
		onopen
	}: {
		pieces: Piece[];
		citations: Citation[];
		sources: Map<string, Source>;
		active: Citation[] | null;
		/** List the quotes after the text on screens without a margin. */
		apparatus?: boolean;
		onopen: (citations: Citation[], el: HTMLElement) => void;
	} = $props();

	const joined = $derived(joinPieces(pieces, citations));
	const blocks = $derived(parse(joined.text));
	// The margin holds at most two quotes per paragraph or list item, so dense
	// answers don't stack notes far below the lines that cite them.
	const noted = $derived(new Set(citeRuns(blocks).flatMap((run) => run.slice(0, 2))));
	const groupCitations = (group: number) => joined.groups[group].map((i) => citations[i]);
	const groupPage = (group: Citation[]) => group.find((c) => c.page !== null)?.page;
	// Web pages are numbered in citation order, the same numbers the source
	// strip under the answer shows.
	const webNumbers = $derived(new Map(webRefs(citations, sources).map((ref) => [ref.source.id, ref.number])));
	const webRef = (source: Source | undefined) => {
		if (!source?.url) return null;
		const number = webNumbers.get(source.id);
		return number ? { number, site: siteName(source.url), host: domain(source.url) } : null;
	};
</script>

<div class="answer">
	<Rich {blocks}>
		{#snippet cite(group: number)}
			{@const cited = groupCitations(group)}
			{@const source = cited[0].source_id ? sources.get(cited[0].source_id) : undefined}
			{@const webs = [
				...new Map(
					cited
						.map((c) => webRef(c.source_id ? sources.get(c.source_id) : undefined))
						.filter((r) => r !== null)
						.map((r) => [r.number, r])
				).values()
			]}
			{@const web = webs[0] ?? null}
			<Mark
				citations={cited}
				title={source?.title ?? 'a removed source'}
				web={web !== null}
				site={web?.site ?? ''}
				domain={web?.host ?? ''}
				number={web?.number ?? 0}
				count={webs.length}
				active={active !== null && active[0] === cited[0]}
				note={noted.has(group)}
				onopen={(el) => onopen(cited, el)}
			/>
		{/snippet}
	</Rich>
</div>
{#if apparatus && joined.groups.length}
	<!-- On narrow screens there is no margin; the quotes follow the text,
	     as the apparatus does under the text of a printed edition. -->
	<ol class="apparatus" aria-label={t('cited.quotes_label')}>
		{#each joined.groups as _, group (group)}
			{@const cited = groupCitations(group)}
			{@const page = groupPage(cited)}
			{@const source = cited[0].source_id ? sources.get(cited[0].source_id) : undefined}
			{@const web = webRef(source)}
			<li>
				<button class="entry" onclick={(e) => onopen(cited, e.currentTarget)}>
					<span class="siglum">{web ? web.site : cited[0].letter}{#if !cited.every((c) => c.verified)}†{/if}</span>
					{#if page}<span class="loc">p. {page}</span>{/if}
					“{clip(cited[0].quote, 120)}”
				</button>
			</li>
		{/each}
	</ol>
{/if}

<style>
	.answer {
		padding: 1rem 1.15rem 1.15rem;
		border: 1px solid var(--line);
		border-radius: 10px;
		background: var(--raised);
		font-size: var(--t-m);
		line-height: 1.6;
	}
	.answer:empty {
		display: none;
	}
	.apparatus {
		display: none;
		margin: 1.25rem 0 0;
		padding: 0.75rem 0 0;
		border-top: 1px solid var(--line);
		list-style: none;
	}
	.entry {
		display: block;
		width: 100%;
		padding: 0.3rem 0;
		border: 0;
		background: none;
		color: var(--ink);
		font-size: var(--t-s);
		line-height: 1.45;
		text-align: start;
		cursor: pointer;
	}
	.siglum {
		margin-inline-end: 0.3em;
		color: var(--rubric);
		font-style: italic;
		font-weight: 600;
	}
	.loc {
		margin-inline-end: 0.3em;
		font-style: italic;
	}
	@media (max-width: 959px) {
		.apparatus {
			display: block;
		}
	}
</style>
