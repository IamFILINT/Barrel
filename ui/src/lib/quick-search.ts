import type { LibrarySearch, NotebookSummary } from './api.ts';

export type QuickResult = {
	kind: 'notebook' | 'passage' | 'note' | 'chat';
	href: string;
	title: string;
	where?: string;
	page?: number;
	snippet?: string;
};

function storageText(text: string): string {
	return text
		.normalize('NFKC')
		.toLowerCase()
		.replace(/[يى]/g, 'ی')
		.replace(/ك/g, 'ک')
		.replace(/[\u0640\u064B-\u065F\u0670]/g, '')
		.replace(/[\s\u200c\u200d]+/g, ' ')
		.trim();
}

function notebookLink(slug: string, params = new URLSearchParams()): string {
	params.set('quick', '1');
	return '/n/' + encodeURIComponent(slug) + '?' + params.toString();
}

export function quickResults(
	rawQuery: string,
	notebooks: NotebookSummary[],
	found: LibrarySearch | null
): QuickResult[] {
	const query = storageText(rawQuery);
	const titles = [...notebooks]
		.sort((a, b) => b.updated - a.updated)
		.filter((nb) => !query || storageText(nb.title).includes(query))
		.map((nb): QuickResult => ({ kind: 'notebook', href: notebookLink(nb.slug), title: nb.title }));
	if (!rawQuery.trim()) return titles.slice(0, 6);
	const results: QuickResult[] = [];
	const seen = new Set<string>();
	function add(item: QuickResult) {
		if (!seen.has(item.href)) {
			seen.add(item.href);
			results.push(item);
		}
	}
	for (const item of titles.slice(0, 4)) add(item);
	for (const hit of (found?.passages ?? []).slice(0, 6)) {
		add({
			kind: 'passage',
			href: notebookLink(hit.notebook_slug, new URLSearchParams({ source: hit.source_id, ord: String(hit.ord), q: found?.query || rawQuery.trim() })),
			title: hit.source_title,
			where: hit.notebook_title,
			page: hit.page_start ?? undefined,
			snippet: hit.snippet
		});
	}
	for (const hit of (found?.notes ?? []).slice(0, 3)) {
		add({ kind: 'note', href: notebookLink(hit.notebook_slug, new URLSearchParams({ note: hit.id })), title: hit.title, where: hit.notebook_title, snippet: hit.snippet });
	}
	for (const hit of (found?.chats ?? []).slice(0, 3)) {
		add({ kind: 'chat', href: notebookLink(hit.notebook_slug, new URLSearchParams({ c: hit.chat_id })), title: hit.question || hit.chat_title, where: hit.notebook_title, snippet: hit.snippet });
	}
	for (const nb of (found?.notebooks ?? []).slice(0, 4)) {
		add({ kind: 'notebook', href: notebookLink(nb.slug), title: nb.title });
	}
	return results.slice(0, 16);
}
