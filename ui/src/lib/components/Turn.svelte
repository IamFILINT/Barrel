<script lang="ts">
	import type { Citation, Reading, Source, Turn, WebSource, WebWarning } from '#lib/api.ts';
	import { seconds } from '#lib/format.ts';
	import { t } from '#lib/i18n.svelte.ts';
	import { siteName } from '#lib/webref.ts';
	import CitedText from './CitedText.svelte';
	import FigureImage from './FigureImage.svelte';
	import WebSources from './WebSources.svelte';

	let {
		slug,
		turn,
		number,
		sources,
		active,
		live = false,
		fill = false,
		error = null,
		stopped = false,
		reading = null,
		thinking = '',
		queries = [],
		sites = [],
		webSources = [],
		context = [],
		warnings = [],
		since = 0,
		onopen,
		onretry,
		onstop,
		onsave,
		onopennote,
		onsuggest,
		onsaveweb
	}: {
		slug: string;
		turn: Turn;
		/** Position in the conversation, shown as its section number. */
		number: number;
		sources: Map<string, Source>;
		active: Citation[] | null;
		/** The answer is still streaming in. */
		live?: boolean;
		/** Asked just now: take a screen's height, so the question can sit at
		 * the top while its answer arrives below it. */
		fill?: boolean;
		error?: string | null;
		/** The reader stopped the answer. */
		stopped?: boolean;
		/** Passages the live answer is written from, once the server says. */
		reading?: Reading | null;
		/** Reasoning the live answer's model has written so far. */
		thinking?: string;
		/** Web-search queries the model wrote, once it searched. */
		queries?: string[];
		/** Pages the web search read. */
		sites?: string[];
		/** The pages read, with titles and letters, while the answer streams. */
		webSources?: WebSource[];
		/** Notes, past conversations, and study sets the notebook added as context. */
		context?: string[];
		/** What the web search couldn't get, so the answer says what it
		 * carries on without rather than looking web-grounded. */
		warnings?: WebWarning[];
		/** When the live question was sent, in milliseconds since the epoch. */
		since?: number;
		onopen: (citations: Citation[], el: HTMLElement) => void;
		onretry?: () => void;
		/** Stops this live answer without touching any other. */
		onstop?: () => void;
		/** Saves the answer as a note. Resolves to an error message, or null when it worked. */
		onsave?: () => Promise<string | null>;
		/** Opens the note this answer was saved to. */
		onopennote?: () => void;
		/** Fill composer with a follow-up prompt. */
		onsuggest?: (text: string) => void;
		/** Saves a web page this answer cited. Resolves to an error message, or null. */
		onsaveweb?: (url: string) => Promise<string | null>;
	} = $props();

	/** A short label for a page's host, so a source list stays readable. */
	const host = siteName;

	let saved = $state(false);
	let saveError = $state<string | null>(null);
	async function save() {
		if (!onsave) return;
		saveError = await onsave();
		saved = saveError === null;
	}

	/** Pages this answer cited from a web search, saved or not: the saved
	 * turn carries them, a streaming one is told as they arrive. */
	const webPages = $derived<WebSource[]>(live ? webSources : (turn.web ?? []));
	/** Notebook sources plus those pages, so citations to a page not yet
	 * saved resolve to a card with its title and address. */
	const allSources = $derived.by(() => {
		if (!webPages.length) return sources;
		const merged = new Map(sources);
		for (const page of webPages) {
			if (!merged.has(page.id)) {
				merged.set(page.id, {
					id: page.id,
					title: page.title,
					kind: 'web',
					letter: page.letter,
					color: 0,
					url: page.url,
					pages: null,
					chunks: 0,
					error: null,
					excluded: false
				});
			}
		}
		return merged;
	});

	const missing = $derived(turn.citations.filter((c) => !c.verified).length);
	const total = $derived(turn.citations.length);
	const writing = $derived(live && !error && !stopped);

	let now = $state(Date.now());
	$effect(() => {
		if (!writing) return;
		now = Date.now();
		const timer = setInterval(() => (now = Date.now()), 1000);
		return () => clearInterval(timer);
	});
	const elapsed = $derived(Math.max(0, Math.round((now - since) / 1000)));

	let showThinking = $state(false);
	let thinkingBox = $state<HTMLElement>();
	let followThinking = true;
	const hasThinkingText = $derived(thinking.trim().length > 0 || (turn.thinking?.trim().length ?? 0) > 0);
	// The newest reasoning stays in view unless the reader scrolled up to read.
	$effect(() => {
		if (!thinking) {
			followThinking = true;
			return;
		}
		if (thinkingBox && followThinking) thinkingBox.scrollTop = thinkingBox.scrollHeight;
	});
	function scrolledThinking() {
		if (!thinkingBox) return;
		followThinking = thinkingBox.scrollHeight - thinkingBox.scrollTop - thinkingBox.clientHeight < 24;
	}

	const list = (letters: string[]) =>
		letters.length < 3 ? letters.join(' and ') : `${letters.slice(0, -1).join(', ')} and ${letters.at(-1)}`;

	let article: HTMLElement;
	let plates = $state<HTMLElement>();
	let tail = $state<HTMLElement>();
	let showFull = $state(false);
	const LONG = 320;
	const longEnough = $derived(turn.question.length > LONG && !showFull);
	// Pictures arrive with the finished answer and can land under the composer,
	// below text the reader followed to its end. Bring the end up then; a reader
	// who scrolled back up stays where they are.
	$effect(() => {
		if (fill && plates && tail && plates.getBoundingClientRect().top < innerHeight) {
			tail.scrollIntoView({ block: 'nearest' });
		}
	});

	let nextUnverified = 0;
	function showUnverified() {
		const marks = article.querySelectorAll<HTMLElement>('.mark.unverified');
		if (!marks.length) return;
		const mark = marks[nextUnverified++ % marks.length];
		mark.scrollIntoView({ block: 'center' });
		mark.focus();
	}
</script>

<article class="turn" class:fill aria-busy={writing} bind:this={article}>
	<div class="question">
		<span class="number">§ {number}</span>
		<div class="bubble" style:white-space="pre-wrap">
			{#if longEnough}
				{turn.question.slice(0, LONG)}…
				<button class="more" onclick={() => (showFull = true)}>Show more</button>
			{:else if showFull}
				{turn.question}
				<button class="more" onclick={() => (showFull = false)}>Show less</button>
			{:else}
				{turn.question}
			{/if}
		</div>
	</div>
	<CitedText pieces={turn.pieces} citations={turn.citations} {sources} {active} {onopen} />
	<WebSources citations={turn.citations} sources={allSources} ephemeral={webPages} {onsaveweb} />
	{#if turn.figures?.length}
		<div class="plates" bind:this={plates}>
			{#each turn.figures as figure (figure.file)}
				{@const citation = turn.citations[figure.citation ?? 0]}
				{#if citation?.source_id}
					<button
						class="plate"
						aria-label="{figure.caption || 'Picture'}, from source {citation.letter}"
						onclick={(e) => onopen([citation], e.currentTarget)}
					>
						<FigureImage {slug} sourceId={citation.source_id} {figure} />
						<span class="caption"><span class="siglum">{citation.letter}</span> {figure.caption}</span>
					</button>
				{/if}
			{/each}
		</div>
	{/if}
	{#if error}
		<p class="meta problem" role="alert">
			{error}
			{#if error.includes('Settings')}<a class="action" href="/settings">Open Settings</a>{/if}
			{#if onretry}<button class="action" onclick={onretry}>Try again</button>{/if}
		</p>
	{:else if stopped}
		<p class="meta">
			Stopped.
			{#if onretry}<button class="action" onclick={onretry}>Try again</button>{/if}
		</p>
	{:else if live}
		<p class="meta live">
			<span class="dot" aria-hidden="true"></span>
			{#if turn.pieces.length}
				Writing, {elapsed} s
			{:else if thinking}
				Thinking, {elapsed} s
			{:else if reading}
				Reading {reading.count === 1 ? '1 passage' : `${reading.count} passages`} from {list(reading.sources)}, {elapsed} s
			{:else if queries.length}
				Searching the web ({queries.length}), {elapsed} s
			{:else if sites.length}
				Reading {sites.length === 1 ? '1 site' : `${sites.length} sites`}, {elapsed} s
			{:else}
				Finding passages, {elapsed} s
			{/if}
			{#if hasThinkingText}
				<button
					class="action"
					aria-expanded={showThinking}
					aria-controls="thinking-{number}"
					onclick={() => (showThinking = !showThinking)}
				>
					{showThinking ? 'Hide thinking' : 'Show thinking'}
				</button>
			{/if}
			{#if onstop}<button class="action" onclick={onstop}>Stop</button>{/if}
		</p>
		{#if queries.length || sites.length || context.length}
			<div class="steps" aria-label={t('web.searching')}>
				{#if context.length}
					<p class="step">
						<span class="step-label">Notebook context</span>
						{#each context as item, k (k)}<span class="q">{item}</span>{/each}
					</p>
				{/if}
				{#if queries.length}
					<p class="step">
						<span class="step-label">{t('web.searching')}</span>
						{#each queries as query, k (k)}<span class="q">{query}</span>{/each}
					</p>
				{/if}
				{#if sites.length}
					<p class="step">
						<span class="step-label">{sites.length === 1 ? t('web.site') : t('web.sites', { count: sites.length })}</span>
						{#each sites as site, k (k)}
							<a class="site" href={site} target="_blank" rel="noopener noreferrer">{host(site)}</a>
						{/each}
					</p>
				{/if}
			</div>
		{/if}
		{#each warnings as warning (warning.stage + warning.status + warning.message)}
			<p class="meta problem" role="status">{warning.message}</p>
		{/each}
		{#if hasThinkingText && showThinking}
			<!-- Scrolls, so it takes keyboard focus; no live region, since it changes with every word. -->
			<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
			<div
				class="thinking"
				id="thinking-{number}"
				tabindex="0"
				role="region"
				aria-label="The model's thinking"
				bind:this={thinkingBox}
				onscroll={scrolledThinking}
			>
				{thinking}
			</div>
		{/if}
	{:else}
		{#if hasThinkingText}
			<button
				class="action"
				aria-expanded={showThinking}
				aria-controls="thinking-{number}"
				onclick={() => (showThinking = !showThinking)}
			>
				{showThinking ? 'Hide thinking' : 'Show thinking'}
			</button>
		{/if}
		<p class="meta tail" bind:this={tail}>
			{turn.model}{#if turn.deep}, Deep search{/if}, {seconds(turn.timings.total_ms)} s.
			{#if total === 0}
				No citations.
			{:else if missing === 0}
				{total === 1 ? 'Its quote was' : `All ${total} quotes were`} found in the sources.
			{:else}
				<button class="action problem" onclick={showUnverified}>
					{missing} of {total} quotes weren't found in the sources.
				</button>
			{/if}
			{#if onsave && saved && onopennote}
				<button class="action" onclick={onopennote}>Saved; open the note</button>
			{:else if onsave}
				<button class="action" onclick={save}>Save to note</button>
			{/if}
		</p>
		{#if saveError}<p class="meta problem" role="alert">{saveError}</p>{/if}
		{#each warnings as warning (warning.stage + warning.status + warning.message)}
			<p class="meta problem" role="status">{warning.message}</p>
		{/each}
		{#if hasThinkingText && showThinking}
			<div class="thinking" id="thinking-{number}" role="region" aria-label="The model's thinking">
				{turn.thinking?.trim() ? turn.thinking : thinking}
			</div>
		{/if}
{#if onsuggest}
			<nav class="followups" aria-label={t('chat.follow_up')}>
				<span class="ask">{t('chat.follow_up')}</span>
				{#if turn.follow_ups?.length}
					{#each turn.follow_ups as next (next)}
						<button class="chip" onclick={() => onsuggest(next)}>{next}</button>
					{/each}
				{:else}
					<button class="chip" onclick={() => onsuggest(t('chat.follow_up.simpler_q', { question: turn.question }))}>
						{t('chat.follow_up.simpler')}
					</button>
					<button class="chip" onclick={() => onsuggest(t('chat.follow_up.deeper_q', { question: turn.question }))}>
						{t('chat.follow_up.deeper')}
					</button>
					<button class="chip" onclick={() => onsuggest(t('chat.follow_up.key_q', { question: turn.question }))}>
						{t('chat.follow_up.key')}
					</button>
				{/if}
			</nav>
		{/if}
	{/if}
</article>

<style>
	.turn {
		position: relative;
	}
	/* Pictures from the cited passages, all one height and never cropped. */
	.plates {
		display: flex;
		flex-wrap: wrap;
		gap: 1rem 1.25rem;
		margin: 1.25rem 0 0;
	}
	.plate {
		display: flex;
		flex-direction: column;
		gap: 0.4rem;
		width: min-content;
		padding: 0;
		border: 0;
		background: none;
		color: inherit;
		text-align: start;
		cursor: pointer;
	}
	.plate :global(img) {
		height: 8rem;
		width: auto;
		max-width: none;
	}
	.caption {
		display: -webkit-box;
		overflow: hidden;
		-webkit-box-orient: vertical;
		-webkit-line-clamp: 2;
		line-clamp: 2;
		color: var(--ink-2);
		font-size: var(--t-xs);
		font-style: italic;
		line-height: 1.35;
	}
	.plate:hover .caption {
		color: var(--ink);
	}
	.caption .siglum {
		margin-inline-end: 0.15em;
		color: var(--rubric);
		font-weight: 600;
	}
	/* Phones: one row to swipe through. */
	@media (max-width: 719px) {
		.plates {
			flex-wrap: nowrap;
			overflow-x: auto;
			padding-bottom: 0.25rem;
		}
		.plate :global(img) {
			height: 6.5rem;
		}
	}
	.turn.fill {
		min-height: calc(100dvh - var(--reserved, 11rem));
	}
	.turn + :global(.turn) {
		margin-top: 3rem;
		padding-top: 2.5rem;
		border-top: 1px solid var(--line);
	}
	.question {
		position: relative;
		margin: 0 0 0.5rem;
		font-size: var(--t-m);
		font-style: normal;
		font-weight: 500;
		line-height: 1.5;
		display: flex;
		align-items: baseline;
		gap: 0.5rem;
		scroll-margin-top: 4.5rem;
	}
	/* Section number as a small marginal label. */
	.number {
		display: inline-block;
		min-width: 3.2rem;
		color: var(--rubric);
		font-size: var(--t-xs);
		font-style: normal;
		font-weight: 600;
		white-space: nowrap;
		text-align: end;
	}
	.bubble {
		display: inline;
	}
	.more {
		margin-inline-start: 0.4rem;
		padding: 0;
		border: 0;
		background: none;
		color: var(--rubric);
		font-size: var(--t-xs);
		font-weight: 600;
		cursor: pointer;
		text-decoration: underline;
		text-underline-offset: 0.2em;
	}
	.more:hover {
		color: var(--ink);
	}
	.meta {
		margin: 0.75rem 0 0;
		font-size: var(--t-xs);
		color: var(--ink-2);
	}
	.problem {
		color: var(--danger);
	}
	.action {
		margin-inline-start: 0.6rem;
		padding: 0;
		border: 0;
		background: none;
		color: var(--rubric);
		font-size: inherit;
		font-style: normal;
		font-weight: 600;
		text-decoration: none;
		cursor: pointer;
	}
	.action:disabled {
		color: var(--ink-2);
		font-weight: 400;
		cursor: default;
	}
	@media (pointer: coarse) {
		.action {
			padding: 0.55rem 0;
		}
	}
	/* Clears the composer docked at the bottom of the screen. */
	.tail {
		scroll-margin-bottom: 7.5rem;
	}
	.action.problem {
		margin-inline-start: 0;
		font-style: italic;
		font-weight: inherit;
		text-decoration: underline;
		text-underline-offset: 0.2em;
	}
	.live {
		display: flex;
		gap: 0.5rem;
		align-items: center;
	}
	/* Tool calls: what the model searched and the pages it read, kept small
	   and above the answer, like the steps row in other chat tools. */
	.steps {
		margin: 0.35rem 0 0;
		font-size: var(--t-xs);
		color: var(--ink-2);
	}
	.step {
		display: flex;
		flex-wrap: wrap;
		gap: 0.35rem;
		align-items: baseline;
		margin: 0.2rem 0 0;
	}
	.step-label {
		font-style: italic;
	}
	.q {
		padding: 0.05rem 0.45rem;
		border-radius: 999px;
		background: var(--sunken);
		color: var(--ink-2);
		white-space: normal;
	}
	.site {
		color: var(--rubric);
	}
	.thinking {
		max-height: 12rem;
		margin: 0.5rem 0 0;
		padding: 0.1rem 0 0.1rem 0.85rem;
		overflow-y: auto;
		border-inline-start: 2px solid var(--line);
		color: var(--ink-2);
		font-size: var(--t-xs);
		font-style: italic;
		line-height: 1.55;
		white-space: pre-wrap;
		overflow-wrap: anywhere;
	}
	.dot {
		width: 5px;
		height: 5px;
		border-radius: 50%;
		background: var(--rubric);
		animation: pulse 1.2s ease-in-out infinite;
	}
	@keyframes pulse {
		50% {
			opacity: 0.25;
		}
	}

	@media (max-width: 719px) {
		.number {
			margin-inline-end: 0.35em;
		}
		.tail {
			scroll-margin-bottom: calc(7rem + var(--strip, 0px));
		}
	}
	.followups {
		display: flex;
		flex-wrap: wrap;
		gap: 0.35rem;
		align-items: center;
		margin: 0.85rem 0 0;
		font-size: var(--t-xs);
	}
	.ask {
		color: var(--ink-2);
		font-style: italic;
	}
	.chip {
		max-width: 100%;
		padding: 0.3rem 0.6rem;
		border: 1px solid var(--line);
		border-radius: 999px;
		background: var(--raised);
		color: var(--ink-2);
		font-size: var(--t-xs);
		cursor: pointer;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}
	.chip:hover {
		border-color: var(--rubric);
		color: var(--rubric);
	}
	@media (pointer: coarse) {
		.chip {
			padding: 0.5rem 0.7rem;
		}
	}
</style>
