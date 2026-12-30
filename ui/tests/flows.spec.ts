// Browser tests of the flows that need no real model: search, export, and how
// the page copes when a request goes wrong. The app's built-in endpoint is
// pointed at the stand-in server in model-server.mjs. Run them with
// `npm run test:flows`; they need no API key.

import { readFile } from 'node:fs/promises';
import { expect, test, type APIRequestContext, type Page } from '@playwright/test';
import { MODEL_SERVER, TOKEN } from './flows-env.ts';

const auth = { Authorization: `Bearer ${TOKEN}` };

const BOWERS =
	'The satin bowerbird decorates its bower with ultramarine bottle caps, feathers and berries. Females inspect several bowers before they choose a mate.';
const PEACE =
	'The Peace of Westphalia was signed in 1648 in Münster and Osnabrück. It ended the Thirty Years War in the Holy Roman Empire.';

// Every test starts from the same settings. The stand-in takes the built-in
// endpoint's place before the server starts, so nothing here can reach a real
// provider, whatever keys this machine has. Web-specific cases use fixtures;
// ordinary notebook questions should not depend on DuckDuckGo uptime.
test.beforeEach(async ({ request }) => {
	const saved = await request.put('/api/settings', {
		headers: auth,
		data: { thinking: 'default', search: { backend: 'duckduckgo', auto_web_search: false } }
	});
	expect(saved.ok()).toBeTruthy();
	await request.delete(`${MODEL_SERVER}/asked`);
});

/** Makes a notebook with two short sources, and any more given, and returns its slug. */
async function notebook(request: APIRequestContext, name: string, more: Record<string, string> = {}): Promise<string> {
	const made = await (await request.post('/api/notebooks', { headers: auth, data: { title: `${name} ${Date.now()}` } })).json();
	for (const [title, text] of Object.entries({ Bowerbirds: BOWERS, Westphalia: PEACE, ...more })) {
		const added = await request.post(`/api/notebooks/${made.slug}/sources/text`, { headers: auth, data: { title, text } });
		expect(added.ok()).toBeTruthy();
	}
	return made.slug;
}

async function open(page: Page, slug: string) {
	await page.goto(`/n/${slug}#token=${TOKEN}`);
	await expect(page.getByLabel('Question')).toBeVisible();
}

async function ask(page: Page, question: string) {
	await page.getByLabel('Question').fill(question);
	await page.getByLabel('Question').press('Enter');
	await expect(page.locator('.mark:not(.unverified)').first()).toBeVisible();
	await expect(page.locator('[aria-busy=true]')).toHaveCount(0);
}

test('a read tool proposal shows its result in the chat', async ({ page, request }) => {
	await open(page, await notebook(request, 'Tool card'));
	await ask(page, 'list my study sets');
	const card = page.locator('.tool-card').first();
	await expect(card).toContainText('list_study_sets');
	await expect(card.locator('.result')).toBeVisible();
});

test('a read list sources tool shows the notebook sources', async ({ page, request }) => {
	const slug = await notebook(request, 'Tool list sources');
	await open(page, slug);
	await ask(page, 'list my sources');
	const card = page.locator('.tool-card').first();
	await expect(card).toContainText('list_notebook_sources');
	await expect(card.locator('.result')).toContainText('source(s) found');
});

test('a read list notes tool shows the notebook notes', async ({ page, request }) => {
	const slug = await notebook(request, 'Tool list notes');
	await request.post(`/api/notebooks/${slug}/notes`, {
		headers: auth,
		data: { title: 'Westphalia note', body: 'The Peace of Westphalia was signed in 1648.' }
	});
	await open(page, slug);
	await ask(page, 'list my notes');
	const card = page.locator('.tool-card').first();
	await expect(card).toContainText('list_notes');
	await expect(card.locator('.result')).toContainText('note(s) found');
});

test('a read source search tool shows its result in the chat', async ({ page, request }) => {
	await open(page, await notebook(request, 'Tool source search'));
	await ask(page, 'find passages about ultramarine');
	const card = page.locator('.tool-card').first();
	await expect(card).toContainText('search_notebook_sources');
	await expect(card.locator('.result')).toContainText('passage(s) found');
});

test('a read notes search tool finds a saved note', async ({ page, request }) => {
	const slug = await notebook(request, 'Tool notes search');
	await request.post(`/api/notebooks/${slug}/notes`, {
		headers: auth,
		data: { title: 'Westphalia note', body: 'The Peace of Westphalia was signed in 1648.' }
	});
	await open(page, slug);
	await ask(page, 'search notes for Westphalia');
	const card = page.locator('.tool-card').first();
	await expect(card).toContainText('search_notes');
	await expect(card.locator('.result')).toContainText('note(s) matched');
});

test('a read conversation search tool finds an earlier turn', async ({ page, request }) => {
	await open(page, await notebook(request, 'Tool chats search'));
	await ask(page, 'what do bowerbirds collect?');
	await ask(page, 'search conversations for bowerbirds');
	const card = page.locator('.tool-card').first();
	await expect(card).toContainText('search_conversations');
	await expect(card.locator('.result')).toContainText('conversation(s) matched');
});

test('a read get source tool loads a saved source', async ({ page, request }) => {
	const slug = await notebook(request, 'Tool get source');
	const book = await (await request.get(`/api/notebooks/${slug}`, { headers: auth })).json();
	const source = book.sources[0];
	await open(page, slug);
	await ask(page, `get source ${source.id}`);
	const card = page.locator('.tool-card').first();
	await expect(card).toContainText('get_notebook_source');
	await expect(card.locator('.result')).toContainText('loaded source');
});

test('a read get note tool loads a saved note', async ({ page, request }) => {
	const slug = await notebook(request, 'Tool get note');
	const seeded = await (
		await request.post(`/api/notebooks/${slug}/notes`, {
			headers: auth,
			data: { title: 'Seed note', body: 'Seed body.' }
		})
	).json();
	await open(page, slug);
	await ask(page, `get note ${seeded.id}`);
	const card = page.locator('.tool-card').first();
	await expect(card).toContainText('get_note');
	await expect(card.locator('.result')).toContainText('loaded note');
});

test('a read get study set tool loads a saved set', async ({ page, request }) => {
	const slug = await notebook(request, 'Tool get set');
	const made = await (
		await request.post(`/api/notebooks/${slug}/studio`, {
			headers: auth,
			data: { kind: 'quiz', count: 3 }
		})
	).json();
	await open(page, slug);
	await ask(page, `get study set ${made.id}`);
	const card = page.locator('.tool-card').first();
	await expect(card).toContainText('get_study_set');
	await expect(card.locator('.result')).toContainText('loaded study set');
});

test('a confirmed study-set tool creates a quiz in the notebook', async ({ page, request }) => {
	const slug = await notebook(request, 'Tool quiz');
	await open(page, slug);
	await ask(page, 'make a quiz');
	const card = page.locator('.tool-card').first();
	await expect(card).toContainText('create_study_set');
	await expect(card.locator('.result')).toContainText('requires confirmation');
	await card.getByRole('button', { name: 'Confirm' }).click();
	await expect(card.locator('.result')).toContainText('created study set', { timeout: 30_000 });
	const sets = await (await request.get(`/api/notebooks/${slug}/studio`, { headers: auth })).json();
	expect(sets.some((set: { kind: string; count: number }) => set.kind === 'quiz' && set.count === 3)).toBeTruthy();
});

test('a confirmed audio tool saves an audio overview in the notebook', async ({ page, request }) => {
	const slug = await notebook(request, 'Tool audio');
	await open(page, slug);
	await ask(page, 'make an audio overview');
	const card = page.locator('.tool-card').first();
	await expect(card).toContainText('create_study_set');
	await expect(card.locator('.result')).toContainText('requires confirmation');
	await card.getByRole('button', { name: 'Confirm' }).click();
	await expect(card.locator('.result')).toContainText('created study set', { timeout: 30_000 });
	const sets = await (await request.get(`/api/notebooks/${slug}/studio`, { headers: auth })).json();
	expect(sets.some((set: { kind: string; count: number }) => set.kind === 'audio' && set.count === 3)).toBeTruthy();
});

test('a confirmed note tool creates a note in the notebook', async ({ page, request }) => {
	const slug = await notebook(request, 'Tool note');
	await open(page, slug);
	await ask(page, 'write a note about bowerbirds');
	const card = page.locator('.tool-card').first();
	await expect(card).toContainText('create_note');
	await expect(card.locator('.result')).toContainText('requires confirmation');
	await card.getByRole('button', { name: 'Confirm' }).click();
	await expect(card.locator('.result')).toContainText('created', { timeout: 30_000 });
	const notes = await (await request.get(`/api/notebooks/${slug}/notes`, { headers: auth })).json();
	expect(notes.some((note: { title: string }) => note.title === 'Bowerbird note')).toBeTruthy();
});

test('a confirmed convert note tool adds the note as a source', async ({ page, request }) => {
	const slug = await notebook(request, 'Tool convert note');
	const seeded = await (
		await request.post(`/api/notebooks/${slug}/notes`, {
			headers: auth,
			data: { title: 'Seed note', body: 'Seed body for conversion.' }
		})
	).json();
	const before = await (await request.get(`/api/notebooks/${slug}`, { headers: auth })).json();
	await open(page, slug);
	await ask(page, `convert note ${seeded.id}`);
	const card = page.locator('.tool-card').first();
	await expect(card).toContainText('convert_note_to_source');
	await card.getByRole('button', { name: 'Confirm' }).click();
	await expect(card.locator('.result')).toContainText('added as source', { timeout: 30_000 });
	const after = await (await request.get(`/api/notebooks/${slug}`, { headers: auth })).json();
	expect(after.sources.length).toBeGreaterThan(before.sources.length);
});

test('a confirmed update note tool changes the note', async ({ page, request }) => {
	const slug = await notebook(request, 'Tool update note');
	const seeded = await (
		await request.post(`/api/notebooks/${slug}/notes`, {
			headers: auth,
			data: { title: 'Seed note', body: 'Seed body.' }
		})
	).json();
	await open(page, slug);
	await ask(page, `update note ${seeded.id}`);
	const card = page.locator('.tool-card').first();
	await expect(card).toContainText('update_note');
	await card.getByRole('button', { name: 'Confirm' }).click();
	await expect(card.locator('.result')).toContainText('updated', { timeout: 30_000 });
	const note = await (
		await request.get(`/api/notebooks/${slug}/notes/${seeded.id}`, { headers: auth })
	).json();
	expect(note.title).toBe('Updated note');
});

test('a confirmed delete note tool removes the note', async ({ page, request }) => {
	const slug = await notebook(request, 'Tool delete note');
	const seeded = await (
		await request.post(`/api/notebooks/${slug}/notes`, {
			headers: auth,
			data: { title: 'Seed note', body: 'Seed body.' }
		})
	).json();
	await open(page, slug);
	await ask(page, `delete note ${seeded.id}`);
	const card = page.locator('.tool-card').first();
	await expect(card).toContainText('delete_note');
	await card.getByRole('button', { name: 'Confirm' }).click();
	await expect(card.locator('.result')).toContainText('deleted', { timeout: 30_000 });
	const notes = await (await request.get(`/api/notebooks/${slug}/notes`, { headers: auth })).json();
	expect(notes.some((note: { id: string }) => note.id === seeded.id)).toBeFalsy();
	await card.getByRole('button', { name: 'Undo' }).click();
	await expect(card.locator('.result')).toContainText('Restored', { timeout: 30_000 });
	const restored = await (await request.get(`/api/notebooks/${slug}/notes`, { headers: auth })).json();
	expect(restored.some((note: { id: string }) => note.id === seeded.id)).toBeTruthy();
});

test('a confirmed delete study set tool removes the study set', async ({ page, request }) => {
	const slug = await notebook(request, 'Tool delete set');
	const made = await (
		await request.post(`/api/notebooks/${slug}/studio`, {
			headers: auth,
			data: { kind: 'quiz', count: 3 }
		})
	).json();
	expect(made.id).toBeTruthy();
	await open(page, slug);
	await ask(page, `delete study set ${made.id}`);
	const card = page.locator('.tool-card').first();
	await expect(card).toContainText('delete_study_set');
	await card.getByRole('button', { name: 'Confirm' }).click();
	await expect(card.locator('.result')).toContainText('deleted study set', { timeout: 30_000 });
	const sets = await (await request.get(`/api/notebooks/${slug}/studio`, { headers: auth })).json();
	expect(sets.some((set: { id: string }) => set.id === made.id)).toBeFalsy();
	await card.getByRole('button', { name: 'Undo' }).click();
	await expect(card.locator('.result')).toContainText('Restored', { timeout: 30_000 });
	const restoredSets = await (await request.get(`/api/notebooks/${slug}/studio`, { headers: auth })).json();
	expect(restoredSets.some((set: { id: string }) => set.id === made.id)).toBeTruthy();
});

test('a confirmed rename source tool renames the source', async ({ page, request }) => {
	const slug = await notebook(request, 'Tool rename');
	const book = await (await request.get(`/api/notebooks/${slug}`, { headers: auth })).json();
	const source = book.sources[0];
	await open(page, slug);
	await ask(page, `rename source ${source.id} to Renamed source`);
	const card = page.locator('.tool-card').first();
	await expect(card).toContainText('rename_source');
	await card.getByRole('button', { name: 'Confirm' }).click();
	await expect(card.locator('.result')).toContainText('renamed to Renamed source', { timeout: 30_000 });
	const after = await (await request.get(`/api/notebooks/${slug}`, { headers: auth })).json();
	expect(
		after.sources.some((s: { id: string; title: string }) => s.id === source.id && s.title === 'Renamed source')
	).toBeTruthy();
});

test('a confirmed set source included tool excludes a source', async ({ page, request }) => {
	const slug = await notebook(request, 'Tool source included');
	const book = await (await request.get(`/api/notebooks/${slug}`, { headers: auth })).json();
	const source = book.sources[0];
	await open(page, slug);
	await ask(page, `exclude source ${source.id}`);
	const card = page.locator('.tool-card').first();
	await expect(card).toContainText('set_source_included');
	await card.getByRole('button', { name: 'Confirm' }).click();
	await expect(card.locator('.result')).toContainText('excluded', { timeout: 30_000 });
	const after = await (await request.get(`/api/notebooks/${slug}`, { headers: auth })).json();
	expect(after.sources.find((s: { id: string }) => s.id === source.id).excluded).toBeTruthy();
});

test('a confirmed delete source tool removes the source', async ({ page, request }) => {
	const slug = await notebook(request, 'Tool delete source');
	const book = await (await request.get(`/api/notebooks/${slug}`, { headers: auth })).json();
	const source = book.sources[0];
	await open(page, slug);
	await ask(page, `delete source ${source.id}`);
	const card = page.locator('.tool-card').first();
	await expect(card).toContainText('delete_source');
	await card.getByRole('button', { name: 'Confirm' }).click();
	await expect(card.locator('.result')).toContainText('deleted', { timeout: 30_000 });
	const after = await (await request.get(`/api/notebooks/${slug}`, { headers: auth })).json();
	expect(after.sources.some((s: { id: string }) => s.id === source.id)).toBeFalsy();
	await card.getByRole('button', { name: 'Undo' }).click();
	await expect(card.locator('.result')).toContainText('Restored', { timeout: 30_000 });
	const restored = await (await request.get(`/api/notebooks/${slug}`, { headers: auth })).json();
	expect(restored.sources.some((s: { id: string }) => s.id === source.id)).toBeTruthy();
});

test('a confirmed report tool saves a briefing note in the notebook', async ({ page, request }) => {
	const slug = await notebook(request, 'Tool report');
	await open(page, slug);
	await ask(page, 'write a report');
	const card = page.locator('.tool-card').first();
	await expect(card).toContainText('create_report');
	await card.getByRole('button', { name: 'Confirm' }).click();
	await expect(card.locator('.result')).toContainText('created report note', { timeout: 30_000 });
	const notes = await (await request.get(`/api/notebooks/${slug}/notes`, { headers: auth })).json();
	expect(notes.some((note: { title: string }) => note.title.startsWith('Briefing:'))).toBeTruthy();
});

test('search in a notebook finds a word, opens its passage with the word marked, and comes back', async ({ page, request }) => {
	await open(page, await notebook(request, 'Search'));
	await page.keyboard.press('Control+k');
	const field = page.getByLabel('Search query');
	await field.fill('zzqqxxvv');
	await expect(page.getByText('No matches for “zzqqxxvv”.')).toBeVisible();

	await field.fill('ultramarine');
	const hit = page.locator('.results .hit').first();
	await expect(hit).toContainText('Bowerbirds');
	await hit.click();
	await expect(page.locator('mark', { hasText: 'ultramarine' })).toBeVisible();

	await page.getByRole('button', { name: 'Back to search' }).click();
	await expect(page.getByRole('heading', { name: 'Search notebook' })).toBeVisible();
});

test('the model server sees the Barrel system prompt before the question', async ({ page, request }) => {
	const slug = await notebook(request, 'System prompt');
	await open(page, slug);
	const question = 'What does the bowerbird collect?';
	await ask(page, question);

	const asked = await (await request.get(`${MODEL_SERVER}/asked`)).json();
	// Autonomous web search asks the model whether to search first, with its
	// own system prompt. The answer is the call that carries Barrel's.
	const answer = asked.find(
		(entry: { question: string; messages: { role: string; content: string }[] }) =>
			entry.question === question &&
			entry.messages[0].content.includes('You are Barrel, a research assistant')
	);
	expect(answer).toBeDefined();
	expect(answer.messages[0].role).toBe('system');
	expect(answer.messages[0].content).toContain('You are Barrel, a research assistant');
	expect(answer.messages.at(-1)).toMatchObject({ role: 'user' });
	expect(answer.messages.at(-1).content).toContain(question);
});

test('an answer renders a Markdown table', async ({ page, request }) => {
	const slug = await notebook(request, 'Tables', {
		Sample: 'Alpha 1\nBeta 2'
	});
	await open(page, slug);
	await page.getByLabel('Question').fill('table test');
	await page.getByLabel('Question').press('Enter');

	const table = page.locator('.answer table');
	await expect(table).toBeVisible();
	await expect(table.locator('thead th')).toHaveText(['Name', 'Value']);
	await expect(table.locator('tbody tr')).toHaveCount(2);
	await expect(table.locator('tbody tr').nth(1).locator('td').first()).toContainText('Beta');
	await expect(table.locator('tbody tr').nth(1).locator('td').first().locator('strong')).toHaveText('Beta');
});

test('a web answer names its sites and links them under the answer', async ({ page, request }) => {
	const slug = await notebook(request, 'Web sources');
	const book = await (await request.get(`/api/notebooks/${slug}`, { headers: auth })).json();
	const web = {
		id: 'web-1',
		title: 'Baroque music — Wikipedia',
		kind: 'web',
		letter: 'C',
		color: 0,
		url: 'https://en.wikipedia.org/wiki/Baroque_music',
		pages: null,
		chunks: 1,
		error: null,
		excluded: false
	};
	// The answer cites a page the notebook holds, so the client can name it.
	await page.route(`**/api/notebooks/${slug}`, async (route) => {
		if (route.request().method() !== 'GET') return route.fallback();
		await route.fulfill({ json: { ...book, sources: [...book.sources, web] } });
	});
	const citation = {
		label: 'C1',
		letter: 'C',
		source_id: 'web-1',
		page: null,
		quote: 'Baroque music flourished',
		verified: true
	};
	await page.route('**/ask', (route) => {
		const body = route.request().postDataJSON();
		const turn = {
			ts: Date.now(),
			question: body.question,
			model: 'stand-in-writer:1b',
			pieces: [{ text: 'Baroque music flourished.' }, { cite: 0 }],
			citations: [citation],
			timings: { request_ms: 1, first_token_ms: 0, total_ms: 1 },
			deep: false,
			figures: []
		};
		route.fulfill({
			status: 200,
			headers: { 'Content-Type': 'text/event-stream' },
			body: [
				`event: web_sources\ndata: ${JSON.stringify({ sites: [web.url] })}\n\n`,
				`event: text\ndata: ${JSON.stringify('Baroque music flourished.')}\n\n`,
				`event: cite\ndata: ${JSON.stringify(citation)}\n\n`,
				`event: done\ndata: ${JSON.stringify(turn)}\n\n`
			].join('')
		});
	});

	await open(page, slug);
	await page.getByLabel('Question').fill('When did Baroque music flourish?');
	await page.getByLabel('Question').press('Enter');

	// Inline: the publisher's name, not an apparatus letter.
	const mark = page.locator('.answer .mark.web').first();
	await expect(mark).toHaveText('wikipedia.org');
	await expect(mark).toHaveAccessibleName(/Web source 1, en\.wikipedia\.org/);

	// Below the answer: a numbered card with title, site, and an outside link.
	const card = page.locator('.web-sources .wide .card').first();
	await expect(card).toHaveAttribute('href', web.url);
	await expect(card.locator('.title')).toHaveText(web.title);
	await expect(card.locator('.host')).toHaveText('wikipedia.org');
	await expect(page.locator('.web-sources .wide .count')).toHaveText('1 source');

	// The preview carries the same site and a link out to it.
	await mark.click();
	await expect(page.getByRole('link', { name: /Open wikipedia\.org/ })).toHaveAttribute('href', web.url);
});

test('search across the library finds a passage in another notebook and opens it there', async ({ page, request }) => {
	// A word no other notebook holds. Notebooks of other tests may still come
	// up beside it, for passages close to it in meaning, so the hit is picked
	// by the notebook it is in.
	const word = `quillwort${Date.now()}`;
	const slug = await notebook(request, 'Library', { Ferns: `The ${word} grows at the edge of cold lakes.` });
	await page.goto(`/library#token=${TOKEN}`);
	await expect(page.getByLabel('Search across all notebooks')).toBeVisible();
	await page.getByLabel('Search across all notebooks').fill(word);
	const hit = page.locator(`.search-results .hits a[href^="/n/${slug}?source="]`);
	await expect(hit).toHaveCount(1);
	await expect(hit).toContainText('Ferns');
	await hit.click();
	await expect(page).toHaveURL(new RegExp(`/n/${slug}`));
	await expect(page.locator('mark', { hasText: word })).toBeVisible();
});

test('a conversation exports as Markdown with its citation, and a notebook as BibTeX and as a ZIP', async ({ page, request }) => {
	const slug = await notebook(request, 'Export');
	await open(page, slug);
	await ask(page, 'What does the bowerbird collect?');

	const [chat] = await Promise.all([
		page.waitForEvent('download'),
		page.getByRole('button', { name: 'Export Markdown' }).click()
	]);
	const markdown = await readFile(await chat.path(), 'utf8');
	expect(markdown).toContain('## 1. What does the bowerbird collect?');
	expect(markdown).toContain('[^1]: **[A] Bowerbirds** — "The satin bowerbird decorates its bower"');

	await page.getByRole('button', { name: 'Export', exact: true }).click();
	const [bibtex] = await Promise.all([page.waitForEvent('download'), page.getByRole('button', { name: 'BibTeX' }).click()]);
	expect(bibtex.suggestedFilename()).toBe(`${slug}.bib`);
	expect(await readFile(await bibtex.path(), 'utf8')).toContain('title = {Bowerbirds}');

	await page.getByRole('button', { name: 'Export', exact: true }).click();
	const [zip] = await Promise.all([page.waitForEvent('download'), page.getByRole('button', { name: 'ZIP' }).click()]);
	expect(zip.suggestedFilename()).toBe(`${slug}.zip`);
	expect((await readFile(await zip.path())).subarray(0, 2).toString()).toBe('PK');
});

test('model, provider and server choices are ignored, and no API keys are accepted', async ({ page, request }) => {
	const saved = await request.put('/api/settings', {
		headers: auth,
		data: {
			chat_model: 'another-model',
			helper_model: 'helper-model',
			model_server: 'http://example.test:11434',
			profiles: [{ name: 'Fast', model: 'another-model', thinking: 'off' }],
			thinking: 'low'
		}
	});
	expect(saved.ok()).toBeTruthy();
	const view = await saved.json();
	expect(view.chat_model).toBe('combo/auto-general');
	expect(view.default_model).toBe('combo/auto-general');
	expect(view.helper_model).toBeNull();
	expect(view.model_server).toBeNull();
	expect(view.profiles).toEqual([]);
	expect(view.providers).toEqual([]);
	expect(view.search_keys).toEqual([]);
	expect(view.thinking).toBe('low');

	for (const env of ['ANTHROPIC_API_KEY', 'TAVILY_API_KEY', 'BRAVE_SEARCH_API_KEY']) {
		const refused = await request.put('/api/settings', {
			headers: auth,
			data: { keys: { [env]: 'sk-test' } }
		});
		expect(refused.status()).toBe(400);
	}

	await page.goto(`/settings#token=${TOKEN}`);
	await page.getByRole('button', { name: 'Model' }).click();
	await expect(page.getByText('The application operator configures the model.', { exact: false })).toBeVisible();
	await expect(page.getByLabel('Model for answers')).toHaveCount(0);
	await expect(page.getByLabel('Brave')).toHaveCount(0);
	await expect(page.getByLabel('Tavily')).toHaveCount(0);
	await expect(page.getByLabel('Exa')).toHaveCount(0);
});

test('settings tests the operator model without sending notebook content', async ({ page, request }) => {
	await page.goto(`/settings#token=${TOKEN}`);
	await page.getByRole('button', { name: 'Model', exact: true }).click();
	await page.getByRole('button', { name: 'Test model connection' }).click();
	await expect(page.getByRole('status')).toContainText('The model answered successfully.');
	const calls = await (await request.get(`${MODEL_SERVER}/asked`)).json();
	expect(calls).toHaveLength(1);
	expect(calls[0].model).toBe('stand-in-writer:1b');
	expect(calls[0].messages).toEqual([{ role: 'user', content: 'Reply with the word OK.' }]);

	await page.route('**/api/settings/test', route => route.fulfill({
		status: 504, json: { error: 'The model server did not respond within 12 seconds.' }
	}));
	await page.getByRole('button', { name: 'Test model connection' }).click();
	await expect(page.getByRole('alert')).toContainText('The model server did not respond');
	await expect(page.getByText('The model answered successfully.')).toHaveCount(0);
});

test('Persian mobile menu opens from the right and returns keyboard focus', async ({ page }) => {
	await page.setViewportSize({ width: 390, height: 844 });
	await page.addInitScript(() => localStorage.setItem('barrel.lang', 'fa'));
	await page.goto(`/#token=${TOKEN}`);
	await expect(page.locator('html')).toHaveAttribute('dir', 'rtl');
	const trigger = page.getByRole('button', { name: 'باز کردن منو' });
	await expect(trigger).toHaveAttribute('aria-expanded', 'false');
	await trigger.click();
	await expect(trigger).toHaveAttribute('aria-expanded', 'true');
	const close = page.getByRole('button', { name: 'بستن نوار کناری' });
	await expect(close).toBeFocused();
	await expect(page.getByRole('button', { name: 'جستجوی جدید' })).toBeVisible();
	await expect.poll(async () => Math.round((await page.locator('#sidebar').boundingBox())!.x)).toBe(110);
	await page.keyboard.press('Escape');
	await expect(trigger).toHaveAttribute('aria-expanded', 'false');
	await expect(trigger).toBeFocused();
});

test('links pasted together are all added even if the dialog closes first', async ({ page, request }) => {
	const slug = await notebook(request, 'Links');
	await open(page, slug);
	const thrown: string[] = [];
	page.on('pageerror', (e) => thrown.push(e.message));
	// Each link is answered, after a moment, with the notebook as it is.
	const current = await (await request.get(`/api/notebooks/${slug}`, { headers: auth })).json();
	const links: string[] = [];
	await page.route('**/sources/url', async (route) => {
		links.push(route.request().postDataJSON().url);
		await new Promise((resolve) => setTimeout(resolve, 700));
		await route.fulfill({ json: current });
	});
	const contents = page.getByRole('complementary', { name: 'Contents' });
	const dialog = page.getByRole('dialog', { name: 'Add sources' });
	await contents.getByRole('button', { name: 'Add sources' }).click();
	await dialog.getByText('Add multiple links').click();
	await dialog
		.getByLabel('One web page, PDF, or YouTube link per line')
		.fill('https://example.org/one\nhttps://example.org/two');
	await dialog.getByRole('button', { name: 'Add links' }).click();
	await page.keyboard.press('Escape');

	// Opened again for something else while the links are still on their way.
	await contents.getByRole('button', { name: 'Add sources' }).click();
	await dialog.getByText('Paste text').click();
	await dialog.getByLabel('Title').fill('Typed while the links load');
	await expect.poll(() => links).toEqual(['https://example.org/one', 'https://example.org/two']);
	expect(thrown).toEqual([]);

	// The batch is over: the dialog takes a link again, and what was typed in it is still there.
	await dialog.getByLabel('Web page, PDF, or YouTube link', { exact: true }).fill('https://example.org/three');
	await expect(dialog.getByRole('button', { name: 'Add link', exact: true })).toBeEnabled();
	await expect(dialog.getByLabel('Title')).toHaveValue('Typed while the links load');
});

test('a research question adds the selected pages and writes a report', async ({ page, request }) => {
	const question = 'How did the Peace of Westphalia change diplomacy?';
	const slug = await notebook(request, 'Research');
	const added: string[] = [];
	const addedIds: string[] = [];
	let reportBody: Record<string, unknown> | null = null;

	await page.route('**/research', (route) =>
		route.fulfill({
			json: {
				queries: [question],
				results: [
					{ title: 'Westphalian diplomacy', url: 'https://example.org/westphalia', snippet: 'How the peace treaty worked.', already: null },
					{ title: 'After the treaty', url: 'https://example.org/after', snippet: 'What changed afterwards.', already: null }
				]
			}
		})
	);
	await page.route('**/sources/url', async (route) => {
		const body = route.request().postDataJSON();
		added.push(body.url);
		const current = await (await request.get(`/api/notebooks/${slug}`, { headers: auth })).json();
		const newSource = current.sources.find((s: { url?: string }) => s.url === body.url);
		if (newSource) addedIds.push(newSource.id);
		await route.fulfill({ json: current });
	});
	await page.route('**/reports', async (route) => {
		reportBody = route.request().postDataJSON();
		await route.fulfill({
			status: 200,
			headers: { 'Content-Type': 'text/event-stream' },
			body: 'event: note\ndata: {"title":"Report: Research"}\n\nevent: done\ndata: {"title":"Report: Research","id":"note-1"}\n\n'
		});
	});

	await open(page, slug);
	const dialog = page.getByRole('dialog', { name: 'Add sources' });
	await page.getByRole('complementary', { name: 'Contents' }).getByRole('button', { name: 'Add sources' }).click();
	await dialog.getByText('Find sources on the web').click();
	await dialog.getByLabel('What do you want to read about?').fill(question);
	await dialog.getByRole('button', { name: 'Search' }).click();
	await expect(dialog.locator('.found li')).toHaveCount(2);

	await dialog.getByRole('button', { name: 'Research & write report' }).click();
	await expect.poll(() => added).toEqual(['https://example.org/westphalia', 'https://example.org/after']);
	await expect.poll(() => reportBody).not.toBeNull();
	expect(reportBody).toMatchObject({ kind: 'custom', topic: question });
	expect(reportBody?.instructions).toContain(question);
	expect(reportBody?.sources).toEqual(addedIds);
	await expect.poll(() => page.locator('p[role="status"]').last().textContent()).toContain('Report ready.');
});

test('a report whose connection drops says so instead of writing on forever', async ({ page, request }) => {
	await open(page, await notebook(request, 'Report'));
	// A stream that ends with neither the note nor an error, as when a proxy cuts it.
	await page.route('**/reports', (route) =>
		route.fulfill({
			status: 200,
			headers: { 'Content-Type': 'text/event-stream' },
			body: 'event: note\ndata: {"title":"Briefing"}\n\nevent: text\ndata: "Half a report."\n\n'
		})
	);
	await page.getByRole('complementary', { name: 'Contents' }).getByRole('button', { name: 'Report' }).click();
	await page.getByRole('button', { name: 'Write the report' }).click();
	const draft = page.getByRole('complementary', { name: /^Writing/ });
	await expect(draft.getByRole('status')).toContainText('The connection dropped');
	await expect(draft.locator('[aria-busy=true]')).toHaveCount(0);
});

test('two study sets written at once each keep their own progress', async ({ page, request }) => {
	await open(page, await notebook(request, 'Studio'));
	await page.route('**/studio/stream', async (route) => {
		await new Promise((resolve) => setTimeout(resolve, 7000));
		await route.fulfill({
			status: 200,
			headers: { 'Content-Type': 'text/event-stream' },
			body: 'event: error\ndata: {"error":"Stopped for the test."}\n\n'
		});
	});
	const contents = page.getByRole('complementary', { name: 'Contents' });
	const write = async () => {
		await contents.getByRole('button', { name: 'Flashcards' }).click();
		await page.getByRole('button', { name: 'Write the flashcards' }).click();
	};
	await write();
	await page.waitForTimeout(2500);
	await write();
	// Two sets of one kind, started seconds apart, count their own seconds.
	const progress = contents.locator('li.pending', { hasText: 'flashcards' }).locator('.meta');
	await expect(progress).toHaveCount(2);
	const seconds = (await progress.allInnerTexts()).map((line) => Number(/(\d+) s/.exec(line)?.[1]));
	expect(seconds[0] - seconds[1]).toBeGreaterThanOrEqual(1);
	// The two streams are still waiting to be answered; they end with the test.
	await page.unrouteAll({ behavior: 'ignoreErrors' });
});

test('two questions in flight keep their own streams and answers', async ({ page, request }) => {
	await page.addInitScript(() => {
		sessionStorage.setItem('bowerbird-token', 'flows');
		const originalFetch = window.fetch.bind(window);
		window.fetch = async (input, init) => {
			const url = typeof input === 'string' ? input : input.url;
			if (url.includes('/ask')) {
				console.log('[CLIENT] fetch /ask started', { url, at: Date.now() });
				const start = Date.now();
				try {
					const response = await originalFetch(input, init);
					console.log('[CLIENT] fetch /ask headers received', { url, at: Date.now(), duration: Date.now() - start, status: response.status });
					return response;
				} catch (e) {
					console.log('[CLIENT] fetch /ask error', { url, at: Date.now(), duration: Date.now() - start, error: String(e) });
					throw e;
				}
			}
			return originalFetch(input, init);
		};
	});
	await open(page, await notebook(request, 'Concurrent'));
	const chats = new Set<string>();
	const started: { question: string; at: number }[] = [];
	await page.route('**/ask', (route) => {
		const body = route.request().postDataJSON();
		chats.add(body.chat);
		started.push({ question: body.question, at: Date.now() });
		const answer = `${body.question} answer`;
		const delay = body.question === 'First?' ? 8000 : 4000;
		const turn = {
			ts: Date.now(),
			question: body.question,
			model: 'stand-in-writer:1b',
			pieces: [{ text: answer }],
			citations: [],
			timings: { request_ms: 1, first_token_ms: 0, total_ms: 1 },
			deep: false,
			figures: []
		};
		setTimeout(() => {
			route.fulfill({
				status: 200,
				headers: { 'Content-Type': 'text/event-stream' },
				body: [
					`event: passages\ndata: ${JSON.stringify({ chat: body.chat, count: 1, sources: ['A'] })}\n\n`,
					`event: text\ndata: ${JSON.stringify(answer)}\n\n`,
					`event: done\ndata: ${JSON.stringify(turn)}\n\n`
				].join('')
			});
		}, delay);
	});

	const field = page.getByLabel('Question');
	await field.fill('First?');
	await field.press('Enter');
	await field.fill('Second?');
	await field.press('Enter');
	console.log('Concurrent /ask starts', started);
	await expect(page.locator('.turn[aria-busy=true]')).toHaveCount(2);
	await expect(page.locator('[aria-busy=true]')).toHaveCount(0, { timeout: 10_000 });

	const first = page.locator('.turn', { hasText: 'First?' });
	const second = page.locator('.turn', { hasText: 'Second?' });
	await expect(first).toContainText('First? answer');
	await expect(first).not.toContainText('Second? answer');
	await expect(second).toContainText('Second? answer');
	await expect(second).not.toContainText('First? answer');
	expect(chats.size).toBe(1);
});

test('a failed concurrent answer leaves the other answer intact', async ({ page, request }) => {
	await page.addInitScript(() => {
		sessionStorage.setItem('bowerbird-token', 'flows');
	});
	await open(page, await notebook(request, 'Concurrent failure'));
	await page.route('**/ask', (route) => {
		const body = route.request().postDataJSON();
		const broken = body.question === 'Broken?';
		const delay = broken ? 1600 : 400;
		const turn = {
			ts: Date.now(),
			question: body.question,
			model: 'stand-in-writer:1b',
			pieces: [{ text: `${body.question} answer` }],
			citations: [],
			timings: { request_ms: 1, first_token_ms: 0, total_ms: 1 },
			deep: false,
			figures: []
		};
		setTimeout(() => {
			route.fulfill({
				status: 200,
				headers: { 'Content-Type': 'text/event-stream' },
				body: broken
					? 'event: error\ndata: {"error":"Stopped for the test."}\n\n'
					: [
							`event: passages\ndata: ${JSON.stringify({ chat: body.chat, count: 1, sources: ['A'] })}\n\n`,
							`event: text\ndata: ${JSON.stringify(`${body.question} answer`)}\n\n`,
							`event: done\ndata: ${JSON.stringify(turn)}\n\n`
						].join('')
			});
		}, delay);
	});

	const field = page.getByLabel('Question');
	await field.fill('Working?');
	await field.press('Enter');
	await field.fill('Broken?');
	await field.press('Enter');
	await expect(page.getByRole('alert')).toContainText('Stopped for the test.');
	await expect(page.locator('[aria-busy=true]')).toHaveCount(0, { timeout: 10_000 });
	const working = page.locator('.turn', { hasText: 'Working?' });
	await expect(working).toContainText('Working? answer');
	await expect(working).not.toContainText('Stopped for the test.');
});
