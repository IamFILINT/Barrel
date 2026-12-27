// A stand-in for a model server such as Ollama or LM Studio, for the browser
// tests that run without an API key. It speaks the OpenAI protocol the app
// uses for "Your own server": a model list, and chat replies streamed or
// whole. It keeps every chat request, so a test can check which model was
// asked and how.

import { createServer } from 'node:http';

const host = process.env.MODEL_SERVER_HOST ?? '127.0.0.2';
const port = Number(process.env.MODEL_SERVER_PORT ?? 7494);

/** In Ollama's name:tag form, which the app sends to the user's own server. */
const MODELS = ['stand-in-writer:1b', 'stand-in-thinker:1b', 'stand-in-spare:1b'];

/** Chat requests so far: the model, the reasoning effort asked for, and the question. */
let asked = [];

/** An answer that quotes the first passage in the prompt, so its citation is found in the source. */
function answer(prompt) {
	const text = typeof prompt === 'string' ? prompt : JSON.stringify(prompt);
	// A canned Markdown table, for the test that checks the answer renderer.
	if (/table test/i.test(text)) {
		return 'A comparison:\n\n| Name | Value |\n| :--- | ---: |\n| Alpha | 1 |\n| **Beta** | 2 |\n';
	}
	const passage = /\n\[([A-Z]+\d+)\][^\n]*\n([^\n]+)/.exec(text);
	if (!passage) return 'OK';
	const quote = passage[2].split(/\s+/).slice(0, 6).join(' ').replace(/[.,;:]+$/, '');
	return `The sources say this: ${quote} [[${passage[1]}|${quote}]].`;
}

/** The label and quote of the first passage in a prompt, if there is one. */
function firstPassage(text) {
	const passage = /\n\[([A-Z]+\d+)\][^\n]*\n([^\n]+)/.exec(text);
	if (!passage) return null;
	const quote = passage[2].split(/\s+/).slice(0, 6).join(' ').replace(/[.,;:]+$/, '');
	return { label: passage[1], quote };
}

/** A stand-in JSON reply for study-set generation prompts. */
function studyReply(system, text) {
	const passage = firstPassage(text);
	const cite = passage ? `${passage.label}|${passage.quote}` : '';
	if (system.includes('spoken conversation between two hosts')) {
		return JSON.stringify({
			title: 'Bowerbird audio overview',
			lines: [
				{ host: 1, text: 'Today we look at bowerbirds.', cites: cite ? [cite] : [] },
				{ host: 2, text: 'They collect bottle caps and berries.', cites: cite ? [cite] : [] },
				{ host: 1, text: 'That is the key idea.', cites: cite ? [cite] : [] }
			]
		});
	}
	if (system.includes('multiple-choice quiz')) {
		return JSON.stringify({
			title: 'Bowerbird quiz',
			questions: [0, 1, 2].map((n) => ({
				question: 
          `Bowerbird question ${n + 1}?`,
				choices: ['Bottle caps', 'Pebbles', 'Leaves', 'Shells'],
				answer: 0,
				hint: 'It is blue.',
				explanation: 'The passage says so.',
				cite
			}))
		});
	}
	return JSON.stringify({
		title: 'Bowerbird flashcards',
		cards: [0, 1, 2].map((n) => ({
			front: `Bowerbird card ${n + 1}?`,
			back: 'Bottle caps.',
			cite
		}))
	});
}

const pause = (ms) => new Promise((resolve) => setTimeout(resolve, ms));

async function chat(request, response) {
	let body = '';
	for await (const piece of request) body += piece;
	const { model, messages, stream, reasoning_effort: effort } = JSON.parse(body);
	const prompt = messages.at(-1).content;
	const text = typeof prompt === 'string' ? prompt : JSON.stringify(prompt);
	asked.push({ model, effort: effort ?? null, messages, question: /Question: (.*)/.exec(text)?.[1] ?? text.slice(0, 80) });
	let reply = answer(text);
	const system = typeof messages[0]?.content === 'string' ? messages[0].content : '';
	// Tool planning asks for a JSON tool choice, not an answer.
	if (system.includes('asks to perform a notebook action')) {
		const question = text.toLowerCase();
		const id = (word) => new RegExp(`${word} (\\S+)`, 'i').exec(text)?.[1] ?? '';
		if (question.includes('list my notes') || question.includes('list notes'))
			reply = JSON.stringify({ tool: 'list_notes', args: {} });
		else if (question.includes('list my sources') || question.includes('list sources'))
			reply = JSON.stringify({ tool: 'list_notebook_sources', args: {} });
		else if (question.includes('study sets')) reply = JSON.stringify({ tool: 'list_study_sets', args: {} });
		else if (question.includes('make a quiz'))
			reply = JSON.stringify({ tool: 'create_study_set', args: { kind: 'quiz', count: 3 } });
		else if (question.includes('make flashcards'))
			reply = JSON.stringify({ tool: 'create_study_set', args: { kind: 'flashcards', count: 3 } });
		else if (question.includes('make an audio overview'))
			reply = JSON.stringify({ tool: 'create_study_set', args: { kind: 'audio', format: 'brief', count: 3 } });
		else if (question.includes('write a report'))
			reply = JSON.stringify({ tool: 'create_report', args: { kind: 'briefing' } });
		else if (question.includes('write a note'))
			reply = JSON.stringify({
				tool: 'create_note',
				args: { title: 'Bowerbird note', body: 'Bowerbirds collect bottle caps.' }
			});
		else if (question.includes('convert note '))
			reply = JSON.stringify({ tool: 'convert_note_to_source', args: { id: id('convert note') } });
		else if (question.includes('update note '))
			reply = JSON.stringify({
				tool: 'update_note',
				args: { id: id('update note'), title: 'Updated note', body: 'Updated body.' }
			});
		else if (question.includes('delete note '))
			reply = JSON.stringify({ tool: 'delete_note', args: { id: id('delete note') } });
		else if (question.includes('delete study set '))
			reply = JSON.stringify({ tool: 'delete_study_set', args: { id: id('delete study set') } });
		else if (question.includes('rename source ')) {
			const match = /rename source (\S+) to (.+)$/i.exec(text.trim());
			reply = JSON.stringify({
				tool: 'rename_source',
				args: { id: match?.[1] ?? '', title: match?.[2] ?? 'Renamed source' }
			});
		} 		else if (question.includes('exclude source '))
			reply = JSON.stringify({ tool: 'set_source_included', args: { id: id('exclude source'), included: false } });
		else if (question.includes('include source '))
			reply = JSON.stringify({ tool: 'set_source_included', args: { id: id('include source'), included: true } });
		else if (question.includes('delete source '))
			reply = JSON.stringify({ tool: 'delete_source', args: { id: id('delete source') } });
		else if (question.includes('find passages about '))
			reply = JSON.stringify({
				tool: 'search_notebook_sources',
				args: { query: /find passages about (.+)$/i.exec(text.trim())?.[1] ?? 'bowerbirds' }
			});
		else if (question.includes('search notes for '))
			reply = JSON.stringify({
				tool: 'search_notes',
				args: { query: /search notes for (.+)$/i.exec(text.trim())?.[1] ?? 'bowerbirds' }
			});
		else if (question.includes('search conversations for '))
			reply = JSON.stringify({
				tool: 'search_conversations',
				args: { query: /search conversations for (.+)$/i.exec(text.trim())?.[1] ?? 'bowerbirds' }
			});
		else if (question.includes('get note '))
			reply = JSON.stringify({ tool: 'get_note', args: { id: id('get note') } });
		else if (question.includes('get source '))
			reply = JSON.stringify({ tool: 'get_notebook_source', args: { id: id('get source') } });
		else if (question.includes('get study set '))
			reply = JSON.stringify({ tool: 'get_study_set', args: { id: id('get study set') } });
		else reply = JSON.stringify({ tool: null });
	}
	// Study-set generation asks for JSON over the passages.
	if (
		system.includes('You write a multiple-choice quiz') ||
		system.includes('You write flashcards') ||
		system.includes('You write the script of a spoken conversation')
	) {
		reply = studyReply(system, text);
	}
	// Report generation asks for Markdown that cites the passages.
	if (system.includes('You write reports using only the passages below')) {
		const passage = firstPassage(text);
		reply = `## Summary\nBowerbirds collect bottle caps${passage ? ` [[${passage.label}|${passage.quote}]]` : ''}.`;
	}
	if (!stream) {
		response.writeHead(200, { 'Content-Type': 'application/json' });
		response.end(JSON.stringify({ choices: [{ index: 0, message: { role: 'assistant', content: reply }, finish_reason: 'stop' }] }));
		return;
	}
	response.writeHead(200, { 'Content-Type': 'text/event-stream' });
	const send = (delta, finish = null) =>
		response.write(`data: ${JSON.stringify({ choices: [{ index: 0, delta, finish_reason: finish }] })}\n\n`);
	if (model.includes('thinker')) {
		// Long enough for a test to see the thinking before the answer takes its place.
		send({ reasoning_content: 'The question is about the first passage. ' });
		await pause(1500);
		send({ reasoning_content: 'A short quote from it will do.' });
		await pause(1500);
	}
	for (const word of reply.split(/(?<= )/)) send({ content: word });
	send({}, 'stop');
	response.end('data: [DONE]\n\n');
}

createServer((request, response) => {
	const { pathname } = new URL(request.url, `http://${host}`);
	if (request.method === 'GET' && pathname === '/v1/models') {
		response.writeHead(200, { 'Content-Type': 'application/json' });
		response.end(JSON.stringify({ data: MODELS.map((id) => ({ id })) }));
	} else if (request.method === 'POST' && pathname === '/v1/chat/completions') {
		chat(request, response).catch((e) => response.destroy(e));
	} else if (pathname === '/asked') {
		if (request.method === 'DELETE') asked = [];
		response.writeHead(200, { 'Content-Type': 'application/json' });
		response.end(JSON.stringify(asked));
	} else {
		response.writeHead(404).end();
	}
}).listen(port, host);
