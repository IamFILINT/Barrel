import test from 'node:test';
import assert from 'node:assert/strict';
import { quickResults } from '../src/lib/quick-search.ts';

test('recent notebooks are ordered without modifying caller data', () => {
	const original = [
		{ slug: 'old', title: 'Old', updated: 1, sources: [] },
		{ slug: 'new', title: 'New', updated: 10, sources: [] }
	];
	assert.deepEqual(quickResults('', original, null).map(row => row.title), ['New', 'Old']);
	assert.equal(original[0].slug, 'old');
});

test('title matching handles common Arabic and Persian letter variants', () => {
	const books = [{ slug: 'med', title: 'پژوهش پزشکی', updated: 1, sources: [] }];
	assert.equal(quickResults('پزشكي', books, null)[0].title, books[0].title);
	assert.equal(quickResults('گوش', books, null).length, 0);
});

test('opening a passage preserves rank, source ID, highlight query and local navigation', () => {
	const q = 'فشار & Q? + #';
	const hits = { query: q, notebooks: [], notes: [], chats: [], passages: [
		{ notebook_slug: 'medical notes', notebook_title: 'Medical', source_id: 'a/b', source_title: 'Study', ord: 2, page_start: 7, snippet: 'Found' }
	] };
	const [row] = quickResults(q, [], hits);
	const url = new URL(row.href, 'http://127.0.0.1');
	assert.equal(url.pathname, '/n/medical%20notes');
	assert.deepEqual(Object.fromEntries(url.searchParams), { source: 'a/b', ord: '2', q, quick: '1' });
	assert.equal(row.page, 7);
});

test('notebooks and conversations with the same destination are not repeated', () => {
	const notebooks = [{ slug: 'a', title: 'Medical', updated: 1, sources: [] }];
	const row = { notebook_slug: 'a', notebook_title: 'Medical', chat_id: 'c', question: 'first', chat_title: 'Chat', snippet: 'text' };
	const hits = { query: 'med', notebooks: [{ slug: 'a', title: 'Medical' }], passages: [], notes: [{ notebook_slug: 'a', notebook_title: 'Medical', id: 'm', title: 'Note' }], chats: [row, { ...row, question: 'second' }] };
	const results = quickResults('med', notebooks, hits);
	assert.deepEqual(results.map(r => r.kind), ['notebook', 'note', 'chat']);
	assert.deepEqual(results.map(r => r.href), ['/n/a?quick=1', '/n/a?note=m&quick=1', '/n/a?c=c&quick=1']);
});
