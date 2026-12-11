import type { Citation, Source } from './api.ts';

/** A page's host without the `www.` prefix. */
export function domain(url: string): string {
	try {
		return new URL(url).host.replace(/^www\./, '');
	} catch {
		return url;
	}
}

// Second-level labels under a country code, as in `bbc.co.uk`.
const UNDER_CC = new Set(['co', 'com', 'org', 'net', 'gov', 'edu', 'ac']);

/**
 * The recognizable part of a host: `en.wikipedia.org` reads better as
 * `wikipedia.org`, and `sportsbook.fanduel.com` as `fanduel.com`, while
 * `bbc.co.uk` keeps its three labels.
 */
export function siteName(url: string): string {
	const host = domain(url);
	const parts = host.split('.');
	if (parts.length <= 2) return host;
	const cc = parts.at(-1) ?? '';
	const second = parts.at(-2) ?? '';
	if (cc.length === 2 && UNDER_CC.has(second)) return parts.slice(-3).join('.');
	return parts.slice(-2).join('.');
}

/** A cited web source, numbered in the order the answer first cites it. */
export type WebRef = {
	number: number;
	host: string;
	site: string;
	href: string;
	source: Source;
};

/**
 * The web pages an answer cites, in citation order. Documents stay out: only
 * a source with an address came from the web, whether the reader added the
 * link or Barrel found it.
 */
export function webRefs(citations: Citation[], sources: Map<string, Source>): WebRef[] {
	const seen = new Set<string>();
	const refs: WebRef[] = [];
	for (const citation of citations) {
		const id = citation.source_id;
		if (!id || seen.has(id)) continue;
		const source = sources.get(id);
		if (!source?.url) continue;
		seen.add(id);
		refs.push({
			number: refs.length + 1,
			host: domain(source.url),
			site: siteName(source.url),
			href: source.url,
			source
		});
	}
	return refs;
}
