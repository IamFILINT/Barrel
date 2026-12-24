import { defineConfig } from '@playwright/test';

const host = '127.0.0.1';
const port = '7874';
export default defineConfig({
	testDir: 'tests',
	testMatch: ['quick-search.spec.ts', 'research-trace.spec.ts'],
	workers: 1,
	use: {
		baseURL: `http://${host}:${port}`,
		launchOptions: process.env.BARREL_CHROMIUM_PATH ? { executablePath: process.env.BARREL_CHROMIUM_PATH } : undefined
	},
	webServer: {
		command: 'node tests/quick-search-fixture.mjs',
		env: { QUICK_SEARCH_PORT: port },
		url: `http://${host}:${port}/`,
		reuseExistingServer: false
	}
});
