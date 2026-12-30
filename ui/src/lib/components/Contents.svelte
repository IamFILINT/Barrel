<script lang="ts">
	import { MediaQuery } from 'svelte/reactivity';
	import type { ChatSummary, NoteSummary, Progress, Source, StudyKind, StudySummary } from '#lib/api.ts';
	import { embeddingNote, readingNote, sourceMeta, transcribingNote } from '#lib/format.ts';
	import { closeOnBack, popLayer, pushLayer } from '#lib/layers.svelte.ts';
	import { t } from '#lib/i18n.svelte.ts';

	let {
		sources,
		embedding,
		active,
		ready,
		inert = false,
		pending = [],
		fresh = new Set<string>(),
		chats,
		chat,
		notes,
		studies,
		writing = [],
		reports = [],
		open = $bindable(false),
		/** Bumped to bring focus to the sources list when the column is already shown. */
		reveal = 0,
		oncollapse,
		onadd,
		onopen,
		onexclude,
		onchat,
		onnewchat,
		onnote,
		onnewnote,
		onnewreport,
		onstudy,
		onnewstudy
	}: {
		sources: Source[];
		/** Embedding of new passages for search by meaning, while under way. */
		embedding?: Progress;
		/** Id of the source, note, or study set open in the sheet. */
		active: string | null;
		/** The notebook loaded; until then the list stays empty rather than claiming 0 sources. */
		ready: boolean;
		/** A sheet covers the page, so the list can't be used. */
		inert?: boolean;
		/** Names of sources being added right now. */
		pending?: string[];
		/** Sources that just arrived. */
		fresh?: Set<string>;
		chats: ChatSummary[];
		/** The conversation on the page; null for one not started yet. */
		chat: string | null;
		notes: NoteSummary[];
		studies: StudySummary[];
		/** Study sets being written right now, each with how far along it is. */
		writing?: { kind: StudyKind; detail: string }[];
		/** Names of reports being written right now. */
		reports?: string[];
		/** Below the three-column width, the contents open over the page. */
		open?: boolean;
		/** From this width the contents are a column; below it they open over the page. */
		reveal?: number;
		/** Collapses the column on wide screens. */
		oncollapse?: () => void;
		onadd: () => void;
		onopen: (source: Source) => void;
		onexclude: (sources: Source[], excluded: boolean) => void;
		onchat: (id: string) => void;
		onnewchat: () => void;
		onnote: (id: string) => void;
		onnewnote: () => void;
		onnewreport: () => void;
		onstudy: (set: StudySummary) => void;
		onnewstudy: (kind: StudyKind) => void;
	} = $props();

	const off = $derived(sources.filter((s) => s.excluded));
	/** The share of the model download or indexing done, when the total is known. */
	const indexed = $derived(
		(embedding?.stage === 'downloading' || embedding?.stage === 'embedding') && embedding.total
			? embedding.done / embedding.total
			: null
	);
	const wide = new MediaQuery('min-width: 1240px');
	const countQuestions = (n: number) =>
		n === 1 ? t('content.question_one') : t('content.questions', { count: n });
	function studyMeta(s: StudySummary): string {
		switch (s.kind) {
			case 'flashcards':
				return `${s.count === 1 ? t('content.card_one') : t('content.cards', { count: s.count })}${
					s.due ? `, ${t('content.due', { count: s.due })}` : ''
				}`;
			case 'quiz':
				return `${countQuestions(s.count)}${
					s.best !== null ? `, ${t('content.best_score', { best: s.best, total: s.count })}` : ''
				}`;
			case 'table':
				return t('content.table_meta', {
					rows: s.count === 1 ? t('content.row_one') : t('content.rows', { count: s.count })
				});
			case 'slides':
				return s.count === 1 ? t('content.slide_one') : t('content.slides_count', { count: s.count });
			case 'mindmap':
				return t('content.mind_map');
			case 'infographic':
				return t('content.infographic');
			case 'audio':
				return s.seconds
					? t('content.audio_minutes', { count: Math.max(1, Math.round(s.seconds / 60)) })
					: t('content.audio_recording');
		}
	}
	const writingLabel = (kind: StudyKind) => `${t(`studio.writing.${kind}`)}…`;
	/** Work the notebook is doing right now, from real state only. */
	const activity = $derived.by(() => {
		const items: string[] = [];
		for (const name of pending) items.push(t('content.activity_adding', { name }));
		for (const source of sources) {
			if (source.error) items.push(`${source.title}: ${source.error}`);
			else if (source.transcribing) items.push(`${source.title}: ${transcribingNote(source.transcribing)}`);
			else if (source.reading) items.push(`${source.title}: ${readingNote(source.reading)}`);
		}
		if (embedding) items.push(embeddingNote(embedding));
		for (const run of writing) {
			items.push(`${writingLabel(run.kind)}${run.detail ? ` (${run.detail})` : ''}`);
		}
		for (const name of reports) items.push(t('content.writing_report', { name }));
		return items;
	});
	function jump(id: string) {
		document.getElementById(id)?.scrollIntoView({ block: 'start' });
	}

	let panel = $state<HTMLElement>();
	let toggle = $state<HTMLButtonElement>();
	let returnTo: HTMLElement | null = null;

	// Opened over the page, the contents take focus and a history entry, and
	// give focus back on closing. As a column they are always on the page, so
	// they need neither.
	$effect(() => {
		if (open && !wide.current) {
			returnTo = document.activeElement instanceof HTMLElement ? document.activeElement : null;
			toggle?.focus();
			pushLayer('contents');
		} else if ((!open || wide.current) && returnTo) {
			const target = returnTo;
			returnTo = null;
			if (!panel?.contains(document.activeElement) && document.activeElement !== document.body) return;
			target.focus();
		}
	});

	// The composer's source count brings focus to the sources list when the
	// column is already on screen.
	let seenReveal = 0;
	$effect(() => {
		if (reveal === seenReveal) return;
		seenReveal = reveal;
		if (wide.current) panel?.querySelector<HTMLElement>('.sources-part .source')?.focus();
	});

	closeOnBack('contents', () => open && !wide.current, () => (open = false));
	$effect(() => {
		if (!open || wide.current) popLayer('contents');
	});

	/** Runs an action from the list, closing the contents first, so a sheet the
	 * action opens takes its history entry after theirs is gone. */
	const pick =
		<A extends unknown[]>(action: (...args: A) => void) =>
		async (...args: A) => {
			open = false;
			if (!wide.current) await popLayer('contents');
			action(...args);
		};
</script>

<svelte:window
	onkeydown={(e) => {
		if (open && e.key === 'Escape' && !e.defaultPrevented) {
			e.preventDefault();
			open = false;
		}
	}}
/>

{#if open}<button class="scrim" aria-label={t('content.close_scrim')} tabindex="-1" onclick={() => (open = false)}></button>{/if}
<aside class="contents" class:open aria-label={t('content.title')} {inert} bind:this={panel}>
	{#if ready}
		<div class="panel-tools">
			<nav class="jump" aria-label={t('content.sections')}>
				<button onclick={() => jump('contents-sources')}>{t('content.sources')}</button>
				{#if sources.length}
					<button onclick={() => jump('contents-study')}>{t('content.study')}</button>
					<button onclick={() => jump('contents-notes')}>{t('content.notes')}</button>
				{/if}
				{#if chats.length}
					<button onclick={() => jump('contents-conversations')}>{t('content.conversations')}</button>
				{/if}
				<button onclick={() => jump('contents-activity')}>{t('content.activity')}</button>
			</nav>
			{#if oncollapse}
				<button class="collapse" onclick={oncollapse}>{t('content.collapse')}</button>
			{/if}
		</div>
		<section class="part sources-part" id="contents-sources">
			{#if sources.length || pending.length}<h2>{t('content.sources')}</h2>{/if}
			<ol>
				{#each sources as source (source.id)}
					<li class:active={source.id === active} class:fresh={fresh.has(source.id)} class:off={source.excluded}>
						<button
							class="source"
							aria-label="{t('content.source_label', {
								title: source.title,
								letter: source.letter
							})}{source.excluded ? `, ${t('content.switched_off')}` : ''}"
							aria-current={source.id === active ? 'true' : undefined}
							onclick={() => pick(onopen)(source)}
						>
							<span class="siglum">{source.letter}</span>
							<span class="info">
								<span class="title">{source.title}</span>
								{#if source.error}
									<span class="error">{source.error}</span>
								{:else if source.transcribing}
									<span class="meta">{transcribingNote(source.transcribing)}</span>
								{:else if source.reading}
									<span class="meta">{readingNote(source.reading)}</span>
								{:else}
									<span class="meta">{sourceMeta(source.kind, source.pages)}</span>
								{/if}
							</span>
						</button>
						<label class="switch" title={t('content.use_title')}>
							<input
								class="check quiet"
								type="checkbox"
								checked={!source.excluded}
								aria-label={t('content.use_source', { title: source.title })}
								onchange={(e) => onexclude([source], !e.currentTarget.checked)}
							/>
						</label>
					</li>
				{/each}
				{#each pending as name, i (i)}
					<li class="pending">
						<span class="siglum" aria-hidden="true"></span>
						<span class="info">
							<span class="title">{name}</span>
							<span class="meta">{t('content.adding')}</span>
							<span class="progress" aria-hidden="true"></span>
						</span>
					</li>
				{/each}
			</ol>
			{#if embedding}
				<p class="index-note" role="status">{embeddingNote(embedding)}</p>
				{#if embedding.stage !== 'failed'}
					<span class="progress index-line" class:measured={indexed !== null} style:--indexed={indexed} aria-hidden="true"></span>
				{/if}
			{/if}
			{#if off.length}
				<p class="off-note">
					{off.length === sources.length
						? t('content.off_all')
						: t('content.off_count', { count: off.length })}
					<button class="link" onclick={() => onexclude(off, false)}>{t('content.switch_on_all')}</button>
				</p>
			{/if}
			<button class="add" onclick={pick(onadd)} aria-label={t('add_sources')}
				><span aria-hidden="true">+</span> {t('content.add_source')}</button
			>
		</section>

		{#if sources.length}
			<section class="part" id="contents-study">
				<h2>{t('content.study')}</h2>
				{#if studies.length || writing.length}
					<ul>
						{#each studies as set (set.id)}
							<li class:active={set.id === active}>
								<button class="item" aria-current={set.id === active ? 'true' : undefined} onclick={() => pick(onstudy)(set)}>
									<span class="title">{set.title}</span>
									<span class="meta">{studyMeta(set)}</span>
								</button>
							</li>
						{/each}
						{#each writing as run, i (i)}
							<li class="pending">
								<span class="title">{writingLabel(run.kind)}</span>
								{#if run.detail}<span class="meta">{run.detail}</span>{/if}
								<span class="progress" aria-hidden="true"></span>
							</li>
						{/each}
					</ul>
				{/if}
				<p class="adds">
					<button class="add" onclick={pick(() => onnewstudy('flashcards'))}
						><span aria-hidden="true">+</span> {t('content.flashcards')}</button
					>
					<button class="add" onclick={pick(() => onnewstudy('quiz'))}
						><span aria-hidden="true">+</span> {t('content.quiz')}</button
					>
					<button class="add" onclick={pick(() => onnewstudy('mindmap'))}
						><span aria-hidden="true">+</span> {t('content.mind_map')}</button
					>
					<button class="add" onclick={pick(() => onnewstudy('table'))}
						><span aria-hidden="true">+</span> {t('content.table')}</button
					>
					<button class="add" onclick={pick(() => onnewstudy('slides'))}
						><span aria-hidden="true">+</span> {t('content.slides')}</button
					>
					<button class="add" onclick={pick(() => onnewstudy('infographic'))}
						><span aria-hidden="true">+</span> {t('content.infographic')}</button
					>
					<button class="add" onclick={pick(() => onnewstudy('audio'))}
						><span aria-hidden="true">+</span> {t('content.audio')}</button
					>
				</p>
			</section>

			<section class="part" id="contents-notes">
				<h2>{t('content.notes')}</h2>
				{#if notes.length || reports.length}
					<ul>
						{#each notes as note (note.id)}
							<li class:active={note.id === active}>
								<button class="item" aria-current={note.id === active ? 'true' : undefined} onclick={() => pick(onnote)(note.id)}>
									<span class="title">{note.title}</span>
								</button>
							</li>
						{/each}
						{#each reports as name, i (i)}
							<li class="pending">
								<span class="title">{t('content.writing_report', { name })}</span>
								<span class="progress" aria-hidden="true"></span>
							</li>
						{/each}
					</ul>
				{/if}
				<p class="adds">
					<button class="add" onclick={pick(onnewnote)}><span aria-hidden="true">+</span> {t('note.new')}</button>
					<button class="add" onclick={pick(onnewreport)}
						><span aria-hidden="true">+</span> {t('content.report')}</button
					>
				</p>
			</section>

			{#if chats.length}
				<section class="part" id="contents-conversations">
					<h2>{t('content.conversations')}</h2>
					<ul>
						{#each chats as summary (summary.id)}
							<li class:active={summary.id === chat}>
								<button
									class="item"
									aria-current={summary.id === chat ? 'page' : undefined}
									onclick={() => pick(onchat)(summary.id)}
								>
									<span class="title">{summary.title}</span>
									<span class="meta">{countQuestions(summary.turns)}</span>
								</button>
							</li>
						{/each}
					</ul>
					{#if chat !== null}
						<button class="add" onclick={pick(onnewchat)}
							><span aria-hidden="true">+</span> {t('content.new_conversation')}</button
						>
					{/if}
				</section>
			{/if}
		{/if}
		<section class="part activity-part" id="contents-activity">
			<h2>{t('content.activity')}</h2>
			{#if activity.length}
				<ul class="activity">
					{#each activity as item, i (i)}
						<li class="activity-item">{item}</li>
					{/each}
				</ul>
			{:else}
				<p class="meta">{t('content.nothing_running')}</p>
			{/if}
		</section>
		<button class="toggle" bind:this={toggle} aria-expanded={open} onclick={() => (open = !open)}>
			{open ? t('content.close') : t('content.title')}
		</button>
	{/if}
</aside>

<style>
	.contents {
		font-size: var(--t-s);
	}
	.scrim,
	.toggle {
		display: none;
	}
	.part + .part {
		margin-top: 2.25rem;
	}
	.panel-tools {
		display: flex;
		gap: 0.75rem;
		align-items: baseline;
		justify-content: space-between;
		margin: 0 0 1.5rem;
	}
	.jump {
		display: flex;
		flex-wrap: wrap;
		gap: 0.1rem 0.85rem;
		min-width: 0;
	}
	.jump button,
	.collapse {
		padding: 0.25rem 0;
		border: 0;
		background: none;
		color: var(--ink-2);
		font-size: var(--t-xs);
		font-style: italic;
		cursor: pointer;
	}
	.jump button:hover,
	.collapse:hover {
		color: var(--rubric);
	}
	.collapse {
		display: none;
		flex: none;
		white-space: nowrap;
	}
	@media (min-width: 1240px) {
		.collapse {
			display: inline;
		}
	}
	.activity {
		margin: 0;
		padding: 0;
	}
	.activity-item {
		line-height: 1.35;
		overflow-wrap: anywhere;
	}
	.activity-item + .activity-item {
		margin-top: 0.35rem;
	}
	.part[id] {
		scroll-margin-top: 4rem;
	}
	h2 {
		margin: 0 0 0.75rem;
		font-size: var(--t-s);
		font-style: italic;
		font-weight: 400;
		color: var(--ink-2);
	}
	ol,
	ul {
		margin: 0;
		padding: 0;
		list-style: none;
	}
	.sources-part li {
		display: flex;
		gap: 0.5rem;
		align-items: flex-start;
	}
	.sources-part li + li {
		margin-top: 0.15rem;
	}
	.source {
		display: grid;
		flex: 1;
		grid-template-columns: 1.75rem minmax(0, 1fr);
		min-width: 0;
		padding: 0.4rem 0;
		border: 0;
		background: none;
		text-align: start;
		cursor: pointer;
	}
	/* The box is small; the label around it is the target, 24px and larger
	   for fingers, without moving the box. */
	.switch {
		display: grid;
		place-items: center;
		margin: 0.15rem -0.3rem 0;
		padding: 0.3rem;
		cursor: pointer;
	}
	@media (pointer: coarse) {
		.switch {
			margin: -0.35rem -0.85rem 0;
			padding: 0.85rem;
		}
	}
	/* On is the usual state, so it stays quiet; a switched-off source shows
	   an empty box and grey ink. */
	.check.quiet:checked {
		background: none;
		box-shadow: inset 0 0 0 1px var(--edge);
	}
	.check.quiet:checked::after {
		border-color: var(--ink-2);
	}
	.siglum {
		color: var(--rubric);
		font-size: var(--t-l);
		font-style: italic;
		font-weight: 600;
		line-height: 1.1;
	}
	li.off .siglum,
	li.off .title {
		color: var(--ink-2);
	}
	li.off .siglum {
		font-weight: 400;
	}
	.pending {
		display: grid;
		grid-template-columns: 1.75rem minmax(0, 1fr);
		padding: 0.4rem 0;
	}
	.part:not(.sources-part) .pending {
		display: block;
	}
	.info {
		display: flex;
		flex-direction: column;
		min-width: 0;
	}
	.title {
		display: -webkit-box;
		overflow: hidden;
		-webkit-box-orient: vertical;
		-webkit-line-clamp: 2;
		line-clamp: 2;
		line-height: 1.3;
		overflow-wrap: anywhere;
	}
	.item {
		display: flex;
		flex-direction: column;
		width: 100%;
		padding: 0.35rem 0;
		border: 0;
		background: none;
		text-align: start;
		cursor: pointer;
	}
	.source:hover .title,
	.item:hover .title,
	li.active .title {
		color: var(--rubric);
	}
	li.active .title {
		text-decoration: underline;
		text-decoration-thickness: 1px;
		text-underline-offset: 0.2em;
	}
	.meta,
	.error,
	.index-note,
	.off-note {
		font-size: var(--t-xs);
		font-style: italic;
		color: var(--ink-2);
	}
	.error {
		color: var(--danger);
	}
	.index-note,
	.off-note {
		margin: 0.5rem 0 0;
	}
	.link {
		padding: 0;
		border: 0;
		background: none;
		color: var(--rubric);
		font-size: inherit;
		font-style: normal;
		font-weight: 600;
		cursor: pointer;
	}
	/* Work in progress draws a hairline across, once per pass. */
	.progress {
		display: block;
		height: 1px;
		margin-top: 0.35rem;
		background: linear-gradient(var(--rubric), var(--rubric)) no-repeat left / 35% 100%, var(--line);
		animation: draw 1.6s var(--ease) infinite;
	}
	.index-line {
		display: none;
	}
	@keyframes draw {
		from {
			background-size: 0 100%, auto;
		}
		to {
			background-size: 100% 100%, auto;
		}
	}
	li.fresh .title {
		animation: arrive 900ms var(--ease);
	}
	@keyframes arrive {
		from {
			color: var(--rubric);
		}
	}
	.adds {
		display: flex;
		flex-wrap: wrap;
		gap: 0 1.25rem;
		margin: 0;
	}
	.add {
		margin-top: 0.6rem;
		padding: 0.25rem 0;
		border: 0;
		background: none;
		color: var(--rubric);
		font-size: var(--t-s);
		font-style: italic;
		cursor: pointer;
	}
	.adds .add {
		margin-top: 0.15rem;
	}
	.sources-part .add span {
		display: inline-block;
		width: 1.75rem;
		font-style: normal;
	}

	/* Without room for a contents column, the contents open as a drawer from
	   the running head. */
	@media (min-width: 720px) and (max-width: 1239px) {
		.contents:not(.open) {
			display: none;
		}
		.contents.open {
			position: fixed;
			inset-block: 0;
			inset-inline-start: 0;
			inset-inline-end: auto;
			z-index: 11;
			width: min(22rem, 86vw);
			padding: 1.5rem 1.5rem 2rem;
			overflow-y: auto;
			border-inline-end: 1px solid var(--line);
			background: var(--raised);
			animation: from-left 180ms var(--ease);
		}
		@keyframes from-left {
			from {
				transform: translateX(-1.5rem);
				opacity: 0;
			}
		}
		.scrim {
			display: block;
			position: fixed;
			inset: 0;
			z-index: 10;
			border: 0;
			background: var(--scrim);
		}
		.open .toggle {
			display: block;
			position: absolute;
			top: 1.1rem;
			inset-inline-end: 1.25rem;
			padding: 0.25rem;
			border: 0;
			background: none;
			color: var(--ink-2);
			font-size: var(--t-xs);
			font-style: italic;
			cursor: pointer;
		}
	}

	/* Phones: the sigla in a row along the bottom, in thumb reach. The rest of
	   the contents opens as a sheet from the same strip. */
	@media (max-width: 719px) {
		.contents:not(.open) {
			position: fixed;
			inset: auto 0 0;
			z-index: 4;
			display: flex;
			align-items: center;
			gap: 0.25rem;
			height: var(--strip, 3.4rem);
			padding: 0 0.75rem env(safe-area-inset-bottom);
			border-top: 1px solid var(--line);
			background: var(--page);
		}
		.contents:not(.open) .part:not(.sources-part),
		.contents:not(.open) .panel-tools,
		.contents:not(.open) h2,
		.contents:not(.open) .info,
		.contents:not(.open) .switch,
		.contents:not(.open) .off-note {
			display: none;
		}
		/* The strip has no room for the sentence, which the open contents show:
		   its edge shows the progress, and screen readers still get the words. */
		.contents:not(.open) .index-note {
			position: absolute;
			width: 1px;
			height: 1px;
			overflow: hidden;
			clip-path: inset(50%);
			white-space: nowrap;
		}
		.contents:not(.open) .index-line {
			display: block;
			position: absolute;
			inset: -1px 0 auto;
			margin: 0;
		}
		.contents:not(.open) .index-line.measured {
			background-size: calc(var(--indexed) * 100%) 100%, auto;
			animation: none;
		}
		.contents:not(.open) .sources-part {
			display: flex;
			flex: 1;
			align-items: center;
			min-width: 0;
			overflow-x: auto;
		}
		.contents:not(.open) ol {
			display: flex;
			gap: 0.25rem;
		}
		.contents:not(.open) .sources-part li + li {
			margin-top: 0;
		}
		.contents:not(.open) .source,
		.contents:not(.open) .pending {
			display: grid;
			place-items: center;
			grid-template-columns: none;
			width: 2.75rem;
			height: 2.75rem;
			padding: 0;
		}
		.contents:not(.open) li.active .source {
			box-shadow: inset 0 -2px 0 var(--rubric);
		}
		.contents:not(.open) .pending .siglum::before {
			content: '…';
		}
		.contents:not(.open) .add {
			flex: none;
			margin-block: 0;
			margin-inline-start: auto;
			margin-inline-end: 0;
			padding: 0.5rem 0.25rem;
			white-space: nowrap;
		}
		.contents:not(.open) .add span {
			width: auto;
			margin-inline-end: 0.25rem;
		}
		.toggle {
			display: block;
			flex: none;
			padding-block: 0.5rem;
			padding-inline-start: 0.75rem;
			padding-inline-end: 0.25rem;
			border: 0;
			background: none;
			color: var(--ink);
			font-size: var(--t-s);
			font-style: italic;
			cursor: pointer;
		}
		.open .toggle {
			position: absolute;
			top: 1rem;
			inset-inline-end: 1rem;
		}
		.scrim {
			display: block;
			position: fixed;
			inset: 0;
			z-index: 10;
			border: 0;
			background: var(--scrim);
		}
		.contents.open {
			position: fixed;
			inset: auto 0 0;
			z-index: 11;
			max-height: 86dvh;
			padding: 1.25rem 1.25rem calc(1.5rem + env(safe-area-inset-bottom));
			overflow-y: auto;
			border-radius: 14px 14px 0 0;
			background: var(--raised);
			box-shadow: 0 -1px 0 var(--line);
			animation: rise 180ms var(--ease);
		}
		@keyframes rise {
			from {
				transform: translateY(2rem);
				opacity: 0;
			}
		}
	}
</style>
