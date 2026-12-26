<script lang="ts">
	import { tick } from 'svelte';
	import { page } from '$app/state';
	import { api, type LibrarySearch, type NotebookSummary } from '#lib/api.ts';
	import { t } from '#lib/i18n.svelte.ts';
	import { quickResults, type QuickResult } from '#lib/quick-search.ts';

	let dialog: HTMLDialogElement;
	let input: HTMLInputElement;
	let previous: HTMLElement | null = null;
	let restoreFocus = true;
	let opened = $state(false);
	let query = $state('');
	let found = $state<LibrarySearch | null>(null);
	let notebooks = $state<NotebookSummary[]>([]);
	let searching = $state(false);
	let loadingTitles = $state(false);
	let searchError = $state(false);
	let titlesError = $state(false);
	let active = $state(0);
	const results = $derived(quickResults(query, notebooks, found));
	const inNotebook = $derived(/^\/n\/[^/]+\/?$/.test(page.url.pathname));

	async function show() {
		if (dialog.open || document.querySelector('dialog[open]')) return;
		previous = document.activeElement instanceof HTMLElement ? document.activeElement : null;
		restoreFocus = true;
		query = '';
		active = 0;
		dialog.showModal();
		opened = true;
		await tick();
		input.focus();
	}

	function clearAfterClose() {
		opened = false;
		if (restoreFocus && previous?.isConnected) previous.focus();
		previous = null;
	}

	function shortcut(event: KeyboardEvent) {
		if (event.defaultPrevented || event.isComposing || event.repeat || event.altKey || !(event.ctrlKey || event.metaKey)) return;
		if (event.key.toLowerCase() !== 'k' || (!event.shiftKey && inNotebook)) return;
		if (document.querySelector('dialog[open]')) return;
		event.preventDefault();
		void show();
	}

	$effect(() => {
		if (!opened) return;
		const controller = new AbortController();
		loadingTitles = true;
		titlesError = false;
		api.notebooks(controller.signal)
			.then((items) => { if (!controller.signal.aborted) notebooks = items; })
			.catch(() => { if (!controller.signal.aborted) titlesError = true; })
			.finally(() => { if (!controller.signal.aborted) loadingTitles = false; });
		return () => controller.abort();
	});

	$effect(() => {
		const value = query.trim();
		const shown = opened;
		active = 0;
		found = null;
		searchError = false;
		searching = shown && [...value].length >= 2;
		if (!shown || [...value].length < 2) return;
		const controller = new AbortController();
		const timer = setTimeout(async () => {
			try {
				const response = await api.searchLibrary(value, controller.signal);
				if (!controller.signal.aborted) found = response;
			} catch {
				if (!controller.signal.aborted) searchError = true;
			} finally {
				if (!controller.signal.aborted) searching = false;
			}
		}, 220);
		return () => {
			clearTimeout(timer);
			controller.abort();
		};
	});

	function navigate(item: QuickResult) {
		restoreFocus = false;
		dialog.close();
		// Notebook views initialise their source pane from the URL on mount.
		window.location.assign(item.href);
	}

	function clickResult(event: MouseEvent, item: QuickResult) {
		if (event.ctrlKey || event.metaKey || event.altKey || event.shiftKey) return;
		event.preventDefault();
		navigate(item);
	}

	function navigateKeys(event: KeyboardEvent) {
		if (!results.length || event.isComposing) return;
		if (event.key === 'Enter') {
			event.preventDefault();
			const item = results[Math.min(active, results.length - 1)];
			if (item) navigate(item);
		} else if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
			event.preventDefault();
			active = (active + (event.key === 'ArrowDown' ? 1 : -1) + results.length) % results.length;
			dialog.querySelector('#quick-result-' + active)?.scrollIntoView({ block: 'nearest' });
		}
	}
</script>

<svelte:window onkeydown={shortcut} />

<div class="quick-toolbar">
	<button class="launcher" type="button" aria-haspopup="dialog" aria-keyshortcuts={inNotebook ? 'Control+Shift+K Meta+Shift+K' : 'Control+K Meta+K'} onclick={show}>
		<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><circle cx="10.5" cy="10.5" r="6.5"/><path d="m16 16 4 4"/></svg>
		<span>{t('quick.title')}</span><kbd dir="ltr">{inNotebook ? 'Ctrl+Shift+K' : 'Ctrl+K'}</kbd>
	</button>
</div>

<dialog bind:this={dialog} onclose={clearAfterClose} aria-labelledby="quick-title" aria-describedby="quick-privacy">
	<header>
		<h2 id="quick-title">{t('quick.title')}</h2>
		<button class="close" type="button" aria-label={t('close')} onclick={() => dialog.close()}>×</button>
	</header>
	<p id="quick-privacy" class="muted">{t('quick.local')}</p>
	<label class="visually-hidden" for="quick-input">{t('quick.label')}</label>
	<input id="quick-input" type="search" bind:this={input} bind:value={query} maxlength="200" autocomplete="off" placeholder={t('quick.placeholder')} role="combobox" aria-controls="quick-results" aria-expanded={results.length > 0} aria-autocomplete="list" aria-activedescendant={results.length ? 'quick-result-' + Math.min(active, results.length - 1) : undefined} onkeydown={navigateKeys} />
	{#if searchError}<p class="notice" role="alert">{t('quick.unavailable')}</p>{/if}
	{#if !query.trim() && loadingTitles}
		<p class="notice" role="status">{t('quick.searching')}</p>
	{:else if !query.trim() && titlesError && !results.length}
		<p class="notice" role="alert">{t('quick.list_unavailable')}</p>
	{:else if searching}
		<p class="notice" role="status">{t('quick.searching')}</p>
	{:else if query.trim() && [...query.trim()].length < 2}
		<p class="notice" role="status">{t('quick.more_text')}</p>
	{:else if !results.length && !searchError}
		<p class="notice" role="status">{t(query.trim() ? 'quick.empty' : 'quick.no_notebooks')}</p>
	{:else if !query.trim() && results.length}
		<p class="notice">{t('quick.recent')}</p>
	{/if}
	<ul id="quick-results" role="listbox" aria-label={t('quick.title')}>
		{#each results as item, index (item.href)}
			<li role="presentation">
				<a id={'quick-result-' + index} role="option" aria-selected={Math.min(active, results.length - 1) === index} tabindex="-1" href={item.href} onclick={(event) => clickResult(event, item)}>
					<span class="kind">{t('quick.' + item.kind)}</span>
					<strong dir="auto">{item.title || t('quick.untitled')}</strong>
					{#if item.where || item.page}
						<small>{item.where}{item.page ? ' · ' + t('quick.page', { page: item.page }) : ''}</small>
					{/if}
					{#if item.snippet}<span class="snippet" dir="auto">{item.snippet}</span>{/if}
				</a>
			</li>
		{/each}
	</ul>
	<footer>{t('quick.keys')}</footer>
</dialog>

<style>
	.quick-toolbar { display:flex; justify-content:flex-end; padding:0.65rem 1rem 0; }
	button.launcher { display:inline-flex; align-items:center; gap:0.55rem; background:var(--raised); color:var(--ink); border:1px solid var(--line); border-radius:0.75rem; padding:0.45rem 0.65rem; cursor:pointer; font:inherit; }
	svg { width:1rem; height:1rem; }
	kbd, small, footer, .muted, .notice { color:var(--ink-2); font-size:var(--t-s); }
	kbd { border:1px solid var(--line); padding:0.05rem 0.3rem; border-radius:0.3rem; }
	dialog { width:min(38rem, calc(100vw - 1.5rem)); max-height: min(80dvh, 42rem); margin-block: min(11vh, 5rem) auto; border:1px solid var(--line); border-radius:1rem; background:var(--raised); color:var(--ink); box-sizing:border-box; padding:1rem; box-shadow:0 12px 64px var(--scrim); }
	dialog::backdrop { background:#15192788; }
	header { display:flex; align-items:center; justify-content:space-between; gap:0.5rem; }
	h2 { margin:0; font-size:var(--t-l); }
	.close { font:inherit; color:inherit; background:none; border:0; padding:0.25rem 0.55rem; cursor:pointer; }
	.muted { margin:0.3rem 0 0.85rem; }
	input { width:100%; box-sizing:border-box; padding:0.6rem; border:1px solid var(--line); border-radius:0.45rem; color:var(--ink); background:var(--page); }
	ul { list-style:none; margin:0.55rem 0; padding:0; max-height:45dvh; overflow:auto; }
	a { display:block; padding:0.5rem 0.6rem; border:1px solid transparent; border-radius:0.45rem; color:inherit; text-decoration:none; overflow-wrap:anywhere; }
	a:hover, a[aria-selected="true"] { background:var(--sunken); border-color:var(--line); }
	.kind { margin-inline-end:0.5rem; color:var(--rubric); font-size:var(--t-xs); }
	small, .snippet { display:block; }
	.snippet { color:var(--ink-2); font-size:var(--t-s); }
	footer { border-top:1px solid var(--line); padding-top:0.5rem; }
	@media (max-width: 600px) { kbd { display:none; } .quick-toolbar { padding-inline-end:0.65rem; } }
</style>
