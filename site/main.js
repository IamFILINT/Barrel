// Barrel's site: theme, the intro replay, the latest release, scroll reveals.
(() => {
	const root = document.documentElement;
	const THEME_KEY = 'barrel-site-theme';

	// ---- Theme: Auto / Light / Dark, the same three choices as the app ----
	const radios = Array.from(document.querySelectorAll('input[name="site-theme"]'));

	function applyTheme(choice, persist) {
		if (choice === 'light' || choice === 'dark') root.dataset.theme = choice;
		else delete root.dataset.theme;
		if (persist) {
			try {
				if (choice === 'system') localStorage.removeItem(THEME_KEY);
				else localStorage.setItem(THEME_KEY, choice);
			} catch {
				// Storage blocked; the choice lasts until reload.
			}
		}
		for (const radio of radios) {
			radio.checked = radio.value === choice;
			radio.closest('label')?.classList.toggle('on', radio.value === choice);
		}
	}

	if (radios.length) {
		let saved = 'system';
		try {
			const value = localStorage.getItem(THEME_KEY);
			if (value === 'light' || value === 'dark') saved = value;
		} catch {}
		applyTheme(saved, false);
		for (const radio of radios) {
			radio.addEventListener('change', () => {
				if (radio.checked) applyTheme(radio.value, true);
			});
		}
	}

	// ---- Intro: the barrel heats, settles into the logo, then the text ----
	const hero = document.querySelector('.hero');
	const still = matchMedia('(prefers-reduced-motion: reduce)');
	if (hero && still.matches) hero.classList.remove('is-playing');

	document.querySelector('.replay')?.addEventListener('click', () => {
		if (!hero || still.matches) return;
		hero.classList.remove('is-playing');
		void hero.offsetWidth;
		hero.classList.add('is-playing');
	});

	// ---- Latest release, fetched once and written into the page ----
	const REPO = 'IamFILINT/Barrel';
	const FALLBACK_VERSION = '0.3.1';

	function megabytes(bytes) {
		return bytes ? `${(bytes / 1048576).toFixed(1)} MB` : '—';
	}

	function fillRelease(version, apk, sums, published) {
		const apkUrl =
			apk?.browser_download_url ||
			`https://github.com/${REPO}/releases/download/v${version}/barrel-${version}-android-arm64-v8a.apk`;
		const sumsUrl =
			sums?.browser_download_url || `https://github.com/${REPO}/releases/download/v${version}/SHA256SUMS`;
		const label = `v${version}`;
		for (const el of document.querySelectorAll('[data-version]')) el.textContent = label;
		for (const el of document.querySelectorAll('[data-download-apk]')) el.href = apkUrl;
		for (const el of document.querySelectorAll('[data-download-sums]')) el.href = sumsUrl;
		const file = document.querySelector('[data-file]');
		if (file) file.textContent = apk?.name || `barrel-${version}-android-arm64-v8a.apk`;
		const size = document.querySelector('[data-size]');
		if (size) size.textContent = apk ? ` · ${megabytes(apk.size)}` : '';
		const date = document.querySelector('[data-date]');
		if (date) {
			date.textContent = published
				? new Date(published).toLocaleDateString(undefined, { year: 'numeric', month: 'short', day: 'numeric' })
				: '—';
		}
		document.querySelector('[data-release]')?.removeAttribute('aria-busy');
	}

	async function loadRelease() {
		try {
			const res = await fetch(`https://api.github.com/repos/${REPO}/releases/latest`, {
				headers: { Accept: 'application/vnd.github+json' }
			});
			if (!res.ok) throw new Error(String(res.status));
			const release = await res.json();
			const tag = String(release.tag_name || `v${FALLBACK_VERSION}`);
			const version = tag.replace(/^v/, '');
			const assets = Array.isArray(release.assets) ? release.assets : [];
			const apk =
				assets.find((a) => a.name === `barrel-${version}-android-arm64-v8a.apk`) ||
				assets.find((a) => /\.apk$/i.test(a.name));
			const sums = assets.find((a) => a.name === 'SHA256SUMS');
			fillRelease(version, apk, sums, release.published_at);
		} catch {
			// Offline or rate-limited: keep the static fallback, but still wire links.
			fillRelease(FALLBACK_VERSION, null, null, null);
		}
	}

	if ('IntersectionObserver' in window) void loadRelease();
	else fillRelease(FALLBACK_VERSION, null, null, null);

	// ---- Reveal sections as they come into view ----
	if ('IntersectionObserver' in window && !still.matches) {
		const seen = new IntersectionObserver(
			(entries, observer) => {
				for (const entry of entries) {
					if (!entry.isIntersecting) continue;
					entry.target.classList.add('in');
					observer.unobserve(entry.target);
				}
			},
			{ rootMargin: '0px 0px -8% 0px', threshold: 0.1 }
		);
		for (const el of document.querySelectorAll('.reveal-up')) seen.observe(el);
	} else {
		for (const el of document.querySelectorAll('.reveal-up')) el.classList.add('in');
	}
})();
