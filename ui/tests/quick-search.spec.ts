import { expect, test } from '@playwright/test';

test('launcher opens the focused dialog, shows recent notebooks and restores focus', async ({ page }) => {
	await page.goto('/#token=fixture-only');
	const launcher = page.getByRole('button', { name: 'Search all notebooks' });
	await launcher.click();
	const dialog = page.getByRole('dialog', { name: 'Search all notebooks' });
	await expect(dialog.getByRole('combobox', { name: 'Search library' })).toBeFocused();
	await expect(dialog.getByRole('option', { name: /پژوهش پزشکی/ })).toBeVisible();
	await page.keyboard.press('Escape');
	await expect(dialog).toHaveCount(0);
	await expect(launcher).toBeFocused();
});

test('Control+K finds a passage and Enter opens that passage without a model request', async ({ page }) => {
	let generated = false;
	page.on('request', req => {
		if (req.method() === 'POST' && /\/api\/.*\/(guide|ask)$/.test(req.url())) generated = true;
	});
	await page.goto('/#token=fixture-only');
	await page.getByRole('button', { name: 'Search all notebooks' }).waitFor();
	await page.keyboard.press('Control+k');
	const input = page.getByRole('combobox', { name: 'Search library' });
	await input.fill('Electrocardiography');
	const result = page.getByRole('option', { name: /Medical notes/ });
	await expect(result).toHaveAttribute('href', '/n/medical?source=a1b2&ord=3&q=Electrocardiography&quick=1');
	await expect(result).toContainText('Page 7');
	const passage = page.waitForRequest('**/sources/a1b2/passages/3');
	await input.press('Enter');
	await passage;
	await expect(page.locator('mark', { hasText: 'Electrocardiography' })).toBeVisible();
	expect(generated).toBe(false);
});

test('a late response cannot replace a new query, and server failures are visible', async ({ page }) => {
	await page.goto('/#token=fixture-only');
	await page.getByRole('button', { name: 'Search all notebooks' }).click();
	const input = page.getByRole('combobox', { name: 'Search library' });
	const slow = page.waitForRequest('**/api/search?q=slow%20search');
	await input.fill('slow search');
	const old = await slow;
	await input.fill('electro');
	await expect(page.getByRole('option', { name: /Medical notes/ })).toBeVisible();
	await old.response().catch(() => null);
	await expect(page.getByText('Stale result')).toHaveCount(0);
	await input.fill('server error');
	await expect(page.getByRole('alert')).toContainText('Text search failed');
	await expect(page.getByRole('option', { name: /Medical notes/ })).toHaveCount(0);
});

test('Persian mobile lookup folds Arabic characters without waiting for the server', async ({ page }) => {
	await page.setViewportSize({ width: 390, height: 844 });
	await page.addInitScript(() => localStorage.setItem('barrel.lang', 'fa'));
	await page.goto('/#token=fixture-only');
	await page.getByRole('button', { name: 'جست‌وجو در همهٔ دفترچه‌ها' }).click();
	const input = page.getByRole('combobox', { name: 'جست‌وجوی کتابخانه' });
	await input.fill('پزشكي');
	await expect(page.getByRole('option', { name: /پژوهش پزشکی/ })).toBeVisible();
	await expect(page.locator('html')).toHaveAttribute('dir', 'rtl');
	await expect(page.getByRole('dialog')).toBeInViewport();
});

test('notebook Control+K stays scoped; Control+Shift+K opens library search', async ({ page }) => {
	await page.goto('/n/medical?quick=1#token=fixture-only');
	await expect(page.getByRole('heading', { name: 'پژوهش پزشکی' })).toBeVisible();
	await page.keyboard.press('Control+k');
	await expect(page.getByRole('heading', { name: 'Search notebook' })).toBeVisible();
	await expect(page.getByRole('dialog', { name: 'Search all notebooks' })).toHaveCount(0);
	await page.keyboard.press('Control+Shift+k');
	await expect(page.getByRole('dialog', { name: 'Search all notebooks' })).toBeVisible();
});
