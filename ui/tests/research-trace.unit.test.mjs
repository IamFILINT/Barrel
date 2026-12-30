import test from 'node:test';
import assert from 'node:assert/strict';
import { summarizeTrace } from '../src/lib/research-trace.ts';

const evidence = { scope: 'hybrid', depth: 'quick', queries: [], sites: [], context: [], warnings: [], reading: null };
const none = { total: 0, unverified: 0 };

test('submission alone does not invent search or passage retrieval', () => {
	assert.deepEqual(summarizeTrace(evidence, 'running', false, none), [{ id: 'request', status: 'completed' }]);
});

test('partial web failure stays partial after a successful answer', () => {
	const trace = summarizeTrace({
		...evidence, queries: ['a', 'a', 'b'], sites: ['https://example.test/a'],
		warnings: [{ stage: 'search', status: 'partial', message: 'One query failed.' }],
		reading: { chat: 'test', count: 1, sources: ['B'] }
	}, 'completed', true, { total: 2, unverified: 1 });
	assert.deepEqual(trace.map(({ id, status }) => [id, status]), [
		['request', 'completed'], ['search', 'partial'], ['fetch', 'completed'], ['passages', 'completed'],
		['writing', 'completed'], ['citations', 'partial'], ['saved', 'completed']
	]);
	assert.deepEqual(trace[1].items, ['a', 'b']);
});

test('a no-results outcome does not imply any pages were fetched', () => {
	const trace = summarizeTrace({
		...evidence, queries: ['a'], warnings: [{ stage: 'search', status: 'no-results', message: 'No matches.' }]
	}, 'completed', false, none);
	assert.equal(trace.find(step => step.id === 'search').status, 'empty');
	assert.equal(trace.some(step => step.id === 'fetch'), false);
});

test('cancelled search cannot be presented as complete or saved', () => {
	const trace = summarizeTrace({ ...evidence, queries: ['a'] }, 'cancelled', false, none);
	assert.equal(trace.at(-1)?.status, 'cancelled');
	assert.equal(trace.some(step => step.id === 'saved'), false);
});

test('a completed answer without a search outcome leaves that step unconfirmed', () => {
	const trace = summarizeTrace({ ...evidence, queries: ['a'] }, 'completed', false, none);
	assert.equal(trace.find(step => step.id === 'search').status, 'unconfirmed');
	assert.equal(trace.some(step => step.id === 'fetch'), false);
});
