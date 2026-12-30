// A fixture for browser UI regressions; it does not start Rust or contact a model.
import { createServer } from 'node:http';
import { readFile } from 'node:fs/promises';
import { extname, resolve, sep } from 'node:path';

const root = resolve('build');
const title = 'پژوهش پزشکی';
const summaries = [{ slug: 'medical', title, updated: 1700000000, sources: [{ letter: 'A', color: 0 }] }];
const source = { id: 'a1b2', title: 'Medical notes', kind: 'text', letter: 'A', color: 0, url: null, pages: 10, chunks: 4, error: null, excluded: false };
const initial = { slug: 'medical', title, chat: { goal: 'default', length: 'shorter' }, sources: [source] };
const hit = {
	label: 'A4', source_id: source.id, source_title: source.title, letter: 'A',
	ord: 3, page_start: 7, section: 'Basics', snippet: 'Electrocardiography detects rhythms.',
	score: 1, notebook_slug: initial.slug, notebook_title: title
};
const mime = { '.html': 'text/html', '.js': 'text/javascript', '.mjs': 'text/javascript', '.css': 'text/css', '.svg': 'image/svg+xml', '.woff2': 'font/woff2', '.json': 'application/json' };

createServer(async (req, res) => {
	const url = new URL(req.url, 'http://127.0.0.1');
	const path = url.pathname;
	const json = (body, status = 200) => res.writeHead(status, { 'Content-Type': 'application/json' }).end(JSON.stringify(body));
	if (path === '/api/notebooks') return json(summaries);
	if (path === '/api/notebooks/medical') return json(initial);
	if (path === '/api/notebooks/medical/guide' && req.method === 'GET') return json({ guide: null, fresh: false });
	if (path === '/api/notebooks/medical/guide') return json({ error: 'Do not generate a guide during a search jump.' }, 500);
	if (path === '/api/notebooks/medical/sources/a1b2/passages/3') {
		return json({ section: hit.section, page_start: 7, page_end: 7, text: hit.snippet, before: null, after: null, figures: [] });
	}
	if (path === '/api/search') {
		const q = url.searchParams.get('q') ?? '';
		if (q === 'server error') return json({ error: 'Fixture failure' }, 503);
		if (q === 'slow search') await new Promise((r) => setTimeout(r, 650));
		return json({
			query: q, notebooks: [], notes: [], chats: [],
			passages: q === 'slow search' ? [{ ...hit, source_title: 'Stale result' }] : /electro/i.test(q) ? [hit] : []
		});
	}
	if (path === '/api/settings') return json({ search: { backend: 'duckduckgo', auto_web_search: false } });
	if (path.startsWith('/api/')) return json([]);

	const file = resolve(root, '.' + (extname(path) ? path : '/200.html'));
	if (!file.startsWith(root + sep)) return res.writeHead(404).end();
	try {
		const content = await readFile(file);
		res.writeHead(200, { 'Content-Type': mime[extname(file)] || 'application/octet-stream' }).end(content);
	} catch { res.writeHead(404).end(); }
}).listen(Number(process.env.QUICK_SEARCH_PORT ?? 7874), '127.0.0.1');
