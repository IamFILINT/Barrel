// The conversation on a notebook page: its saved turns, the answer being
// written, and the notebook's other conversations.

import { tick } from 'svelte';
import { replaceState } from '$app/navigation';
import { page } from '$app/state';
import {
	api,
	ask,
	describe,
	markdownOf,
	type ChatSummary,
	type Reading,
	type Turn,
	type WebSource,
	type WebWarning,
	type SearchScope,
	type ResearchDepth
	} from '#lib/api.ts';
import type { Notices } from '#lib/notices.svelte.ts';
import type { ResearchEvidence } from '#lib/research-trace.ts';

/** The question box, as far as the conversation uses it. */
type QuestionBox = { restore: (question: string) => void; forget: (question: string) => void; focus: () => void };

export const scroller = () => document.scrollingElement ?? document.documentElement;

/** A new conversation id the server will use. Ids are URL-safe and sorted by age. */
function newChatId(): string {
	const random =
		globalThis.crypto?.randomUUID?.().replaceAll('-', '') ??
		Math.random().toString(36).slice(2) + Math.random().toString(36).slice(2);
	return `${Date.now().toString(36)}-${random.slice(0, 16)}`;
}

/** One question in flight. Its stream, state, and partial answer are its own. */
export type LiveRequest = {
	id: string;
	turn: Turn;
	question: string;
	scope: SearchScope;
	depth: ResearchDepth;
	error: string | null;
	stopped: boolean;
	reading: Reading | null;
	thinking: string;
	/** Web-search queries the model wrote, once it searched. */
	queries: string[];
	/** Pages the search read, until the answer cites them as sources. */
	sites: string[];
	/** The pages read, with titles and letters, until the answer is saved. */
	webSources: WebSource[];
	/** Notes, past conversations, and study sets added as context. */
	context: string[];
	/** What the web search failed to get, once the server says. */
	warnings: WebWarning[];
	/** Notebook tools the assistant proposed or ran for this request. */
	tools: { name: string; args: unknown; result: unknown }[];
	since: number;
	controller: AbortController;
};

let nextRequest = 0;

/** Brings a new question to the top of the screen, so its answer is read
 * from its first line as it arrives, not chased from the bottom. */
function revealQuestion() {
	tick();
	document.querySelector('main .turn:last-of-type .question')?.scrollIntoView({ block: 'start' });
}

export class Conversation {
	turns = $state<Turn[]>([]);
	chats = $state<ChatSummary[]>([]);
	/** The conversation on the page; null until its first question is asked. */
	chat = $state<string | null>(null);

	/** Every question still in flight, in submission order. */
	live = $state<LiveRequest[]>([]);
	readonly busy = $derived(this.live.some((r) => !r.error && !r.stopped));

	/** Notes made from answers, by the answer's time, so the answer can open its note. */
	savedNotes = $state(new Map<number, string>());
	/** A question was asked on this page, so the newest turn keeps a screen's height. */
	askedHere = $state(false);

	/** Evidence observed this session, by saved turn time. Never inferred on reload. */
	traces = $state(new Map<number, ResearchEvidence>());
	/** Tool calls observed this session, by saved turn time. */
	toolCards = $state(new Map<number, { name: string; args: unknown; result: unknown }[]>());

	#slug: () => string;
	#notices: Notices;
	#box: () => QuestionBox | undefined;
	#onempty: () => void;
	#onnote: () => Promise<void>;
	#excluded: () => string[];

	constructor(options: {
		slug: () => string;
		notices: Notices;
		/** The question box, once it is on the page. */
		box: () => QuestionBox | undefined;
		/** The page went back to a conversation with no turns. */
		onempty: () => void;
		/** An answer was saved as a note. */
		onnote: () => Promise<void>;
		/** Current chat-level excluded source IDs. */
		excluded: () => string[];
	}) {
		this.#slug = options.slug;
		this.#notices = options.notices;
		this.#box = options.box;
		this.#onempty = options.onempty;
		this.#onnote = options.onnote;
		this.#excluded = options.excluded;
	}

	ask = async (question: string, scope: SearchScope = 'hybrid', depth: ResearchDepth = 'quick') => {
		// A conversation id is fixed before the first request, so questions
		// submitted while it is still answering land in the same conversation.
		if (!this.chat) this.chat = newChatId();
		// A stopped or failed answer stays on screen until the next question
		// replaces it, so the box starts from a clean slate.
		this.live = this.live.filter((r) => !r.stopped && !r.error);
		const chat = this.chat;
		const controller = new AbortController();
		const request: LiveRequest = {
			id: `ask-${Date.now().toString(36)}-${nextRequest++}`,
			turn: {
				ts: 0,
				question,
				model: '',
				pieces: [],
				citations: [],
				timings: { request_ms: 0, first_token_ms: null, total_ms: 0 },
				deep: depth === 'deep' || depth === 'comprehensive'
			},
			question,
			scope,
			depth,
			error: null,
			stopped: false,
			reading: null,
			thinking: '',
			queries: [],
			sites: [],
			webSources: [],
			context: [],
			warnings: [],
			tools: [],
			since: Date.now(),
			controller
		};
		// `this.live` holds a proxy of the object, so mutate and compare that.
		this.live.push(request);
		const live = this.live[this.live.length - 1];
		const stillLive = () => this.live.some((r) => r.id === live.id);
		this.#notices.announcement = '';
		this.askedHere = true;
		revealQuestion();
		const activeRequest = () => stillLive() && !live.error && !live.stopped && !controller.signal.aborted;
		const fail = (message: string) => {
			if (!activeRequest()) return;
			live.error = message;
			this.#box()?.restore(question);
		};
		try {
			await ask(
				this.#slug(),
				chat,
				question,
				scope,
				depth,
				{
					passages: (r) => {
						if (!activeRequest()) return;
						live.reading = r;
						this.chat = r.chat;
					},
					thinking: (text) => { if (activeRequest()) live.thinking += text; },
					text: (text) => {
						if (!activeRequest()) return;
						const last = live.turn.pieces.at(-1);
						if (last && 'text' in last) last.text += text;
						else live.turn.pieces.push({ text });
					},
					cite: (citation) => {
						if (!activeRequest()) return;
						live.turn.citations.push(citation);
						live.turn.pieces.push({ cite: live.turn.citations.length - 1 });
					},
					done: (saved) => {
						if (!activeRequest()) return;
						const trace: ResearchEvidence = {
							scope: live.scope, depth: live.depth, reading: live.reading,
							queries: [...live.queries], sites: [...live.sites], context: [...live.context],
							warnings: [...live.warnings]
						};
						const traces = new Map(this.traces);
						traces.set(saved.ts, trace);
						if (traces.size > 100) {
							const oldest = traces.keys().next().value;
							if (oldest !== undefined) traces.delete(oldest);
						}
						this.traces = traces;
						if (live.tools.length) {
							const cards = new Map(this.toolCards);
							cards.set(saved.ts, live.tools.map((t) => ({ ...t })));
							this.toolCards = cards;
						}
						this.live = this.live.filter((r) => r.id !== live.id);
						this.turns.push(saved);
						if (page.url.searchParams.get('c') !== this.chat) {
							replaceState(`${page.url.pathname}?c=${encodeURIComponent(this.chat ?? '')}`, page.state);
						}
						api.chats(this.#slug()).then((list) => (this.chats = list));
						const missing = saved.citations.filter((c) => !c.verified).length;
						this.#notices.announcement = saved.citations.length
							? `Answer ready, with ${saved.citations.length} citations${missing ? `, ${missing} not found in the sources` : ''}.`
							: 'Answer ready.';
					},
					followups: ({ ts, follow_ups }) => {
						if (controller.signal.aborted || this.chat !== chat) return;
						const turn = this.turns.find((t) => t.ts === ts);
						if (!turn) return;
						turn.follow_ups = follow_ups;
						this.turns = this.turns.slice();
					},
					web_search: ({ queries }) => {
						if (activeRequest()) live.queries = [...new Set([...live.queries, ...queries])];
					},
					web_sources: ({ sites, sources }) => {
						if (!activeRequest()) return;
						live.sites = [...new Set([...live.sites, ...sites])];
						live.webSources = [...new Map([...live.webSources, ...(sources ?? [])].map((source) => [source.id, source])).values()];
					},
					context: ({ items }) => {
						if (activeRequest()) live.context = [...new Set([...live.context, ...items])];
					},
					tool: (payload) => {
						if (activeRequest()) live.tools.push({ name: payload.name, args: payload.args, result: payload.result });
					},
					web_error: (warning) => {
						if (activeRequest() && !live.warnings.some((w) =>
							w.stage === warning.stage && w.status === warning.status && w.message === warning.message
						)) live.warnings.push(warning);
					},
					error: fail
				},
				controller.signal,
				this.#excluded()
			);
			if (stillLive() && !live.error && !live.stopped) {
				fail('The answer broke off before it finished.');
			}
		} catch (e) {
			if (!controller.signal.aborted) fail(describe(e));
		} finally {
			// A failed or stopped answer stays on screen until the next
			// question replaces it; only a finished one leaves the live list.
			if (stillLive() && !live.error && !live.stopped) {
				this.live = this.live.filter((r) => r.id !== live.id);
			}
		}
	};

	retry = (request: LiveRequest) => {
		this.#box()?.forget(request.question);
		this.live = this.live.filter((r) => r.id !== request.id);
		this.ask(request.question, request.scope ?? 'hybrid', request.depth ?? 'quick');
	};

	/** Stops one request, or every request still writing when none is named. */
	stop = (request?: LiveRequest) => {
		for (const r of request ? [request] : this.live) {
			if (r.error || r.stopped) continue;
			r.stopped = true;
			r.controller.abort();
		}
	};

	open = async (id: string) => {
		if (this.live.length) this.stop();
		this.live = [];
		this.traces = new Map();
		this.askedHere = false;
		try {
			this.turns = await api.turns(this.#slug(), id);
			this.chat = id;
			replaceState(`${page.url.pathname}?c=${encodeURIComponent(id)}`, page.state);
			await tick();
			scroller().scrollTop = 0;
		} catch (e) {
			this.#notices.failed(e);
		}
	};

	startNew = async () => {
		if (this.live.length) this.stop();
		this.live = [];
		this.traces = new Map();
		this.askedHere = false;
		this.chat = null;
		this.turns = [];
		replaceState(page.url.pathname, page.state);
		scroller().scrollTop = 0;
		this.#box()?.focus();
		this.#onempty();
	};

	remove = async () => {
		if (!this.chat) return;
		try {
			await api.deleteChat(this.#slug(), this.chat);
			this.chats = await api.chats(this.#slug());
			await this.startNew();
		} catch (e) {
			this.#notices.failed(e);
		}
	};

	/** Saves an answer as a note. Resolves to an error message, or null once saved. */
	/** Saves a page a web search cited, so it joins the notebook's sources
	 * with a letter of its own. Resolves to an error message, or null. */
	saveWebSource = async (url: string): Promise<string | null> => {
		try {
			await api.addUrl(this.#slug(), url);
			await this.#onnote();
			this.#notices.announcement = 'Saved to sources.';
			return null;
		} catch (e) {
			return describe(e);
		}
	};

	saveAnswer = async (turn: Turn): Promise<string | null> => {
		try {
			const note = await api.createNote(this.#slug(), turn.question, markdownOf(turn.pieces, turn.citations));
			this.savedNotes.set(turn.ts, note.id);
			this.savedNotes = new Map(this.savedNotes);
			await this.#onnote();
			this.#notices.announcement = 'Saved to notes.';
			return null;
		} catch (e) {
			return describe(e);
		}
	};
}
