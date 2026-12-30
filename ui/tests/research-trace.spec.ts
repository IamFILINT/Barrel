import { expect, test } from '@playwright/test';

const source = { id: 'public-example', letter: 'C', title: 'Evidence page', url: 'https://en.wikipedia.org/wiki/Electrocardiography' };
const citation = { label: 'C1', letter: 'C', source_id: source.id, page: null, quote: 'Example phrase', verified: true };
const event = (name: string, value: unknown) => `event: ${name}\ndata: ${JSON.stringify(value)}\n\n`;
const sseHeaders = { 'Content-Type': 'text/event-stream' };
function done(question: string, opts: { cite?: boolean; text?: string; ts: number }) {
	return {
		ts: opts.ts, question, model: 'fixture-only',
		pieces: [{ text: opts.text ?? 'Example phrase.' }, ...(opts.cite ? [{ cite: 0 }] : [])],
		citations: opts.cite ? [citation] : [], web: opts.cite ? [source] : [],
		timings: { request_ms: 10, first_token_ms: 11, total_ms: 15 }, deep: false, figures: []
	};
}

test('research activity survives completion and shows actual partial results and source provenance', async ({ page }) => {
	const question = 'Where is the evidence?';
	await page.route('**/ask', async route => {
		await route.fulfill({ status: 200, headers: sseHeaders, body: [
			event('web_search', { queries: ['first query', 'second query'] }),
			event('web_error', { stage: 'search', status: 'partial', message: 'One query did not answer.' }),
			event('web_sources', { sites: [source.url], sources: [source] }),
			event('context', { items: ['Reader notes'] }),
			event('passages', { chat: route.request().postDataJSON().chat, count: 2, sources: ['C'] }),
			event('text', 'Example phrase.'),
			event('cite', citation),
			event('done', done(question, { cite: true, ts: 100001 }))
		].join('') });
	});
	await page.goto('/n/medical?quick=1#token=fixture-only');
	const field = page.getByLabel('Question');
	await field.fill(question);
	await field.press('Enter');
	const turn = page.locator('article').filter({ hasText: question });
	await expect(turn).toHaveAttribute('aria-busy', 'false');
	await expect(turn.locator('.mark.web')).toContainText('wikipedia.org');
	const trace = turn.locator('details.trace');
	await expect(trace.locator('[data-phase=request]')).toBeHidden();
	await expect(trace.locator('summary')).toContainText('Partial');
	await expect(turn.getByRole('status')).toContainText('One query did not answer.');
	await trace.locator('summary').click();
	await expect(trace.locator('[data-phase=search]')).toContainText('second query');
	await expect(trace.locator('[data-phase=fetch]')).toContainText('wikipedia.org');
	await expect(trace.locator('[data-phase=passages]')).toContainText('2');
	await expect(trace.locator('[data-phase=context]')).toContainText('Reader notes');
	await expect(trace.locator('[data-phase=citations]')).toContainText('Citation checks: 1');
	await expect(trace.locator('[data-phase=saved]')).toBeVisible();
});

test('overlapping questions keep separate trace and a stopped request does not reappear', async ({ page }) => {
	let release: () => void = () => {};
	const held = new Promise<void>(resolve => { release = resolve; });
	await page.route('**/ask', async route => {
		const { question } = route.request().postDataJSON();
		if (question === 'Held request?') await held;
		const isHeld = question === 'Held request?';
		const query = isHeld ? 'do not leak this query' : 'query belongs to the second';
		await route.fulfill({ status: 200, headers: sseHeaders, body:
			event('web_search', { queries: [query] }) +
			event('web_error', { stage: 'search', status: 'no-results', message: 'No usable web results.' }) +
			event('done', done(question, { ts: isHeld ? 100002 : 100003, text: isHeld ? 'This should not reappear.' : 'The second reply.' }))
		}).catch(() => undefined);
	});
	await page.goto('/n/medical?quick=1#token=fixture-only');
	const field = page.getByLabel('Question');
	try {
		await field.fill('Held request?');
		await field.press('Enter');
		const first = page.locator('article').filter({ hasText: 'Held request?' });
		await expect(first.locator('summary')).toContainText('In progress');
		await field.fill('Second request?');
		await field.press('Enter');
		const second = page.locator('article').filter({ hasText: 'Second request?' });
		await expect(second).toContainText('The second reply.');
		await second.locator('summary').click();
		await expect(second.locator('[data-phase=search]')).toContainText('No results');
		await expect(second.locator('[data-phase=search]')).toContainText('query belongs to the second');
		await expect(second.locator('[data-phase=fetch]')).toHaveCount(0);
		await expect(first.getByText('query belongs to the second')).toHaveCount(0);
		await first.getByRole('button', { name: 'Stop', exact: true }).click();
		await expect(first.locator('summary')).toContainText('Stopped');
		release();
		await expect(first).not.toContainText('This should not reappear.');
		await expect(second).toContainText('The second reply.');
	} finally { release(); }
});

test('Persian mobile trace shows failure without inventing web work', async ({ page }) => {
	await page.setViewportSize({ width: 390, height: 844 });
	await page.addInitScript(() => localStorage.setItem('barrel.lang', 'fa'));
	await page.route('**/ask', async route => {
		await route.fulfill({ status: 200, headers: sseHeaders, body: event('error', { error: 'سرویس آزمایشی پاسخ نداد.' }) });
	});
	await page.goto('/n/medical?quick=1#token=fixture-only');
	const field = page.getByLabel('پرسش', { exact: true });
	await field.fill('پرسش نمونه');
	await field.press('Enter');
	const turn = page.locator('article').filter({ hasText: 'پرسش نمونه' });
	const trace = turn.locator('details.trace');
	await expect(page.locator('html')).toHaveAttribute('dir', 'rtl');
	await expect(trace.locator('summary')).toContainText('فعالیت پژوهش');
	await expect(trace.locator('summary')).toContainText('ناموفق');
	await trace.locator('summary').click();
	await expect(trace.locator('[data-phase=request]')).toBeVisible();
	await expect(trace.locator('[data-phase=search],[data-phase=fetch],[data-phase=saved]')).toHaveCount(0);
	await expect(turn.getByRole('alert')).toContainText('سرویس آزمایشی پاسخ نداد.');
});
