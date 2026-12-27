<script lang="ts">
	import { onMount } from 'svelte';
	import { page } from '$app/state';
	import {
		api,
		describe,
		ApiError,
		type Citation,
		type Notebook,
		type Research,
		type SearchScope,
		type ResearchDepth,
		type NotebookSummary
		} from '#lib/api.ts';
	import Composer from '#lib/components/Composer.svelte';
	import AddSources from '#lib/components/AddSources.svelte';
	import TurnView from '#lib/components/Turn.svelte';
	import { Conversation } from '#lib/conversation.svelte.ts';
	import { Notices } from '#lib/notices.svelte.ts';
	import { t } from '#lib/i18n.svelte.ts';
	import { ago } from '#lib/format.ts';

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
	let searchScope = $state<SearchScope>('hybrid');
	let researchDepth = $state<ResearchDepth>('quick');

	// Recent work for home page
	let recentNotebooks = $state<NotebookSummary[]>([]);
	let recentChats = $state<
			Array<{ id: string; title: string; turns: number; updated: number; notebook_slug: string }>
		>([]);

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

	async function loadRecentWork() {
		try {
			// Recent conversations live in the general-chat notebook.
			const chatNb = await findNotebook(CHAT_SLUG);
			if (chatNb) {
				const chats = await api.chats(chatNb.slug);
				recentChats = chats.slice(0, 4).map((c) => ({
					id: c.id,
					title: c.title || t('chat.new'),
					turns: c.turns,
					updated: c.updated,
					notebook_slug: chatNb.slug
				}));
			}
			// Recent notebooks as cards, without the chat notebook itself.
			const notebooks = await api.notebooks();
			recentNotebooks = notebooks.filter((n) => n.slug !== chatNb?.slug).slice(0, 6);
		} catch (e) {
			console.warn('Failed to load recent work:', e);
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
			talk.chats = chats;
			const urlChat = page.url.searchParams.get('c');
			if (urlChat && chats.some((c) => c.id === urlChat)) {
				await talk.open(urlChat);
			} else {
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

	onMount(async () => {
		await loadRecentWork();
		await ensureChat();
	});
</script>

<svelte:head>
	<title>{t('app.name')}</title>
</svelte:head>

<div class="page">
	<main class:landing={greeting}>
		{#if greeting}
			<div class="hero">
				<h1 class="greeting">{t('chat.greeting')}</h1>
				<p class="subtitle">{t('chat.subtitle')}</p>
				<ul class="prompt-chips" role="list" aria-label={t('home.example_prompts')}>
					{#each [
						{ text: t('suggest.summarize'), action: () => suggest(t('suggest.summarize')) },
						{ text: t('suggest.compare'), action: () => suggest(t('suggest.compare')) },
						{ text: t('suggest.explain'), action: () => suggest(t('suggest.explain')) },
						{ text: t('suggest.find'), action: () => suggest(t('suggest.find')) }
					] as prompt (prompt.text)}
						<li><button type="button" class="prompt-chip" onclick={prompt.action}>{prompt.text}</button></li>
					{/each}
				</ul>
				{#if recentNotebooks.length || recentChats.length}
					<div class="recent-work" aria-label={t('home.recent_work')}>
						<h2 class="recent-work-title">{t('home.recent_work')}</h2>
						<div class="recent-work-grid">
							{#each recentNotebooks.slice(0, 3) as nb (nb.slug)}
								<a href={`/n/${encodeURIComponent(nb.slug)}`} class="recent-item notebook">
									<svg class="recent-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><path d="M4 19.5A2.5 2.5 0 0 1 6.5 17H20"/><path d="M6.5 2H20v20H6.5A2.5 2.5 0 0 1 4 19.5v-15A2.5 2.5 0 0 1 6.5 2z"/></svg>
									<span class="recent-title">{nb.title}</span>
									<span class="recent-meta">{nb.sources.length === 1 ? t('library.source_one', { count: 1 }) : t('library.source_count', { count: nb.sources.length })} · {ago(nb.updated)}</span>
								</a>
							{/each}
							{#each recentChats.slice(0, 3) as chat (chat.id)}
								<button class="recent-item chat" onclick={() => talk.open(chat.id)}>
									<svg class="recent-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><path d="M21 15a2 2 0 0 1-2 2H7l-4 4V5a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2z"/></svg>
									<span class="recent-title">{chat.title}</span>
									<span class="recent-meta">{t('chat.turn_count', { count: chat.turns || 0 })} · {ago(chat.updated)}</span>
								</button>
							{/each}
						</div>
					</div>
				{/if}
			</div>
		{:else}
			<div class="turns">
				{#each talk.turns as turn, i (turn.ts)}
					<TurnView
						slug={chatSlug}
						{turn}
						trace={talk.traces.get(turn.ts)}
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
						trace={request}
						number={talk.turns.length + i + 1}
						{sources}
						active={activeCitations}
						onopen={(cited) => (activeCitations = cited)}
						webSources={request.webSources}
						live
						fill={i === talk.live.length - 1}
						error={request.error}
						stopped={request.stopped}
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
			<div class="dock-tools">
				<button class="tool" onclick={() => historyDialog?.showModal()}>{t('chat.history')}</button>
			</div>
			{#if allSources.length && !greeting}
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
				scope={searchScope}
				onscope={(s) => (searchScope = s)}
				depth={researchDepth}
				ondepth={(d) => (researchDepth = d)}
				onask={(q, s, d) => talk.ask(q, s, d)}
				onstop={() => talk.stop()}
				onsource={() => addSources?.show()}
			/>
		</div>
	</main>

	{#if activeCitations}
		<section class="citations" class:open={true} aria-label={t('chat.citations')}>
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
		width: 100%;
		max-width: none;
		margin: 0;
		padding: 0;
		display: flex;
		flex-direction: column;
		min-height: 100%;
	}

	main {
		flex: 1;
		display: flex;
		flex-direction: column;
		min-height: 0;
	}

	main.landing {
		justify-content: center;
		align-items: center;
		padding: 2rem 1rem;
	}

	.hero {
		margin: 0;
		text-align: center;
		max-width: 52rem;
		width: 100%;
	}

	.greeting {
		margin: 0 0 0.75rem;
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

	.prompt-chips {
		list-style: none;
		margin: 2rem 0 0;
		display: flex;
		gap: 0.5rem;
		overflow-x: auto;
		padding: 0.25rem 0.25rem 0.5rem;
		scrollbar-width: thin;
		justify-content: center;
	}

	@media (min-width: 720px) {
		.prompt-chips {
			flex-wrap: wrap;
			overflow-x: visible;
		}
	}

	.prompt-chip {
		flex-shrink: 0;
		padding: 0.6rem 1rem;
		border: 1px solid var(--line);
		border-radius: 999px;
		background: var(--raised);
		color: var(--ink-2);
		font-size: var(--t-s);
		font-weight: 500;
		cursor: pointer;
		transition: all 0.15s;
		white-space: nowrap;
	}

	.prompt-chip:hover {
		border-color: var(--rubric);
		color: var(--rubric);
		background: var(--sunken);
	}

	.prompt-chip:focus-visible {
		outline: 2px solid var(--rubric);
		outline-offset: 2px;
	}

	.turns {
		display: flex;
		flex-direction: column;
		gap: 3rem;
		padding: 2rem 0 1rem;
		flex: 1;
		overflow-y: auto;
		max-width: 48rem;
		margin: 0 auto;
		width: 100%;
	}

	.composer-dock {
		margin-top: auto;
		padding: 0.75rem 0 1.25rem;
		background: var(--page);
		border-top: 1px solid var(--line);
		max-width: 48rem;
		margin-left: auto;
		margin-right: auto;
		width: 100%;
		box-sizing: border-box;
	}

	main.landing .composer-dock {
		position: static;
		margin-top: 2rem;
		padding: 0;
		border-top: none;
		background: transparent;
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
		inset-block-start: 0;
		inset-inline-end: 0;
		height: 100dvh;
		z-index: 20;
		max-height: none;
		overflow-y: auto;
		padding: 1.5rem 1.5rem calc(1.5rem + env(safe-area-inset-bottom));
		border-inline-start: 1px solid var(--line);
		background: var(--raised);
		box-shadow: -12px 0 40px var(--scrim);
		width: min(44rem, 100%);
		box-sizing: border-box;
		transform: translateX(100%);
		transition: transform 0.25s ease;
		visibility: hidden;
	}
	:global([dir='rtl']) .citations:not(.open) {
		transform: translateX(-100%);
	}
	.citations.open {
		transform: none;
		visibility: visible;
	}
	@media (max-width: 1239px) {
		.citations {
			inset-block-start: auto;
			inset-inline: 0;
			bottom: 0;
			height: auto;
			max-height: 45dvh;
			transform: translateY(100%);
		}
		:global([dir='rtl']) .citations:not(.open) {
			transform: translateY(100%);
		}
		.citations.open {
			transform: none;
		}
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

	.dock-tools {
		display: flex;
		justify-content: flex-end;
		margin-bottom: 0.35rem;
	}

	.dock-tools .tool {
		padding: 0.3rem 0.7rem;
		border: 0;
		border-radius: 6px;
		background: transparent;
		color: var(--ink-2);
		font-size: var(--t-xs);
		font-style: italic;
		cursor: pointer;
	}

	.dock-tools .tool:hover {
		background: var(--sunken);
		color: var(--rubric);
	}

	.recent-work {
		margin-top: 3rem;
		width: 100%;
	}

	.recent-work-title {
		margin: 0 0 1rem;
		font-size: var(--t-s);
		font-weight: 600;
		color: var(--ink-2);
		text-transform: uppercase;
		letter-spacing: 0.05em;
	}

	.recent-work-grid {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(200px, 1fr));
		gap: 0.75rem;
	}

	.recent-item {
		display: flex;
		flex-direction: column;
		gap: 0.35rem;
		padding: 1rem;
		border: 1px solid var(--line);
		border-radius: 12px;
		background: var(--raised);
		text-decoration: none;
		color: inherit;
		font: inherit;
		cursor: pointer;
		transition: border-color 0.15s, transform 0.15s, box-shadow 0.15s;
	}

	.recent-item:hover {
		border-color: var(--rubric);
		box-shadow: 0 4px 12px var(--scrim);
		transform: translateY(-2px);
	}

	.recent-item:focus-visible {
		outline: 2px solid var(--rubric);
		outline-offset: 2px;
	}

	.recent-icon {
		width: 20px;
		height: 20px;
		color: var(--rubric);
		flex-shrink: 0;
	}

	.recent-title {
		font-size: var(--t-m);
		font-weight: 500;
		color: var(--ink);
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
	}

	.recent-meta {
		font-size: var(--t-xs);
		color: var(--ink-2);
	}

	@media (max-width: 719px) {
		.greeting {
			font-size: var(--t-xxl);
		}
		.hero {
			margin-top: 1rem;
		}
		.prompt-chips {
			justify-content: flex-start;
			padding-bottom: 0.75rem;
		}
		.prompt-chip {
			font-size: var(--t-xs);
			padding: 0.5rem 0.85rem;
		}
		.recent-work-grid {
			grid-template-columns: 1fr;
		}
		.turns {
			padding: 1rem 0 0.5rem;
		}
		.composer-dock {
			padding: 0.5rem 0 1rem;
		}
		.citations {
			padding: 0.75rem 1rem calc(0.75rem + env(safe-area-inset-bottom));
		}
	}
</style>