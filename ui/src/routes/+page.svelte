<script lang="ts">
	import { onMount } from 'svelte';
	import { page } from '$app/state';
	import {
		api,
		describe,
		ApiError,
		type Citation,
		type Notebook,
		type Research
	} from '#lib/api.ts';
	import Composer from '#lib/components/Composer.svelte';
	import AddSources from '#lib/components/AddSources.svelte';
	import TurnView from '#lib/components/Turn.svelte';
	import { Conversation } from '#lib/conversation.svelte.ts';
	import { Notices } from '#lib/notices.svelte.ts';
	import { t } from '#lib/i18n.svelte.ts';
	import ThemeSwitch from '#lib/components/ThemeSwitch.svelte';
	import LanguageSwitch from '#lib/components/LanguageSwitch.svelte';

	const CHAT_SLUG = 'chat';
	const CHAT_KEY = 'barrel.chat';

	let composer = $state<Composer>();
	let addSources = $state<AddSources>();
	let historyDialog: HTMLDialogElement;

	let error = $state<string | null>(null);
	let chatSlug = $state(CHAT_SLUG);
	let chatNotebook = $state<Notebook | null>(null);
	let activeCitations = $state<Citation[] | null>(null);
	let chatExcluded = $state<string[]>([]);

	const toggleChatExclusion = (sourceId: string) => {
		if (chatExcluded.includes(sourceId)) {
			chatExcluded = chatExcluded.filter((id) => id !== sourceId);
		} else {
			chatExcluded = [...chatExcluded, sourceId];
		}
	};

	const isChatExcluded = (sourceId: string) => chatExcluded.includes(sourceId);

	const notices = new Notices();
	const talk = new Conversation({
		slug: () => chatSlug,
		notices,
		box: () => composer,
		onempty: () => composer?.focus(),
		onnote: async () => {},
		excluded: () => chatExcluded
	});

	// Sync chat-level exclusions from saved turns (they carry excluded_sources from server)
	$effect(() => {
		for (const turn of talk.turns) {
			if (turn.excluded_sources) {
				for (const id of turn.excluded_sources) {
					if (!chatExcluded.includes(id)) chatExcluded = [...chatExcluded, id];
				}
			}
		}
	});

	const sources = $derived(new Map((chatNotebook?.sources ?? []).map((s) => [s.id, s])));
	const allSources = $derived(chatNotebook?.sources ?? []);
	const sourceCount = $derived(
		allSources.filter((s) => !s.excluded && !chatExcluded.includes(s.id)).length
	);
	const greeting = $derived(talk.turns.length === 0 && talk.live.length === 0);

	function storedChatSlug(): string | null {
		if (typeof localStorage === 'undefined') return null;
		const value = localStorage.getItem(CHAT_KEY);
		return value || null;
	}

	function rememberChatSlug(slug: string) {
		if (typeof localStorage === 'undefined') return;
		localStorage.setItem(CHAT_KEY, slug);
	}

	async function findNotebook(slug: string): Promise<Notebook | null> {
		try {
			return await api.notebook(slug);
		} catch (e) {
			if (e instanceof ApiError && e.status === 404) return null;
			throw e;
		}
	}

	async function ensureChat() {
		try {
			let notebook: Notebook | null = null;
			const candidates = [...new Set([storedChatSlug(), CHAT_SLUG].filter(Boolean) as string[])];
			for (const slug of candidates) {
				notebook = await findNotebook(slug);
				if (notebook) {
					chatSlug = notebook.slug;
					rememberChatSlug(notebook.slug);
					break;
				}
			}
			if (!notebook) {
				notebook = await api.createNotebook('Chat');
				chatSlug = notebook.slug;
				rememberChatSlug(notebook.slug);
			}
			chatNotebook = notebook;
			const chats = await api.chats(chatSlug);
			const urlChat = page.url.searchParams.get('c');
			if (urlChat && chats.some((c) => c.id === urlChat)) {
				await talk.open(urlChat);
			} else {
				talk.chats = chats;
				await talk.startNew();
			}
		} catch (e) {
			error = describe(e);
		}
	}

	async function refreshChatNotebook() {
		try {
			chatNotebook = await api.notebook(chatSlug);
		} catch (e) {
			error = describe(e);
		}
	}

	async function handleAddFiles(files: File[]) {
		try {
			await api.addFiles(chatSlug, files);
			await refreshChatNotebook();
		} catch (e) {
			error = describe(e);
		}
	}

	async function handleAddUrl(url: string): Promise<string | null> {
		try {
			await api.addUrl(chatSlug, url);
			await refreshChatNotebook();
			return null;
		} catch (e) {
			return describe(e);
		}
	}

	async function handleAddText(title: string, text: string): Promise<string | null> {
		try {
			await api.addText(chatSlug, title, text);
			await refreshChatNotebook();
			return null;
		} catch (e) {
			return describe(e);
		}
	}

	async function handleFind(question: string): Promise<Research | string> {
		try {
			return await api.research(chatSlug, question);
		} catch (e) {
			return describe(e);
		}
	}

	async function handleRemoveSource(sourceId: string) {
		try {
			await api.removeSource(chatSlug, sourceId);
			await refreshChatNotebook();
		} catch (e) {
			error = describe(e);
		}
	}

	function suggest(text: string) {
		composer?.fill(text);
	}

	onMount(ensureChat);
</script>

<svelte:head>
	<title>{t('app.name')}</title>
</svelte:head>

<div class="page">
	<header class="masthead">
		<a class="logo" href="/">
			<span class="logo-mark" aria-hidden="true"></span>
			<span class="logo-text">{t('app.name')}</span>
		</a>
		<span class="masthead-tools">
			<button class="tool" onclick={() => historyDialog.showModal()}>{t('chat.history')}</button>
			<a class="tool" href="/library">{t('library')}</a>
			<LanguageSwitch />
			<ThemeSwitch />
		</span>
	</header>

	<main class:landing={greeting}>
		{#if greeting}
			<div class="hero">
				<h1 class="greeting">{t('chat.greeting')}</h1>
				<p class="subtitle">{t('chat.subtitle')}</p>
				<div class="suggestions">
					<button onclick={() => suggest(t('suggest.summarize'))}>{t('suggest.summarize')}</button>
					<button onclick={() => suggest(t('suggest.compare'))}>{t('suggest.compare')}</button>
					<button onclick={() => suggest(t('suggest.explain'))}>{t('suggest.explain')}</button>
					<button onclick={() => suggest(t('suggest.find'))}>{t('suggest.find')}</button>
				</div>
			</div>
		{:else}
			<div class="turns">
				{#each talk.turns as turn, i (turn.ts)}
					<TurnView
						slug={chatSlug}
						{turn}
						number={i + 1}
						{sources}
						active={activeCitations}
						onopen={(cited) => (activeCitations = cited)}
						onsuggest={(text) => suggest(text)}
					/>
				{/each}
				{#each talk.live as request, i (request.id)}
					<TurnView
						slug={chatSlug}
						turn={request.turn}
						number={talk.turns.length + i + 1}
						{sources}
						active={activeCitations}
						onopen={(cited) => (activeCitations = cited)}
						live
						fill={i === talk.live.length - 1}
						error={request.error}
						stopped={request.stopped}
						reading={request.reading}
						thinking={request.thinking}
						since={request.since}
						onretry={() => talk.retry(request)}
						onstop={() => talk.stop(request)}
						onsuggest={(text) => suggest(text)}
					/>
				{/each}
			</div>
		{/if}

		<div class="composer-dock">
			{#if error}
				<p class="problem" role="alert">{error}</p>
			{/if}
			{#if allSources.length}
				<div class="source-strip" aria-label={t('chat.sources')}>
					{#each allSources as source (source.id)}
						<div class="chip-wrap">
							<a
								class="chip"
								class:off={source.excluded || chatExcluded.includes(source.id)}
								href={`/n/${chatSlug}`}
								title={source.title}
							>
								<span class="sigil">{source.letter}</span>
								<span class="chip-title">{source.title}</span>
							</a>
							<button
								class="chip toggle"
								class:excluded={chatExcluded.includes(source.id)}
								onclick={() => toggleChatExclusion(source.id)}
								aria-label={chatExcluded.includes(source.id)
									? t('chat.include_source', { title: source.title })
									: t('chat.exclude_source', { title: source.title })}
								aria-pressed={chatExcluded.includes(source.id)}
							>
								<svg viewBox="0 0 16 16" aria-hidden="true">
									{#if chatExcluded.includes(source.id)}
										<path d="M4 8h8M8 4v8" />
									{:else}
										<path d="M4 4l8 8M12 4l-8 8" />
									{/if}
								</svg>
							</button>
							<button
								class="chip remove"
								onclick={() => handleRemoveSource(source.id)}
								aria-label={t('chat.remove_source', { title: source.title })}
							>
								<svg viewBox="0 0 16 16" aria-hidden="true"><path d="M4 4l8 8M12 4l-8 8" /></svg>
							</button>
						</div>
					{/each}
					<button class="chip add" onclick={() => addSources?.show()}>
						{t('chat.add_source')}
					</button>
				</div>
			{/if}
			<Composer
				bind:this={composer}
				sourceCount={sourceCount}
				busy={talk.busy}
				onask={(q, d) => talk.ask(q, d)}
				onstop={() => talk.stop()}
				onsource={() => addSources?.show()}
			/>
		</div>
	</main>

	{#if activeCitations}
		<section class="citations" aria-label={t('chat.citations')}>
			<header>
				<h2>{t('chat.citations')}</h2>
				<button class="tool" onclick={() => (activeCitations = null)}>{t('close')}</button>
			</header>
			<ul>
				{#each activeCitations as citation, i (i)}
					<li class:missing={!citation.verified}>
						<span class="sigil">{citation.letter}</span>
						<span class="loc">
							{#if citation.page}p. {citation.page}{/if}
							{#if !citation.verified}· {t('chat.unverified')}{/if}
						</span>
						<span class="quote">“{citation.quote}”</span>
					</li>
				{/each}
			</ul>
		</section>
	{/if}

	<dialog bind:this={historyDialog} class="history" aria-labelledby="history-title">
		<header>
			<h2 id="history-title">{t('chat.history')}</h2>
			<button class="tool" onclick={() => historyDialog.close()}>{t('close')}</button>
		</header>
		<button
			class="new"
			onclick={() => {
				historyDialog.close();
				talk.startNew();
			}}
		>
			{t('chat.new')}
		</button>
		{#if talk.chats.length === 0}
			<p class="empty">{t('chat.history_empty')}</p>
		{:else}
			<ul class="chat-list">
				{#each talk.chats as item (item.id)}
					<li>
						<button
							onclick={() => {
								historyDialog.close();
								talk.open(item.id);
							}}
						>
							<span class="chat-title">{item.title || t('chat.new')}</span>
							<span class="chat-meta">{t('chat.turn_count', { count: item.turns })}</span>
						</button>
					</li>
				{/each}
			</ul>
		{/if}
	</dialog>

	<AddSources
		bind:this={addSources}
		onfiles={handleAddFiles}
		onurl={handleAddUrl}
		ontext={handleAddText}
		onfind={handleFind}
	/>
</div>

<style>
	.page {
		width: min(100% - 2rem, 48rem);
		margin: 0 auto;
		padding: 0 0 2rem;
		display: flex;
		flex-direction: column;
		min-height: 100dvh;
	}

	.masthead {
		display: flex;
		align-items: baseline;
		justify-content: space-between;
		gap: 1rem;
		padding: 1rem 0 0.7rem;
		border-bottom: 1px solid var(--line);
		flex-shrink: 0;
	}

	.logo {
		display: inline-flex;
		align-items: baseline;
		gap: 0.55rem;
		color: inherit;
		text-decoration: none;
	}

	.logo-mark {
		width: 1rem;
		height: 1rem;
		border: 2px solid var(--rubric);
		border-bottom-width: 5px;
		border-radius: 1px;
		transform: translateY(0.1em);
	}

	.logo-text {
		font-size: var(--t-m);
		font-weight: 600;
		letter-spacing: 0.01em;
	}

	.masthead-tools {
		display: flex;
		gap: 1rem;
		align-items: baseline;
		flex-wrap: wrap;
		justify-content: flex-end;
	}

	.tool {
		padding: 0;
		border: 0;
		background: none;
		color: var(--ink-2);
		font: inherit;
		font-size: var(--t-xs);
		font-style: italic;
		text-decoration: none;
		cursor: pointer;
	}

	.tool:hover {
		color: var(--ink);
	}

	main {
		flex: 1;
		display: flex;
		flex-direction: column;
	}

	main.landing {
		justify-content: center;
	}

	.hero {
		margin: 2rem 0 2.5rem;
		text-align: center;
	}

	.greeting {
		margin: 0;
		font-size: var(--t-display);
		font-weight: 500;
		font-variation-settings: 'opsz' 72;
		line-height: 1.08;
		letter-spacing: -0.015em;
	}

	.subtitle {
		margin: 0.9rem auto 0;
		max-width: 34rem;
		color: var(--ink-2);
		font-size: var(--t-s);
		font-style: italic;
	}

	.suggestions {
		display: flex;
		flex-wrap: wrap;
		gap: 0.5rem;
		justify-content: center;
		margin-top: 1.6rem;
	}

	.suggestions button {
		padding: 0.5rem 0.85rem;
		border: 1px solid var(--line);
		border-radius: 999px;
		background: var(--raised);
		color: var(--ink-2);
		font-size: var(--t-xs);
		cursor: pointer;
	}

	.suggestions button:hover {
		border-color: var(--rubric);
		color: var(--rubric);
	}

	.turns {
		display: flex;
		flex-direction: column;
		gap: 3rem;
		padding: 2rem 0 1rem;
	}

	.composer-dock {
		position: sticky;
		bottom: 0;
		margin-top: auto;
		padding: 0.75rem 0 1.25rem;
		background: var(--page);
	}

	main.landing .composer-dock {
		position: static;
		margin-top: 0;
		padding: 0;
	}

	.source-strip {
		display: flex;
		gap: 0.45rem;
		align-items: center;
		overflow-x: auto;
		padding: 0.15rem 0 0.6rem;
		scrollbar-width: none;
	}

	.source-strip::-webkit-scrollbar {
		display: none;
	}

	.chip {
		display: inline-flex;
		gap: 0.35rem;
		align-items: center;
		max-width: 14rem;
		padding: 0.3rem 0.6rem;
		border: 1px solid var(--line);
		border-radius: 999px;
		background: var(--raised);
		color: var(--ink-2);
		font-size: var(--t-xs);
		text-decoration: none;
		white-space: nowrap;
		cursor: pointer;
	}

	.chip:hover {
		border-color: var(--rubric);
		color: var(--rubric);
	}

	.chip.off,
	.chip.excluded {
		opacity: 0.55;
		text-decoration: line-through;
	}

	.chip.add {
		flex-shrink: 0;
		font-style: italic;
	}

	.chip-wrap {
		display: inline-flex;
		align-items: center;
		gap: 0.2rem;
	}

	.chip.remove {
		display: grid;
		place-items: center;
		width: 1.75rem;
		height: 1.75rem;
		border: 0;
		border-radius: 999px;
		background: transparent;
		color: var(--ink-2);
		cursor: pointer;
		flex-shrink: 0;
	}

	.chip.remove:hover {
		background: var(--highlight);
		color: var(--danger);
	}

	.chip.remove svg {
		width: 0.875rem;
		height: 0.875rem;
		fill: none;
		stroke: currentColor;
		stroke-width: 1.75;
		stroke-linecap: round;
	}

	.chip-title {
		overflow: hidden;
		text-overflow: ellipsis;
	}

	.sigil {
		flex-shrink: 0;
		font-weight: 600;
		color: var(--rubric);
	}

	.problem {
		margin: 0 0 0.75rem;
		color: var(--danger);
		font-size: var(--t-s);
	}

	.citations {
		position: fixed;
		inset-inline: 0;
		bottom: 0;
		z-index: 20;
		max-height: 45dvh;
		overflow-y: auto;
		padding: 1rem 1.5rem calc(1rem + env(safe-area-inset-bottom));
		border-top: 1px solid var(--line);
		background: var(--raised);
		box-shadow: 0 -12px 40px var(--scrim);
	}

	.citations header,
	.history header {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 1rem;
	}

	.citations h2,
	.history h2 {
		margin: 0;
		font-size: var(--t-l);
		font-style: italic;
		font-weight: 400;
	}

	.citations ul {
		display: flex;
		flex-direction: column;
		gap: 0.75rem;
		margin: 0.9rem 0 0;
		padding: 0;
		list-style: none;
	}

	.citations li {
		display: grid;
		grid-template-columns: auto 1fr;
		gap: 0.15rem 0.6rem;
		font-size: var(--t-s);
	}

	.citations .quote {
		grid-column: 2;
		color: var(--ink-2);
	}

	.citations li.missing .loc {
		color: var(--danger);
	}

	.history {
		width: min(100% - 2rem, 30rem);
		max-height: 80dvh;
		overflow-y: auto;
		padding: 1.25rem 1.5rem;
		border: 0;
		border-radius: 8px;
		background: var(--raised);
		color: var(--ink);
		box-shadow: 0 0 0 1px var(--line);
	}

	.history::backdrop {
		background: var(--scrim);
	}

	.new {
		margin: 1rem 0;
		padding: calc(0.5rem - var(--cap-lift)) 1rem calc(0.5rem + var(--cap-lift));
		border: 1px solid var(--rubric);
		border-radius: 4px;
		background: var(--rubric);
		color: var(--on-accent);
		font-weight: 600;
		cursor: pointer;
	}

	.empty {
		margin: 0.5rem 0;
		color: var(--ink-2);
		font-size: var(--t-s);
		font-style: italic;
	}

	.chat-list {
		margin: 0;
		padding: 0;
		list-style: none;
	}

	.chat-list li + li {
		border-top: 1px solid var(--line);
	}

	.chat-list button {
		display: flex;
		align-items: baseline;
		justify-content: space-between;
		gap: 1rem;
		width: 100%;
		padding: 0.75rem 0;
		border: 0;
		background: none;
		color: inherit;
		text-align: start;
		cursor: pointer;
	}

	.chat-list button:hover .chat-title {
		color: var(--rubric);
	}

	.chat-title {
		font-size: var(--t-s);
	}

	.chat-meta {
		flex-shrink: 0;
		color: var(--ink-2);
		font-size: var(--t-xs);
		font-style: italic;
	}

	@media (max-width: 719px) {
		.greeting {
			font-size: var(--t-xxl);
		}
		.hero {
			margin-top: 1rem;
		}
	}
</style>
