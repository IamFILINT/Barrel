<script lang="ts">
	// The optical-size builds: large sizes get the high-contrast display cut.
	import '@fontsource-variable/literata/opsz.css';
	import '@fontsource-variable/literata/opsz-italic.css';
	import '../app.css';
	import { onMount } from 'svelte';
	import { replaceState } from '$app/navigation';
	import { SIGN_IN_EVENT, signInNeeded, takeTokenFromUrl } from '#lib/api.ts';
	import SignIn from '#lib/components/SignIn.svelte';
	import Sidebar from '#lib/components/Sidebar.svelte';
	import LibraryQuickSearch from '#lib/components/LibraryQuickSearch.svelte';
	import { dir, lang } from '#lib/i18n.svelte.ts';

	let { children } = $props();
	let signingIn = $state(false);

	$effect(() => {
		document.documentElement.lang = lang.value;
		document.documentElement.dir = dir();
	});

	// Runs before any page loads data, so the first request already carries the token.
	const cleanUrl = takeTokenFromUrl(new URL(location.href));
	onMount(() => {
		if (cleanUrl) replaceState(cleanUrl, {});
		// Opening the server's link in a tab that already shows Barrel only
		// changes the hash, so pick the token up here and reload with it.
		const tokenFromHash = () => {
			const clean = takeTokenFromUrl(new URL(location.href));
			if (clean) location.replace(clean);
		};
		addEventListener('hashchange', tokenFromHash);
		const askForPassword = () => (signingIn = true);
		if (signInNeeded()) askForPassword();
		addEventListener(SIGN_IN_EVENT, askForPassword);
		// Links that open outside the app go to Android's browser in the phone app.
		const android = window.BarrelAndroid;
		const openOutside = (event: MouseEvent) => {
			const link = (event.target as Element).closest?.('a[target="_blank"]');
			if (!android || !(link instanceof HTMLAnchorElement)) return;
			event.preventDefault();
			android.openLink(link.href);
		};
		addEventListener('click', openOutside);
		return () => {
			removeEventListener('hashchange', tokenFromHash);
			removeEventListener(SIGN_IN_EVENT, askForPassword);
			removeEventListener('click', openOutside);
		};
	});</script>

{#if signingIn}
	<SignIn />
{:else}
	<div class="app-shell">
		<!-- Sidebar -->
		<Sidebar />

		<!-- Main content area -->
		<div class="main-area">
			<LibraryQuickSearch />
			<!-- Workspace -->
			<main class="workspace">
				<div class="workspace-inner">
					{@render children()}
				</div>
			</main>
		</div>
	</div>
{/if}

<style>
	.app-shell {
		min-height: 100vh;
		display: flex;
		background: var(--page);
	}

	/* Sidebar takes fixed width on desktop */
	.app-shell :global(.sidebar:not(.mobile)) {
		position: sticky;
		top: 0;
		height: 100vh;
	}

	.main-area {
		flex: 1;
		min-width: 0;
		display: flex;
		flex-direction: column;
	}

	.workspace {
		flex: 1;
		display: flex;
		overflow: hidden;
	}

	.workspace-inner {
		flex: 1;
		min-width: 0;
		overflow: auto;
		padding: 1.5rem;
		max-width: 1200px;
		margin: 0 auto;
		width: 100%;
		box-sizing: border-box;
	}

	/* Responsive: tablet */
	@media (max-width: 1023px) {
	.workspace-inner {
		padding: 1rem;
	}
	}

	/* Responsive: mobile */
	@media (max-width: 719px) {
	.workspace-inner {
		padding: 0.75rem;
		padding-bottom: 5rem; /* Space for composer dock */
	}
	}
</style>