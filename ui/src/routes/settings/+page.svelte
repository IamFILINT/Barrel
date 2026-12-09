<script lang="ts">
	import { onMount } from 'svelte';
	import {
		api,
		describe,
		type SearchBackend,
		type Settings
	} from '#lib/api.ts';
	import Choice from '#lib/components/Choice.svelte';
	import OcrScriptForm from '#lib/components/OcrScriptForm.svelte';

	let settings = $state<Settings | null>(null);
	let error = $state<string | null>(null);

	let backend = $state<SearchBackend>('duckduckgo');
	let searxng = $state('');
	let searchSaved = $state(false);
	let searchError = $state<string | null>(null);

	onMount(async () => {
		try {
			settings = await api.settings();
			backend = settings.search.backend;
			searxng = settings.search.searxng_url ?? '';
		} catch (e) {
			error = describe(e);
		}
	});

	const SEARCH_ABOUT: Record<SearchBackend, string> = {
		duckduckgo: 'Needs no setup. DuckDuckGo sometimes refuses automated searches; Barrel says so when it does.',
		searxng: 'A search engine you run yourself, free and private. Turn on JSON results in its settings.yml.'
	};

	async function saveSearch(event: SubmitEvent) {
		event.preventDefault();
		searchSaved = false;
		searchError = null;
		try {
			settings = await api.saveSettings({
				search: { backend, searxng_url: searxng.trim() || undefined }
			});
			searchSaved = true;
		} catch (e) {
			searchError = describe(e);
		}
	}
</script>

<svelte:head><title>Settings · Barrel</title></svelte:head>

<div class="page">
	<nav>
		<a href="/">Chat</a>
		<a href="/library">Library</a>
	</nav>
	<h1>Settings</h1>

	{#if error}
		<p class="problem" role="alert">{error}</p>
	{/if}
	{#if settings}
		<section aria-labelledby="model-heading">
			<h2 id="model-heading">Model</h2>
			<p class="hint">
				Barrel answers through its own built-in model. There is no model, provider, or API key to configure.
			</p>
		</section>

		<section aria-labelledby="ocr-heading">
			<h2 id="ocr-heading">Scanned PDFs (OCR)</h2>
			<OcrScriptForm {settings} onsaved={(next) => (settings = next)} />
		</section>

		<section aria-labelledby="search-heading">
			<h2 id="search-heading">Web search</h2>
			<p class="hint">Used by Find sources on the web, in Add sources.</p>
			<form class="model" onsubmit={saveSearch}>
				<Choice
					legend="Search with"
					name="search-backend"
					options={[
						{ value: 'duckduckgo', label: 'DuckDuckGo' },
						{ value: 'searxng', label: 'SearXNG' }
					]}
					bind:value={backend}
				/>
				<p class="hint">{SEARCH_ABOUT[backend]}</p>
				{#if backend === 'searxng'}
					<label for="searxng-url">SearXNG address</label>
					<input id="searxng-url" type="url" bind:value={searxng} placeholder="http://localhost:8888" />
				{/if}
				<p><button class="primary">Save</button></p>
				{#if searchSaved}<p class="hint" role="status">Saved.</p>{/if}
				{#if searchError}<p class="problem" role="alert">{searchError}</p>{/if}
			</form>
		</section>
	{:else if !error}
		<p class="hint">Loading settings…</p>
	{/if}
</div>

<style>
	.page {
		width: min(100% - 2.5rem, 46rem);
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
		flex: 1;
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
</style>
