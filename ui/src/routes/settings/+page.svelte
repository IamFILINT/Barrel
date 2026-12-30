<script lang="ts">
	import { onMount } from 'svelte';
	import { api, describe, type SearchBackend, type Settings } from '#lib/api.ts';
	import Choice from '#lib/components/Choice.svelte';
	import OcrScriptForm from '#lib/components/OcrScriptForm.svelte';
	import LanguageSwitch from '#lib/components/LanguageSwitch.svelte';
	import ThemeSwitch from '#lib/components/ThemeSwitch.svelte';
	import { t } from '#lib/i18n.svelte.ts';

	let settings = $state<Settings | null>(null);
	let error = $state<string | null>(null);

	let backend = $state<SearchBackend>('duckduckgo');
	let searxng = $state('');
	let autoWebSearch = $state(true);
	let searchSaved = $state(false);
	let searchError = $state<string | null>(null);

	let modelState = $state<'idle' | 'pending' | 'ok' | 'error'>('idle');
	let modelError = $state('');

	async function testModel() {
		if (modelState === 'pending') return;
		modelState = 'pending';
		modelError = '';
		try {
			await api.testModel();
			modelState = 'ok';
		} catch (e) {
			modelError = describe(e);
			modelState = 'error';
		}
	}

	onMount(async () => {
		try {
			settings = await api.settings();
			backend = settings.search.backend;
			searxng = settings.search.searxng_url ?? '';
			autoWebSearch = settings.search.auto_web_search;
		} catch (e) {
			error = describe(e);
		}
	});

	async function saveSearch(event: SubmitEvent) {
		event.preventDefault();
		searchSaved = false;
		searchError = null;
		try {
			settings = await api.saveSettings({
				search: { backend, searxng_url: searxng.trim() || undefined, auto_web_search: autoWebSearch }
			});
			searchSaved = true;
		} catch (e) {
			searchError = describe(e);
		}
	}

	// The rail on the side of the panel, as Perplexity lists its settings:
	// one category open at a time, with a search that finds one by name.
	type Category = 'appearance' | 'model' | 'search' | 'ocr';
	const CATEGORIES: { id: Category; labelKey: string; terms: string }[] = [
		{ id: 'appearance', labelKey: 'settings.appearance', terms: 'appearance theme language light dark auto english persian ظاهر تم زبان فارسی انگلیسی' },
		{ id: 'model', labelKey: 'settings.model', terms: 'model inference answers built-in combo auto general مدل پاسخ' },
		{ id: 'search', labelKey: 'settings.web_search', terms: 'search web duckduckgo searxng find sources جستجو وب داک‌داک‌گو سراینگ' },
		{ id: 'ocr', labelKey: 'settings.ocr', terms: 'ocr scan pdf scanned document اسکن سند پی‌دی‌اف' }
	];
	let open = $state<Category>('appearance');
	let filter = $state('');

	const shown = $derived.by(() => {
		const q = filter.trim().toLowerCase();
		if (!q) return CATEGORIES;
		return CATEGORIES.filter((cat) => `${t(cat.labelKey)} ${cat.terms}`.toLowerCase().includes(q));
	});
	// If the search hides the open category, the first match takes its place.
	const active = $derived(shown.find((cat) => cat.id === open) ?? shown[0]);
</script>

<svelte:head><title>{t('settings.title')} · {t('app.name')}</title></svelte:head>

<div class="page">
	<nav>
		<a href="/">{t('chat')}</a>
		<a href="/library">{t('library')}</a>
		<LanguageSwitch />
		<ThemeSwitch />
	</nav>
	<h1>{t('settings.title')}</h1>

	{#if error}
		<p class="problem" role="alert">{error}</p>
	{/if}

	<div class="panel">
		<aside class="rail" aria-label={t('settings.title')}>
			<input
				class="filter"
				type="search"
				bind:value={filter}
				placeholder={t('settings.filter')}
				aria-label={t('settings.filter')}
			/>
			<ul>
				{#each shown as cat (cat.id)}
					<li>
						<button type="button" class:current={cat.id === active?.id} onclick={() => (open = cat.id)}>
							{t(cat.labelKey)}
						</button>
					</li>
				{/each}
			</ul>
			{#if shown.length === 0}<p class="hint">{t('settings.no_match')}</p>{/if}
		</aside>

		<div class="content">
			{#if active?.id === 'appearance'}
				<section aria-labelledby="theme-heading">
					<h2 id="theme-heading">{t('theme')}</h2>
					<ThemeSwitch />
				</section>
				<section aria-labelledby="language-heading">
					<h2 id="language-heading">{t('language')}</h2>
					<p class="hint">{t('settings.language_hint')}</p>
					<LanguageSwitch />
				</section>
			{:else if active?.id === 'model'}
				<section aria-labelledby="model-heading">
					<h2 id="model-heading">{t('settings.model')}</h2>
					<p class="hint">{t('settings.model_hint')}</p>
					<button type="button" class="primary" disabled={modelState === 'pending'} onclick={testModel}>
						{t(modelState === 'pending' ? 'settings.model_testing' : 'settings.model_test')}
					</button>
					{#if modelState === 'ok'}
						<p role="status">{t('settings.model_ok')}</p>
					{:else if modelState === 'error'}
						<p class="problem" role="alert">{modelError}</p>
					{/if}
				</section>
			{:else if active?.id === 'ocr'}
				{#if settings}
					<section aria-labelledby="ocr-heading">
						<h2 id="ocr-heading">{t('settings.ocr')}</h2>
						<OcrScriptForm {settings} onsaved={(next) => (settings = next)} />
					</section>
				{/if}
			{:else if active?.id === 'search'}
				{#if settings}
					<section aria-labelledby="search-heading">
						<h2 id="search-heading">{t('settings.web_search')}</h2>
						<p class="hint">{t('settings.search_hint')}</p>
						<form class="model" onsubmit={saveSearch}>
							<label class="auto-web">
								<input type="checkbox" bind:checked={autoWebSearch} aria-describedby="auto-web-hint" />
								{t('settings.auto_web_search')}
							</label>
							<p id="auto-web-hint" class={autoWebSearch ? 'hint' : 'visually-hidden'}>
								{t('settings.auto_web_search_hint')}
							</p>
							<Choice
								legend={t('settings.search_with')}
								name="search-backend"
								options={[
									{ value: 'duckduckgo', label: t('settings.search_with.duckduckgo') },
									{ value: 'searxng', label: t('settings.search_with.searxng') }
								]}
								bind:value={backend}
							/>
							<p class="hint">{t(`settings.search.${backend}`)}</p>
							{#if backend === 'searxng'}
								<label for="searxng-url">{t('settings.searxng_url')}</label>
								<input id="searxng-url" type="url" bind:value={searxng} placeholder="http://localhost:8888" />
							{/if}
							<p><button class="primary">{t('save')}</button></p>
							{#if searchSaved}<p class="hint" role="status">{t('settings.search_saved')}</p>{/if}
							{#if searchError}<p class="problem" role="alert">{searchError}</p>{/if}
						</form>
					</section>
				{/if}
			{/if}
			{#if !settings && !error}
				<p class="hint">{t('settings.loading')}</p>
			{/if}
		</div>
	</div>
</div>

<style>
	.page {
		width: min(100% - 2.5rem, 52rem);
		margin: 0 auto;
		padding: 0 0 6rem;
	}
	nav {
		display: flex;
		gap: 1rem;
		margin-bottom: 2.5rem;
		padding: 1rem 0 0.7rem;
		border-bottom: 1px solid var(--line);
		font-size: var(--t-xs);
		font-style: italic;
	}
	nav a {
		color: var(--ink-2);
		text-decoration: none;
	}
	nav a:hover {
		color: var(--ink);
	}
	h1 {
		margin: 0 0 1.75rem;
		font-size: var(--t-display);
		font-weight: 500;
		font-variation-settings: 'opsz' 72;
		line-height: 1.08;
		letter-spacing: -0.015em;
	}
	h2 {
		margin: 0 0 0.4rem;
		font-size: var(--t-xl);
		font-style: italic;
		font-weight: 400;
		font-variation-settings: 'opsz' 48;
	}
	.panel {
		display: grid;
		grid-template-columns: 12rem minmax(0, 1fr);
		gap: 2.5rem;
		align-items: start;
	}
	.rail {
		position: sticky;
		top: 1rem;
	}
	.rail ul {
		display: flex;
		flex-direction: column;
		gap: 0.2rem;
		margin: 0.85rem 0 0;
		padding: 0;
		list-style: none;
	}
	.rail button {
		width: 100%;
		padding: 0.5rem 0.7rem;
		border: 0;
		border-radius: 8px;
		background: none;
		color: var(--ink-2);
		font-size: var(--t-s);
		text-align: start;
		cursor: pointer;
	}
	.rail button:hover {
		color: var(--ink);
	}
	.rail button.current {
		background: var(--raised);
		box-shadow: inset 0 0 0 1px var(--line);
		color: var(--ink);
	}
	.filter {
		width: 100%;
		padding: 0.45rem 0.6rem;
		border: 0;
		border-radius: 8px;
		background: var(--raised);
		box-shadow: inset 0 0 0 1px var(--edge);
		font-size: var(--t-xs);
	}
	.filter:focus {
		outline: 1px solid var(--ink);
	}
	section + section {
		margin-top: 2rem;
	}
	label {
		display: block;
		margin-bottom: 0.4rem;
		font-size: var(--t-xs);
		font-style: italic;
		color: var(--ink-2);
	}
	input {
		min-width: 0;
		padding: calc(0.5rem - var(--cap-lift)) 0.65rem calc(0.5rem + var(--cap-lift));
		border: 0;
		border-radius: 4px;
		background: var(--raised);
		box-shadow: inset 0 0 0 1px var(--edge);
	}
	input:focus {
		outline: 1px solid var(--ink);
		outline-offset: 0;
	}
	.primary {
		padding: calc(0.45rem - var(--cap-lift)) 1rem calc(0.45rem + var(--cap-lift));
		border: 1px solid var(--rubric);
		border-radius: 4px;
		background: var(--rubric);
		color: var(--on-accent);
		font-weight: 600;
		cursor: pointer;
	}
	.hint {
		margin: 0.5rem 0 0;
		font-size: var(--t-xs);
		font-style: italic;
		color: var(--ink-2);
	}
	.hint + form {
		margin-top: 1rem;
	}
	.problem {
		margin: 0.5rem 0 0;
		color: var(--danger);
	}
	.auto-web {
		display: flex;
		gap: 0.45rem;
		align-items: center;
		padding: 0.45rem 0.1rem;
		font-size: var(--t-xs);
		font-style: italic;
		color: var(--ink-2);
		white-space: nowrap;
		cursor: pointer;
	}
	.auto-web:has(:checked) {
		color: var(--ink);
	}
	@media (max-width: 719px) {
		.panel {
			grid-template-columns: 1fr;
			gap: 1.5rem;
		}
		.rail {
			position: static;
		}
		.rail ul {
			flex-direction: row;
			flex-wrap: wrap;
			gap: 0.35rem;
		}
		.rail button {
			width: auto;
		}
	}
</style>
