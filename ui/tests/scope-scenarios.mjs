// Sends real HTTP requests to a separately built Barrel binary. The local
// fixtures serve only synthetic search evidence, never personal documents.
import assert from 'node:assert/strict';
import { spawn } from 'node:child_process';
import { createServer } from 'node:http';
import { createServer as reservePort } from 'node:net';
import { mkdtemp } from 'node:fs/promises';
import { resolve } from 'node:path';
import { tmpdir } from 'node:os';

const binary = resolve(process.env.BARREL_SCOPE_SERVER ?? '../target/debug/bowerbird-server');
const temp = await mkdtemp(resolve(tmpdir(), 'barrel-scope-'));
const questions = [];
const calls = [];
let hasResults = true;
const hostedText = 'Example web evidence: basalt is a fine-grained volcanic rock formed by cooling lava.';
const confidentialTitle = 'PRIVATE_TITLE_SYNTHETIC_184';
const confidentialText = 'PRIVATE_BODY_SYNTHETIC_185';
const earlierQuestion = 'PAST_QUESTION_SYNTHETIC_186';
const fixture = createServer(async (req, res) => {
	const url = new URL(req.url, 'http://127.0.0.1');
	const json = (body) => res.writeHead(200, { 'Content-Type': 'application/json' }).end(JSON.stringify(body));
	if (url.pathname === '/search') {
		questions.push(url.searchParams.get('q'));
		return json({ results: hasResults ? [{ title: 'Basalt public evidence', url: `http://127.0.0.1:${fixture.address().port}/evidence`, content: hostedText }] : [] });
	}
	if (url.pathname === '/evidence') {
		return res.writeHead(200, { 'Content-Type': 'text/html' }).end(
			'<html><head><title>Basalt public evidence</title></head><body><main><article><h1>Basalt</h1>' +
			Array(8).fill('<p>' + hostedText + ' Its mineral composition and grain size help distinguish it from other rocks.</p>').join('') +
			'</article></main></body></html>'
		);
	}
	if (url.pathname === '/v1/chat/completions') {
		let raw = '';
		for await (const chunk of req) raw += chunk;
		const payload = JSON.parse(raw);
		calls.push(payload);
		// Non-streaming planner (and follow-up): an explicit, deterministic query.
		if (!payload.stream) {
			return json({ choices: [{ index: 0, message: { role: 'assistant', content: '["basalt cooling"]' }, finish_reason: 'stop' }] });
		}
		res.writeHead(200, { 'Content-Type': 'text/event-stream' });
		const frame = (delta, finish = null) => `data: ${JSON.stringify({ choices: [{ index: 0, delta, finish_reason: finish }] })}\n\n`;
		return res.end(frame({ content: 'Basalt is a volcanic rock.' }) + frame({}, 'stop') + 'data: [DONE]\n\n');
	}
	return res.writeHead(404).end();
});
await new Promise(r => fixture.listen(0, '127.0.0.1', r));
const reservation = reservePort();
await new Promise(r => reservation.listen(0, '127.0.0.1', r));
const port = reservation.address().port;
await new Promise(r => reservation.close(r));
const origin = `http://127.0.0.1:${port}`;
const fixtureOrigin = `http://127.0.0.1:${fixture.address().port}`;
const token = 'scope-fixture-only';
const headers = { Authorization: 'Bearer ' + token, 'Content-Type': 'application/json' };
const env = { ...process.env, BOWERBIRD_CONFIG: temp + '/settings.toml', BOWERBIRD_TOKEN: token,
	BOWERBIRD_BUILTIN_ENDPOINT: fixtureOrigin, BOWERBIRD_BUILTIN_MODEL: 'scope-fixture',
	BOWERBIRD_BUILTIN_API_KEY: '', HF_HUB_OFFLINE: '1' };
const server = spawn(binary, ['--addr', `127.0.0.1:${port}`, '--library', temp + '/library', '--allow-private-links'], { env, stdio: 'ignore' });
const req = (path, method, data) => fetch(origin + path, { method, headers, body: data === undefined ? undefined : JSON.stringify(data), signal: AbortSignal.timeout(30000) });
async function response(path, method, data) {
	const res = await req(path, method, data);
	const body = await res.text();
	assert(res.ok, `${path}: ${res.status} ${body.slice(0, 170)}`);
	return body;
}
try {
	let ready = false;
	for (let i=0; i<50; i++) {
		try { ready=(await req('/api/notebooks', 'GET')).ok; if(ready) break; } catch {}
		await new Promise(r => setTimeout(r, 100));
	}
	assert(ready, 'server did not start');
	await response('/api/settings', 'PUT', { search: { backend: 'searxng', searxng_url: fixtureOrigin, auto_web_search: false } });
	const nb = JSON.parse(await response('/api/notebooks', 'POST', { title: 'Synthetic scope tests' }));
	const path = '/api/notebooks/' + nb.slug;
	const imported = JSON.parse(await response(path + '/sources/text', 'POST', {
		title: confidentialTitle, text: confidentialText + '. Basalt is a dark volcanic rock with fine grains and forms from cooling lava.'
	}));
	const id = imported.sources[0].id;
	const chat = 'scope-fixture';
	for (const scope of ['notebook', 'hybrid']) {
		const count = questions.length;
		const stream = await response(path+'/ask', 'POST', { question: earlierQuestion + ' basalt', scope, depth: 'quick', chat });
		assert.match(stream, /event: done/);
		assert.equal(questions.length, count, scope + ' should not make a search when automatic search is off');
	}
	const automatic = async enabled => response('/api/settings', 'PUT', {
		search: { backend: 'searxng', searxng_url: fixtureOrigin, auto_web_search: enabled }
	});
	await automatic(true);
	let searchCount = questions.length;
	const notebookOnly = await response(path+'/ask', 'POST', { question: 'Basalt in my notes', scope: 'notebook', depth: 'quick', chat });
	assert.match(notebookOnly, /event: done/);
	assert.equal(questions.length, searchCount, 'Notebook must not go to web even with automatic search enabled');
	searchCount = questions.length;
	const mixed = await response(path+'/ask', 'POST', { question: 'New external volcanic research', scope: 'hybrid', depth: 'quick', chat });
	assert.match(mixed, /event: done/);
	assert(questions.length > searchCount, 'Hybrid may use the web with auto search on');
	await automatic(false);
	// A page already saved (even if switched off in the notebook) must still
	// be fetched afresh when the reader explicitly selects Web.
	const addedWeb = JSON.parse(await response(path + '/sources/url', 'POST', { url: fixtureOrigin + '/evidence' }));
	const known = addedWeb.sources.find(source => source.url === fixtureOrigin + '/evidence');
	assert(known, 'fixture URL was not added to the notebook');
	await response(path + '/sources/' + id, 'PATCH', { excluded: true });
	await response(path + '/sources/' + known.id, 'PATCH', { excluded: true });
	const count = questions.length;
	const firstWebCall = calls.length;
	const stream = await response(path + '/ask', 'POST', { question: 'Tell me about basalt.', scope: 'web', depth: 'quick', chat });
	assert(questions.length > count, 'explicit web must search with the automatic toggle off');
	assert.match(stream, /event: web_sources/);
	assert.match(stream, /event: done/);
	const sent = JSON.stringify(calls.slice(firstWebCall));
	assert.match(sent, /scope-fixture/);
	assert.match(sent, /Example web evidence/);
	assert(!sent.includes(confidentialTitle) && !sent.includes(confidentialText) && !sent.includes(earlierQuestion));
	hasResults = false;
	const empty = await response(path + '/ask', 'POST', { question: 'Find fresh evidence.', scope: 'web', depth: 'quick', chat });
	assert.match(empty, /event: web_error/);
	assert.match(empty, /event: error/);
	assert.match(empty, /No usable web evidence/);
	assert.doesNotMatch(empty, /event: done/);
	const bad = await req(path + '/ask', 'POST', { question: 'Invalid mode', scope: 'unexpected' });
	assert.equal(bad.status, 422);
	console.log('PASS: Notebook and Hybrid off; explicit Web on; excluded sources allowed in Web; prior and local data not sent; no-results and invalid scope.');
} finally {
	server.kill();
	fixture.close();
}
