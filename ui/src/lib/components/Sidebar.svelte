<script lang="ts">
	import { page } from '$app/state';
	import { goto } from '$app/navigation';
	import { onMount, tick } from 'svelte';
	import { t } from '#lib/i18n.svelte.ts';
	import { api } from '#lib/api.ts';
	import type { NotebookSummary } from '#lib/api.ts';
	import ThemeSwitch from './ThemeSwitch.svelte';
	import LanguageSwitch from './LanguageSwitch.svelte';

	interface NavItem {
		href: string;
		label: string;
		icon: string;
		badge?: number;
	}

	const primaryNav: NavItem[] = $derived([
		{ href: '/', label: t('nav.new_search'), icon: 'search' },
		{ href: '/library', label: t('nav.library'), icon: 'library' },
	]);

	const secondaryNav: NavItem[] = $derived([
		{ href: '/settings', label: t('nav.settings'), icon: 'settings' },
	]);

	let isOpen = $state(false);
	let isMobile = $state(false);
	let menuButton: HTMLButtonElement | undefined = $state();
	let closeButton: HTMLButtonElement | undefined = $state();
	let recentNotebooks = $state<NotebookSummary[]>([]);
	let recentLoading = $state(false);

	onMount(async () => {
		recentLoading = true;
		try {
			recentNotebooks = (await api.notebooks()).slice(0, 6);
		} catch {
			recentNotebooks = [];
		}
		recentLoading = false;
	});

	function checkMobile() {
		isMobile = window.innerWidth < 1024;
		if (!isMobile) isOpen = false;
	}

	$effect(() => {
		checkMobile();
		window.addEventListener('resize', checkMobile);
		return () => window.removeEventListener('resize', checkMobile);
	});

	async function openMenu() {
		isOpen = true;
		await tick();
		closeButton?.focus();
	}

	async function close() {
		if (!isMobile || !isOpen) return;
		isOpen = false;
		await tick();
		menuButton?.focus();
	}

	function go(href: string) {
		goto(href);
		close();
	}

	const currentPath = $derived(page.url.pathname);
	const currentSearch = $derived(page.url.search);

	function isActive(item: NavItem): boolean {
		if (item.href === '/') {
			return currentPath === '/' && !currentSearch;
		}
		return currentPath.startsWith(item.href);
	}

	// SVG icons
	const icons: Record<string, string> = {
		search: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><circle cx="11" cy="11" r="8"/><path d="m21 21-4.3-4.3"/></svg>',
		library: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M4 19.5A2.5 2.5 0 0 1 6.5 17H20"/><path d="M6.5 2H20v20H6.5A2.5 2.5 0 0 1 4 19.5v-15A2.5 2.5 0 0 1 6.5 2z"/></svg>',
		history: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M3 12a9 9 0 1 0 9-9 9.75 9.75 0 0 0-6.74 2.74L3 8"/><path d="M3 3v5h5"/></svg>',
		folder: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M20 20a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.69-.9L9.6 3.9A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2Z"/></svg>',
		settings: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><circle cx="12" cy="12" r="3"/><path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 0 1 0 2.83 2 2 0 0 1-2.83 0l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 0 1-2 2 2 2 0 0 1-2-2v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 0 1-2.83 0 2 2 0 0 1 0-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 0 1-2-2 2 2 0 0 1 2-2h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 0 1 0-2.83 2 2 0 0 1 2.83 0l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 0 1 2-2 2 2 0 0 1 2 2v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 0 1 2.83 0 2 2 0 0 1 0 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9a1.65 1.65 0 0 0 1.51 1H21a2 2 0 0 1 2 2 2 2 0 0 1-2 2h-.09a1.65 1.65 0 0 0-1.51 1z"/></svg>',
		menu: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><line x1="3" y1="12" x2="21" y2="12"/><line x1="3" y1="6" x2="21" y2="6"/><line x1="3" y1="18" x2="21" y2="18"/></svg>',
		close: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><line x1="18" y1="6" x2="6" y2="18"/><line x1="6" y1="6" x2="18" y2="18"/></svg>',
		logo: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M12 2L2 7l10 5 10-5-10-5z"/><path d="M2 17l10 5 10-5"/><path d="M2 12l10 5 10-5"/></svg>',
	};
</script>

<svelte:window onkeydown={(event) => { if (isOpen && event.key === 'Escape') void close(); }} />

{#if isMobile}
	<button class="mobile-menu-btn" bind:this={menuButton} onclick={openMenu} aria-label={t('sidebar.open_menu')} aria-expanded={isOpen} aria-controls="sidebar">
		{@html icons.menu}
	</button>
{/if}

<div class="sidebar" class:open={isOpen} class:mobile={isMobile} inert={isMobile && !isOpen}>
	<aside class="sidebar-panel" id="sidebar" role="navigation" aria-label={t('sidebar.main_navigation')}>
		<!-- Logo / Brand -->
		<div class="sidebar-header">
			<a href="/" class="brand" onclick={close} title={t('app.name')}>
				<span class="brand-mark" aria-hidden="true">{@html icons.logo}</span>
				<span class="brand-text">{t('app.name')}</span>
			</a>
			{#if isMobile}
				<button class="close-btn" bind:this={closeButton} onclick={close} aria-label={t('sidebar.close_menu')}>
					{@html icons.close}
				</button>
			{/if}
		</div>

		<!-- Primary Navigation -->
		<nav class="nav-section" aria-label={t('app.primary_nav')}>
			<ul class="nav-list" role="list">
				{#each primaryNav as item}
					<li>
						<button
							class="nav-item" class:active={isActive(item)}
							onclick={() => go(item.href)}
							aria-current={isActive(item) ? 'page' : undefined}
						>
							<span class="nav-icon" aria-hidden="true">{@html icons[item.icon]}</span>
							<span class="nav-label">{item.label}</span>
							{#if item.badge && item.badge > 0}
								<span class="nav-badge">{item.badge}</span>
							{/if}
						</button>
					</li>
				{/each}
			</ul>
		</nav>

		<!-- Divider -->
		<hr class="nav-divider" aria-hidden="true" />

		<!-- Secondary Navigation -->
		<nav class="nav-section" aria-label={t('app.secondary_nav')}>
			<ul class="nav-list" role="list">
				{#each secondaryNav as item}
					<li>
						<button
							class="nav-item" class:active={isActive(item)}
							onclick={() => go(item.href)}
							aria-current={isActive(item) ? 'page' : undefined}
						>
							<span class="nav-icon" aria-hidden="true">{@html icons[item.icon]}</span>
							<span class="nav-label">{item.label}</span>
							{#if item.badge && item.badge > 0}
								<span class="nav-badge">{item.badge}</span>
							{/if}
						</button>
					</li>
				{/each}
			</ul>
		</nav>

		<!-- Recent notebooks -->
		{#if recentNotebooks.length}
			<hr class="nav-divider" aria-hidden="true" />
			<h3 class="recent-title-heading">{t('sidebar.recent_notebooks')}</h3>
			<ul class="recent-list" role="list">
				{#each recentNotebooks as nb (nb.slug)}
					<li>
						<button
							class="recent-item"
							onclick={() => go(`/n/${encodeURIComponent(nb.slug)}`)}
						>
							<span class="recent-icon" aria-hidden="true">{@html icons.folder}</span>
							<span class="recent-label">{nb.title}</span>
							<span class="recent-count">{nb.sources.length === 1 ? t('library.source_one', { count: 1 }) : t('library.source_count', { count: nb.sources.length })}</span>
						</button>
					</li>
				{/each}
			</ul>
		{:else if recentLoading}
			<p class="recent-empty">{t('sidebar.loading')}</p>
		{/if}

		<!-- Bottom: Theme & Language -->
		<div class="sidebar-footer">
			<div class="footer-controls">
				<ThemeSwitch />
				<LanguageSwitch />
			</div>
			<p class="version" aria-hidden="true">v0.3.2</p>
		</div>
	</aside>
	</div>

	{#if isMobile && isOpen}
		<div class="overlay" onclick={close} aria-hidden="true"></div>
	{/if}

<style>
	.sidebar {
		display: flex;
		flex-shrink: 0;
	}

	/* Desktop: always visible column */
	.sidebar:not(.mobile) {
		width: 260px;
	}

	/* Mobile: slide-in drawer above the page */
	.sidebar.mobile {
		position: fixed;
		inset-block: 0;
		inset-inline-start: 0;
		z-index: 100;
		width: 280px;
		max-width: 85vw;
		transform: translateX(-100%);
		transition: transform 0.25s ease;
	}
	.sidebar.mobile.open {
		transform: none;
	}
	/* Persian runs right-to-left: the drawer slides in from the right edge. */
	:global([dir='rtl']) .sidebar.mobile {
		transform: translateX(100%);
	}
	:global([dir='rtl']) .sidebar.mobile.open {
		transform: none;
	}

	.overlay {
		position: fixed;
		inset: 0;
		z-index: 95;
		background: rgba(0, 0, 0, 0.4);
	}
	.sidebar.mobile .sidebar-panel {
		position: relative;
		z-index: 2;
	}

	.sidebar-panel {
		width: 100%;
		height: 100%;
		display: flex;
		flex-direction: column;
		background: var(--page);
		border-inline-end: 1px solid var(--line);
		padding: 1rem 0.75rem;
		overflow-y: auto;
	}

	.sidebar-header {
		display: flex;
		align-items: center;
		justify-content: space-between;
		padding: 0.5rem 0.75rem 1rem;
		margin-bottom: 0.5rem;
		border-bottom: 1px solid var(--line);
	}

	.brand {
		display: flex;
		align-items: center;
		gap: 0.6rem;
		text-decoration: none;
		color: var(--ink);
		padding: 0.25rem 0;
	}

	.brand-mark {
		width: 28px;
		height: 28px;
		display: flex;
		align-items: center;
		justify-content: center;
		color: var(--rubric);
	}

	.brand-text {
		font-family: var(--serif);
		font-size: var(--t-xl);
		font-weight: 500;
		font-variation-settings: 'opsz' 24;
		line-height: 1;
	}

	.close-btn {
		display: none;
		width: 36px;
		height: 36px;
		border: none;
		background: transparent;
		color: var(--ink-2);
		cursor: pointer;
		border-radius: 8px;
	}
	.close-btn:hover {
		background: var(--sunken);
		color: var(--ink);
	}
	.sidebar.mobile .close-btn {
		display: flex;
		align-items: center;
		justify-content: center;
	}

	.nav-section {
		flex: 1;
		overflow-y: auto;
	}

	.nav-list {
		list-style: none;
		margin: 0;
		padding: 0;
		display: flex;
		flex-direction: column;
		gap: 0.25rem;
	}

	.nav-item {
		display: flex;
		align-items: center;
		gap: 0.75rem;
		width: 100%;
		padding: 0.65rem 0.75rem;
		border: none;
		background: transparent;
		color: var(--ink-2);
		font: inherit;
		font-size: var(--t-m);
		text-align: start;
		border-radius: 8px;
		cursor: pointer;
		transition: background 0.15s, color 0.15s;
	}
	.nav-item:hover {
		background: var(--sunken);
		color: var(--ink);
	}
	.nav-item.active {
		background: var(--sunken);
		color: var(--rubric);
		font-weight: 500;
	}
	.nav-item:focus-visible {
		outline: 2px solid var(--rubric);
		outline-offset: 2px;
	}

	.nav-icon {
		flex: 0 0 22px;
		width: 22px;
		height: 22px;
		display: flex;
		align-items: center;
		justify-content: center;
	}

	.nav-label {
		flex: 1;
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
	}

	.nav-badge {
		flex: 0 0 auto;
		min-width: 18px;
		height: 18px;
		padding: 0 6px;
		border-radius: 999px;
		background: var(--rubric);
		color: var(--on-accent);
		font-size: var(--t-xs);
		font-weight: 600;
		display: flex;
		align-items: center;
		justify-content: center;
	}

	.nav-divider {
		margin: 1rem 0.5rem;
		border: none;
		border-top: 1px solid var(--line);
	}

	.recent-title-heading {
		margin: 0.85rem 0.75rem 0.4rem;
		font-size: var(--t-xs);
		color: var(--ink-2);
		font-weight: 600;
		text-transform: uppercase;
		letter-spacing: 0.05em;
	}

	.recent-list {
		list-style: none;
		margin: 0;
		padding: 0;
		display: flex;
		flex-direction: column;
		gap: 0.25rem;
	}

	.recent-item {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		width: 100%;
		padding: 0.5rem 0.75rem;
		border: 0;
		background: transparent;
		color: var(--ink-2);
		font: inherit;
		font-size: var(--t-s);
		text-align: start;
		border-radius: 8px;
		cursor: pointer;
		transition: background 0.15s, color 0.15s;
	}
	.recent-item:hover {
		background: var(--sunken);
		color: var(--ink);
	}
	.recent-item:focus-visible {
		outline: 2px solid var(--rubric);
		outline-offset: 2px;
	}
	.recent-icon {
		flex: 0 0 22px;
		width: 22px;
		height: 22px;
		display: flex;
		align-items: center;
		justify-content: center;
		color: var(--ink-2);
	}
	.recent-label {
		flex: 1;
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
		color: var(--ink);
		font-weight: 500;
	}
	.recent-count {
		flex: 0 0 auto;
		font-size: var(--t-xs);
		color: var(--ink-2);
		white-space: nowrap;
	}

	.recent-empty {
		margin: 0.75rem;
		font-size: var(--t-xs);
		color: var(--ink-2);
		font-style: italic;
	}

	.sidebar-footer {
		margin-top: auto;
		padding-top: 1rem;
		border-top: 1px solid var(--line);
		display: flex;
		flex-direction: column;
		gap: 1rem;
		align-items: center;
	}

	.footer-controls {
		display: flex;
		gap: 0.5rem;
	}

	.version {
		margin: 0;
		font-size: var(--t-xs);
		color: var(--ink-2);
		opacity: 0.6;
	}

	/* Mobile menu button, fixed to the top corner of the viewport. */
	.mobile-menu-btn {
		position: fixed;
		top: 0.4rem;
		inset-inline-start: 0.5rem;
		z-index: 90;
		width: 40px;
		height: 40px;
		border: none;
		background: transparent;
		color: var(--ink);
		cursor: pointer;
		border-radius: 8px;
		display: flex;
		align-items: center;
		justify-content: center;
	}
	.mobile-menu-btn:hover {
		background: var(--sunken);
	}
	.mobile-menu-btn :global(svg) {
		width: 24px;
		height: 24px;
	}
</style>
