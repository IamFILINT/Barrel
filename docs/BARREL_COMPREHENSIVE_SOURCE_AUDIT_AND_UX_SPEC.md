# Barrel — Comprehensive Source Audit, Product Diagnosis, and Perplexity-Inspired UX Specification

> **Document role:** Canonical consolidated product/engineering brief for the next Barrel UX evolution.  
> **Repository:** IamFILINT/Barrel  
> **Audit baseline:** main branch, inspected 2026-12-11  
> **Scope:** repository structure, Rust workspace, Svelte UI, API routes, retrieval/search, notebook features, tests, CI, documentation drift, and public UX references.  
> **Primary direction:** adopt Perplexity-inspired interaction patterns while preserving Barrel's existing Claude-inspired visual theme, retain the full existing NotebookLM-style notebook workflow, and make the assistant genuinely able to use notebook capabilities rather than merely displaying them elsewhere.  
> **Change policy:** this is a new document. Existing documentation and source files must remain untouched unless the owner separately requests a specific edit.

---

# Part I — Executive direction

## 1. The product we are building

Barrel should become a **Perplexity-style research and answer workspace with NotebookLM-grade persistent knowledge capabilities**.

This is a product evolution, not a product replacement.

The user-facing experience should feel like a fast, clean, search-first answer engine:

- a global Search/New Thread entry point;
- a left navigation sidebar;
- a large, capable composer;
- a readable conversational thread;
- compact user-message bubbles;
- direct answers with inline citations;
- visible source cards and research activity;
- follow-up prompts;
- quick access to history, library, notebooks, and settings;
- responsive desktop, tablet, and phone layouts.

The product's underlying capabilities should retain the notebook model:

- notebooks and persistent local source collections;
- PDF, Word, EPUB, Markdown, text, web, YouTube, and audio/video ingestion;
- OCR and local transcription;
- keyword and semantic retrieval;
- source inclusion/exclusion;
- verified citations and source passage inspection;
- saved conversations and notes;
- reports and notebook guides;
- flashcards, quizzes, mind maps, tables, slides, infographics, and audio overviews;
- local exports and persistent study progress.

The defining interaction should be:

> Ask a question first. Choose or inherit the evidence scope. Get an answer with inspectable sources. Continue the conversation. Save useful findings into a notebook. Turn those findings into study material or documents.

Do not make the user enter a complex notebook-management workflow before they can ask a question. Do not remove notebooks to make the home page simpler.

## 2. The three core experiences

Barrel should make three request scopes explicit.

### 2.1 Web Search

A question answered from fresh web evidence.

- Search the web for the question.
- Read and extract candidate pages.
- Show the sources used and their status.
- Cite web evidence.
- Keep the search thread in history.
- Offer an explicit action to import selected pages into a notebook.
- Do not silently turn every temporary search result into a permanent notebook source unless the user has chosen that behavior.

### 2.2 Notebook

A question answered from the active notebook's selected sources and supported notebook context.

- Retrieve relevant source passages.
- Respect globally excluded and chat-excluded sources.
- Show which sources were searched.
- Cite source passages.
- Allow the user to open the exact source location.
- Where implemented, retrieve notes, previous conversations, and selected study artifacts too.
- Do not claim that notes or study sets were considered unless the backend actually included them.

### 2.3 Hybrid

A question answered using both notebook evidence and fresh web evidence.

- Run notebook retrieval and web research as separate, inspectable operations.
- Preserve provenance for every passage.
- Label web and notebook evidence distinctly.
- Cite both types in one coherent citation UI.
- Let the user import useful web pages into the notebook.
- Explain if either evidence source failed or returned partial results.

**Critical rule:** Web / Notebook / Hybrid must be real request modes, not decorative composer toggles. If a mode is not implemented end-to-end, mark it unavailable or omit it until it works.

## 3. The main diagnosis

The current repository already has substantial notebook, retrieval, research, and study functionality. The main problem is not that Barrel lacks all of NotebookLM's features. The problem is that these capabilities are spread across different routes and backend operations, while Chat is primarily a source-grounded RAG pipeline rather than a general-purpose notebook agent.

The user-facing complaint has two distinct causes:

1. **UX integration gap:** the application does not yet present the product as one coherent Perplexity-like research workspace. General chat, notebook contents, search, source management, reports, and study tools are separate surfaces.
2. **Capability integration gap:** most notebook operations are not exposed as tools that the chat assistant can discover and execute. Having an API endpoint or a separate pane does not mean Chat can call that feature.

The web search complaint also has multiple causes: provider fragility, model-driven search decisions, weak diagnostics, and errors that are intentionally swallowed so the answer can continue without web evidence.

The redesign must address all three problems: visual UX, workflow integration, and backend reliability.

---

# Part II — Repository audit

## 4. Audit method and scope

The repository tree at the audit baseline contains 312 tracked files. The review covered:

- root manifests, README, architecture and contribution documentation;
- Rust workspace manifests and core/server/desktop/speech/CLI module structure;
- core ingestion, document parsing, chunking, indexing, embedding, retrieval, search, citation, web, export, study, and model-client paths;
- Axum route registration and server handlers;
- SvelteKit routes, shared components, API client, conversation state, localization, themes, and styling;
- Playwright tests and Rust test inventories;
- GitHub Actions workflows for CI, Android, release, security, and Pages;
- existing project specification and its status statements;
- public Perplexity and ChatGPT interface documentation and recent UI references.

Binary icons, generated platform assets, lockfile contents, and third-party license payloads were inventoried but are not treated as product behavior. The review is a static repository/code-path review; it is not a claim that every runtime scenario was executed on a physical Android device. No local build or test was run.

### 4.1 Status vocabulary used in this document

| Status | Meaning |
|---|---|
| Implemented in source | A code path exists and its behavior is visible in the inspected source. |
| Covered by automated test | A test explicitly exercises the behavior. |
| Partially integrated | Some layers exist, but the complete user workflow is not connected. |
| Fragile / unreliable | The implementation exists but has a concrete reliability weakness. |
| Missing from Chat | The feature exists elsewhere but Chat cannot invoke it as a tool/action. |
| Unverified at runtime | Code exists, but live provider/device behavior was not established in this review. |
| Product target | Required future behavior, not a claim of current implementation. |

Do not promote a feature from "implemented in source" to "working in production" without the relevant automated or device evidence.

## 5. Repository architecture

### 5.1 Workspace

The Rust workspace has five crates:

| Crate | Responsibility |
|---|---|
| crates/core | Notebook model, file ingestion, extraction, OCR, chunking, index, embeddings, retrieval, citations, model requests, web search/fetch, reports, study structures, and exports. |
| crates/server | Axum HTTP API, request streaming, notebook operations, background jobs, settings, chat, research, notes, study and speech routes. |
| crates/desktop | Tauri desktop and Android integration; embeds/serves the UI and starts the local server. |
| crates/speech | Local transcription and text-to-speech support, including Whisper/Kokoro workflows. |
| crates/cli | Command-line notebook/source/chat/search operations. |

The root workspace is Rust 2024, with the toolchain version pinned in rust-toolchain.toml. The UI is a Svelte 5 / SvelteKit / TypeScript application under ui/.

### 5.2 Main data flow

The current architecture can be summarized as:

1. UI route calls the typed-ish API wrapper in ui/src/lib/api.ts.
2. The local Axum server validates the request and resolves the notebook.
3. Core opens the notebook folder and its SQLite index.
4. Source extraction/chunking/indexing prepares the local knowledge base.
5. Retrieval selects passages and source metadata.
6. The model client sends the question, relevant history, and selected context to the configured model endpoint.
7. The server streams events to the UI.
8. The completed answer, citations, timings, and request metadata are saved to the notebook's chat JSONL.
9. Notes, reports, study sets, and exports use separate routes and persistence paths.

This is a strong local-first foundation. The missing layer is a shared research/request orchestrator that can combine the capabilities without pretending every operation is a chat tool already.

### 5.3 Local persistence model

The notebook is a folder-based data container. The code uses files/folders for:

- notebook.toml — notebook metadata and source definitions;
- sources/ — original source files;
- .bowerbird/index.sqlite — derived index/cache;
- notes/ — Markdown notes;
- chats/ — JSONL conversations;
- studio/ — structured study artifacts and generated items;
- guide.json — generated notebook overview;
- OCR/transcript sidecar files and extracted figures/images.

The export code intentionally includes plain user data and excludes derived cache/temp files. Preserve this model and existing notebooks. Any new research-session cache or artifact storage must be versioned and backward-compatible.

### 5.4 Network boundaries

The current system has separate network paths:

- model inference through the built-in endpoint or supported custom model-server/provider paths;
- web search through DuckDuckGo or a user-configured SearXNG instance;
- web-page fetching and image fetching;
- YouTube captions/playlist metadata;
- model/asset downloads for embeddings, OCR, transcription, and voice generation.

Do not collapse these into one undifferentiated "internet" toggle. Each path has different data, security, and privacy implications.

---

## 6. Frontend and current UX audit

### 6.1 Routes

| Route | Current responsibility | UX observation |
|---|---|---|
| / | General chat using a persistent special notebook slug | A simple chat landing, not a global Perplexity-style workspace shell. |
| /library | Notebook library and cross-library search | Separate destination, no unified sidebar shell. |
| /n/[slug] | Full notebook workspace | Rich but dense, with multiple panes, drawers, sheets, and dialogs. |
| /n/[slug]/slides/[id] | Slide artifact view | Separate generated-artifact route. |
| /n/[slug]/map/[id] | Mind-map artifact view | Separate generated-artifact route. |
| /n/[slug]/infographic/[id] | Infographic artifact view | Separate generated-artifact route. |
| /settings | Global settings | Search backend, model/provider, theme/language and other settings. |

The redesign should preserve these route semantics and deep links. It may change the shell and internal component layout, but must not break URLs to existing notebooks, sources, notes, conversations, maps, slides, or infographics.

### 6.2 General chat page

The general chat route:

- uses a special chat notebook slug and localStorage key;
- loads notebook sources into the general chat context;
- has a masthead with Barrel logo, History, Library, language and theme controls;
- shows a centered greeting and suggestion chips when empty;
- renders turns in the main column;
- displays a source strip above the composer when sources exist;
- opens chat history in a dialog;
- opens source management through AddSources;
- uses a sticky composer dock.

**Observed UX gap:** history is modal/dialog based rather than persistent navigation; there is no global left sidebar; there is no clear per-question Web / Notebook / Hybrid scope selector; search and notebook library feel like separate destinations.

**Important semantic detail:** general chat is not currently a fully independent search service. It is backed by a special notebook in the same notebook storage model. Web pages fetched by auto-search can become sources in that notebook.

### 6.3 Notebook workspace

The notebook route:

- loads notebook metadata and source list;
- owns a Conversation instance;
- owns separate study/report/addition state managers;
- presents Contents with Sources, Study, Notes, and Conversations;
- opens source, note, study, and search panes through sheet/drawer/pane state;
- uses responsive breakpoints around 959px and 1240px;
- polls notebook state periodically to update background indexing/OCR/transcription progress;
- includes notebook guide, research, source management, notes, reports, study, audio, and artifact workflows.

**Observed UX gap:** the notebook is powerful but pane-heavy. A user can perceive it as a different product from the general chat page. The redesign should use the same thread and composer visual language everywhere, with notebook-specific context in a right panel on desktop and a drawer/sheet on mobile.

### 6.4 Composer

The shared Composer currently accepts:

- sourceCount;
- busy state;
- optional thinking level and thinking callback;
- onask(question, deep);
- onstop();
- optional onsource().

It owns a question string and a boolean deep toggle. It grows a textarea and handles keyboard submission.

**What it does not currently expose:** explicit Web / Notebook / Hybrid mode, per-turn source scope, selected source chips inside the input itself, web-vs-notebook routing, or a general tools menu.

The Composer should evolve, but its existing keyboard, draft restoration, stop, source-dialog, and thinking controls must be preserved.

### 6.5 Answer/thread components

Turn.svelte already supports:

- streamed answer text;
- citations and unverified citation status;
- model/timing metadata;
- follow-up suggestions;
- saving an answer to a note;
- stop/retry/error states;
- a compact display of web search queries and fetched sites;
- optional model thinking display;
- figures and rich content.

This is a good base. The redesign should improve hierarchy and make research activity/source provenance clearer rather than replacing answer rendering wholesale.

### 6.6 Existing UI component inventory

Preserve and evaluate these components before introducing replacements:

- Composer, Turn, WebSources, CitedText, Rich, FigureImage;
- Contents, NotebookHeading, SearchPane, SourcePane, NotePane, StudyPane;
- AddSources, DropZone, OcrScriptForm;
- Guide, DraftPane, ReportDialog, StudyDialog, StyleDialog, TableDialog;
- AudioOverview, MergeNotesDialog;
- Dialog, Sheet, Choice, SignIn;
- ThemeSwitch, LanguageSwitch, Logo, Mark.

Do not delete components simply because the new layout is cleaner. Verify callers, props, events, persistence and keyboard behavior first.

### 6.7 Visual language — preserve the existing Claude-inspired theme

**Non-negotiable product decision:** the current Barrel visual theme is intentionally retained. The owner likes its Claude-inspired appearance. The UX redesign must not replace, flatten, recolor, or rebrand this visual identity to imitate Perplexity or ChatGPT.

Preserve the existing visual system as the baseline:
- current light and dark themes, including their warm paper/ink character;
- current color tokens, accent colors, surface/background relationships, borders, shadows and contrast hierarchy;
- current typography choices, including Literata Variable and the existing editorial/reading character;
- current component styling, spacing personality, radii, icon treatment and motion language wherever they are not usability blockers;
- current theme switching and theme persistence behavior.

The earlier recommendation to move to a sans-serif-first interface, neutralize the surfaces, or replace the current theme is superseded by this explicit product decision. Do not implement those visual changes as part of the Perplexity-inspired UX work.

**What should change is the information architecture and interaction design, not the brand skin.** Improve:
- global navigation and the shared application shell;
- sidebar, library, recent threads and notebook navigation;
- search-first landing and composer capabilities;
- Web / Notebook / Hybrid scope selection and its real backend behavior;
- thread hierarchy, answer readability and compact user-message presentation;
- source cards, citation inspection and research activity;
- responsive layouts, mobile navigation, accessibility and keyboard behavior.

New components must consume the existing design tokens and match the current Barrel theme. Reuse existing components and styles before introducing new ones. If a component needs a new visual treatment for clarity, make the smallest compatible adjustment and document why. Do not introduce a second, competing design system.

**Acceptance rule:** a user familiar with the current Barrel app should recognize the same visual identity immediately after the UX redesign. The app should feel structurally more like a modern research/search workspace while still looking and feeling like the current Claude-inspired Barrel.

### 6.8 Localization

The current language type and dictionaries support English and Persian only. The code detects Persian device language and sets RTL for Persian.

The README claims eleven languages. This is a documentation mismatch unless other translation support exists outside the inspected localization layer.

The redesign must:
- preserve Persian RTL and English LTR;
- use logical CSS properties;
- flip directional icons where appropriate;
- avoid fixed left/right assumptions;
- test mobile layout with long Persian strings;
- not claim additional supported languages until real dictionaries and QA exist.

---

## 7. Backend/API audit

### 7.1 Route map

The Axum router currently exposes the following main route families:

| Route family | Operations |
|---|---|
| /settings | Read/update settings, test model, list models |
| /search | Search across the notebook library |
| /notebooks | List/create notebooks |
| /notebooks/{slug} | Read, rename, delete notebook |
| /notebooks/{slug}/search | Search passages, notes, chats in one notebook |
| /notebooks/{slug}/sources/* | Add files/URL/text, update/remove/reread, inspect source, passage, outline, file, image |
| /notebooks/{slug}/ask | Stream a chat answer |
| /notebooks/{slug}/chats/* | List/read/delete/export conversations |
| /notebooks/{slug}/notes/* | List/read/create/update/delete/merge notes, convert note to source |
| /notebooks/{slug}/reports | Stream a report into a note |
| /notebooks/{slug}/research | Generate web queries and return candidate pages |
| /notebooks/{slug}/guide | Read/write notebook overview |
| /notebooks/{slug}/studio/* | Generate/read/delete study artifacts, review cards, record quiz attempts, export slides/audio |
| /login | Local server sign-in |

This is substantial API coverage. The main missing piece is not an absence of endpoints; it is the lack of a shared assistant tool layer that exposes the appropriate subset to Chat.

### 7.2 Chat request schema

The current chat request includes:

- question;
- deep boolean;
- optional chat ID;
- excluded source IDs.

It does not carry a first-class scope enum such as Web / Notebook / Hybrid, a research depth enum, a set of requested tools, or a typed request-context snapshot ID.

The next API evolution should add explicit scope/context fields with backward-compatible defaults and tests. Do not infer a mode from UI labels or from the existence of sources.

### 7.3 Chat pipeline

The current request path is broadly:

1. validate non-empty question;
2. open notebook and verify usable sources;
3. load up to three prior exchanges;
4. build search text, including the prior question for short follow-ups;
5. sync/open the source index;
6. detect a cross-language question if needed;
7. optionally run automatic web search;
8. optionally translate the retrieval query;
9. if Deep is selected, ask the model to select source sections;
10. gather source passages;
11. assemble a source outline and passage prompt;
12. stream one answer model request;
13. resolve/check citations;
14. save the completed turn;
15. generate follow-up questions separately.

This is a good RAG answer pipeline, but it is not a tool-using agent runtime.

### 7.4 No general tool-calling loop

In core ask.rs, the answer is sent through one streaming chat call with no tools supplied to the provider. The model receives a system prompt and a user prompt containing selected passages; it does not request a registered tool, wait for its result, and continue a multi-step interaction.

Therefore, the current Chat cannot generally do things such as:
- search notes as a tool;
- inspect a previous conversation as a tool;
- create flashcards or a quiz by invoking the studio API;
- create a report or note through a structured assistant action;
- import selected web pages through a confirmed tool action;
- perform multi-step research with planning and tool results.

Some actions exist as separate UI/API workflows. That is not the same as Chat having them available.

### 7.5 History window

The model receives only the last three saved exchanges. The full conversation remains stored and visible, but older context is not automatically summarized or retrieved for the next model call.

Future improvement:
- keep recent turns verbatim;
- summarize older turns into a compact conversation memory;
- retrieve relevant older turns when needed;
- retain citations/source references in the summary;
- do not send the entire chat history on every request.

### 7.6 Concurrent chat

Concurrent chat is implemented in the UI and backend:

- each live request has its own ID, AbortController, partial turn, error, timing, citations, and web activity state;
- multiple requests can stream independently;
- stop can target one request;
- completed answers are appended under a notebook lock;
- tests cover two simultaneous questions and failure isolation.

Preserve this. Do not add a single global "busy" lock that serializes requests. Any new tool/research runtime must be request-scoped and cancellation-aware.

A remaining product/engineering improvement is to persist enough request metadata to explain which scope, selected sources, and research operations produced each answer. Do not silently mutate a running request's context when the user changes the composer selection.

---

# Part III — The reported failures

## 8. Web Search: root-cause analysis

The user reports that Web Search is not reliably working. The source shows several independent failure points.

### 8.1 Default provider is DuckDuckGo HTML/Lite

The search backend enum defaults to DuckDuckGo. SearXNG is optional and requires a user-configured base URL.

The current DuckDuckGo code:
- builds an HTML/Lite URL with the query as a URL parameter;
- sends HTTP GET requests;
- parses HTML by splitting on CSS class strings;
- tries a second page when the first parser finds no results;
- returns an error if it sees the refusal marker.

Current SearXNG documentation describes the DuckDuckGo HTML and Lite no-JavaScript forms as POST form submissions. It also documents browser-like Sec-Fetch headers, a Referer, Content-Type, and bot-blocking behavior. That makes the current GET-based HTML/Lite implementation a concrete protocol mismatch and a strong likely cause of intermittent failures. It should be treated as a high-priority defect, not merely a UI issue.

Reference: https://docs.searxng.org/dev/engines/online/duckduckgo.html

Do not assume changing GET to POST alone is sufficient. Implement the actual current request contract, session/form fields, headers, parsing, and fallback behavior, then verify with fixtures and an optional live smoke test.

### 8.2 HTML parsing is brittle

The current DDG parser uses string splitting and assumes particular markup/class/attribute layouts. It can fail when:
- class order changes;
- attributes use single quotes;
- result markup changes;
- a refusal/challenge page is returned;
- the snippet appears in a different element;
- redirect links change shape.

The existing fixture tests are useful, but they only prove the parser works against those fixtures. Add captured sanitized fixtures for success, empty results, refusal, malformed markup, redirect URLs, and changed attributes.

Prefer a maintained provider adapter or a structured JSON endpoint where permitted and stable. If HTML parsing remains, isolate it behind a provider adapter and keep its fixtures current.

### 8.3 Search query generation can silently produce no queries

The model is asked to decide whether web search is needed and generate queries. The JSON parser falls back to an empty list if the response cannot be parsed.

For automatic chat search, an empty list means no search. There is no deterministic fallback to the user's original question when the helper reply is malformed.

The explicit research endpoint behaves differently: its query generator falls back to the original question when the model returns no usable query. Automatic chat search does not.

Required fix:
- validate the generated JSON;
- reject malformed/empty output as a distinct helper failure;
- fall back to the original question for eligible Web/Hybrid requests;
- retain the model's no-search decision only when it is a valid explicit decision;
- distinguish "no search needed" from "search planning failed."

### 8.4 Search decision uses titles, not document contents

The automatic search decision receives the titles of user-owned uploaded documents. It does not receive a coverage summary or actual retrieved passages.

A title can make a model think a notebook covers a question even when the document's relevant answer is absent. Conversely, a useful document may have an uninformative title.

Required fix:
- decide scope from actual retrieval coverage, not only source titles;
- run notebook retrieval first for Notebook/Hybrid;
- if coverage is weak, search the web when allowed;
- allow an explicit user Web mode to bypass the model's no-search decision;
- expose the decision and reason in the activity trace.

### 8.5 Individual provider errors are swallowed

In chat web search:
- per-query search results are collected with Result::ok filtering;
- per-page fetch errors are discarded;
- the caller ignores add_web_sources errors and proceeds to answer.

This intentionally allows an answer to continue without web sources, but it also hides why search did not happen. The UI can appear to have answered normally even though the web search failed.

Required fix:
- retain partial successes and individual errors;
- emit typed events for planning, provider search, fetch, no-results, partial-results, failure, and completion;
- show a visible warning when the user selected Web or Hybrid and web evidence could not be obtained;
- never present a no-web answer as a successful web-grounded answer;
- keep Notebook-only answers available if Web fails in Hybrid mode, but label the partial result accurately.

### 8.6 Error messages are stale/inaccurate

The generic provider error handler includes an API-key error message for 401/403, while the supported search providers are DuckDuckGo and SearXNG and the search settings state that neither requires a user API key.

The DuckDuckGo refusal message also mentions adding a search API key, although the current backend enum has no API-key search provider.

Update the messages to match actual configuration:
- DuckDuckGo blocked/refused;
- SearXNG URL invalid/unreachable;
- SearXNG JSON format disabled;
- rate limited;
- timeout;
- parser changed/no readable results;
- query planning failed;
- page fetch failed.

Do not send users to a nonexistent API-key setting.

### 8.7 Live DDG validation is not actually exercised by CI

The search module contains a live DuckDuckGo test gated by BOWERBIRD_LIVE=1. The CI workflow sets BOWERBIRD_LIVE=1 only on a test command filtered to the embedding-model-download test. That filter does not run the live DDG unit test.

The integration test in crates/core/tests/live.rs is also skipped during ordinary CI unless the environment variable is set for that test run.

Therefore, current green CI does not establish that the live DDG provider works.

Required fix:
- add deterministic mocked HTTP contract tests to normal CI;
- add a separate scheduled or manually dispatched live search smoke test;
- do not make flaky external DDG availability a required PR check;
- publish the live smoke result as an artifact/log with provider status;
- ensure the actual DDG test is selected when the live workflow is run.

### 8.8 Search results are permanently imported during automatic chat search

The current automatic chat flow fetches web results and adds fetched pages to the active notebook's sources, then syncs the source index.

That enables citation and retrieval through the existing notebook pipeline, but it also conflates:
- temporary evidence used for one answer;
- pages the user intentionally imported into the notebook;
- permanent notebook sources.

For a Perplexity-like workflow, these should be distinct.

Target architecture:
- store fetched web pages in a request-scoped or research-session cache;
- cite them in the current answer;
- let the user explicitly save/import selected pages into the active notebook;
- deduplicate on import;
- preserve provenance and fetched timestamp;
- allow an explicit setting for legacy auto-import behavior only if necessary.

Do not break old notebooks or existing saved web sources.

### 8.9 Search reliability acceptance criteria

- [ ] Web mode always attempts a web search unless the user cancels or a hard validation error occurs.
- [ ] Hybrid mode attempts notebook retrieval and web search independently.
- [ ] Notebook mode does not silently perform web search.
- [ ] Malformed query-generation output has a deterministic fallback.
- [ ] Every provider failure is represented as a typed status.
- [ ] Partial success remains usable and visibly partial.
- [ ] Fetched page failures are visible in activity.
- [ ] Search results can be previewed before import.
- [ ] Temporary web evidence is not silently added to permanent notebook sources.
- [ ] DDG HTML/Lite request behavior matches the provider's current form contract.
- [ ] SearXNG JSON mode is validated.
- [ ] Parser fixtures cover normal, empty, malformed, and refusal pages.
- [ ] Mocked provider tests run in regular GitHub Actions CI.
- [ ] Live provider smoke tests run separately and are not required for every PR.

---

## 9. Notebook capabilities are not integrated into Chat

This is the most important functional distinction in the reported NotebookLM-like feature gap.

### 9.1 What Chat currently does

Chat:
- retrieves source passages from the source index;
- assembles a source outline and passage context;
- sends the prompt to the model;
- streams answer text and checked citations;
- saves the answer to chat history;
- supports follow-up prompts;
- can save an answer as a note;
- can use automatic web search when enabled;
- can run notebook Deep Search section selection.

### 9.2 What exists elsewhere

Separate API/UI paths exist for:
- notebook search over passages, notes, and previous chats;
- notes CRUD, merge, and conversion to a source;
- reports written into notes;
- notebook guide/overview generation;
- study-set generation;
- flashcard review and quiz attempts;
- mind maps, tables, slides, infographics, audio overview;
- exports and source operations.

### 9.3 What is missing from Chat

The assistant does not have a registered tool loop that lets it invoke those operations. The existence of a separate API endpoint or a panel does not make the operation available to the model.

The notebook search endpoint also has its own implementation:
- source passages use the index/retrieval path;
- notes and previous chats are scanned separately;
- note/chat search is a simple textual matching path, not the same hybrid semantic index as source passages;
- the chat answer path does not call this notebook search endpoint to add notes/chats to context.

The source index itself syncs notebook sources. It does not index notes, chats, or studio artifacts as source chunks.

### 9.4 Required product behavior

The redesigned Chat should support a contextual tools menu, but every action must be connected to a real backend operation.

Minimum useful read operations:
- search active notebook sources;
- search active notebook notes;
- search prior conversations;
- list notebook sources and inclusion state;
- read a selected source passage;
- inspect a study artifact;
- search the web;
- read a fetched web page.

Minimum useful write operations:
- save answer as a note;
- create a note from the conversation;
- create a report;
- generate flashcards;
- generate a quiz;
- create a mind map or table;
- import selected web pages into the notebook.

The assistant should not automatically create or delete durable artifacts without a user-visible action/confirmation. Read operations can be automatic when they match the selected scope.

### 9.5 Tool runtime requirements

Implement a typed, bounded runtime with:
- tool registry and JSON schemas;
- strict argument validation;
- notebook and source scope enforcement;
- per-request execution context;
- maximum tool iterations;
- timeouts;
- cancellation;
- structured activity events;
- clear tool result/error messages;
- no arbitrary shell or code execution;
- explicit confirmation for destructive or persistent mutations;
- provenance and citations carried through every tool result.

If the configured model endpoint does not support native function calling, use a strict structured action protocol with validation and server-side dispatch. Do not parse arbitrary free-form model prose with regular expressions and treat it as a command.

### 9.6 Context resolution

Build a shared context resolver for Notebook, Web, and Hybrid requests.

A request context should capture:
- request ID;
- thread/chat ID;
- notebook slug/ID, if present;
- scope;
- selected source IDs;
- excluded source IDs;
- retrieval results;
- web query IDs and fetched page IDs;
- notes/chat/study records read;
- model and reasoning profile;
- timestamps;
- cancellation state;
- citations/provenance.

The context should be a bounded snapshot for each request. Changing source selection after submission must not silently mutate a running request.

---

# Part IV — Preserve the existing NotebookLM feature set

## 10. Feature inventory and preservation matrix

The redesign must retain every currently implemented notebook workflow.

| Capability | Current code path / evidence | Required new UX |
|---|---|---|
| Notebook creation/list/rename/delete | notebook API and Library route | Global Library and sidebar |
| Local notebook storage | Notebook folder model | Keep local and portable |
| Source import | sources routes and AddSources | Composer attachment + notebook Add Source |
| PDF extraction | core PDF module | Source inspector and indexing status |
| DOCX/EPUB extraction | zipdoc modules | Same source flow |
| Markdown/text import | notebook/add | Same source flow |
| Web page import | web fetch/extract and source add | Preview, select, import |
| YouTube captions/playlists | youtube module and source import | Source type and transcript view |
| Audio/video transcription | speech module and server jobs | Processing status and transcript inspector |
| OCR scanned PDFs | OCR module and scans route | Page progress, error and retry |
| Figure extraction | web figures, PDF/ZIP docs | Inline figure rendering |
| Keyword search | SQLite FTS5/BM25 | Notebook search and chat retrieval |
| Semantic search | EmbeddingGemma vectors | Notebook search and chat retrieval |
| Hybrid retrieval | retrieval fusion | Notebook scope |
| Cross-language search | helper translation and retrieval | Preserve transparently |
| Source inclusion/exclusion | notebook state + chat excluded IDs | Composer scope and source panel |
| Checked citations | cite parser/verification | Inline citations and source inspector |
| Passage viewer | SourcePane and passage route | Citation opens exact location |
| Notebook search | SearchPane and notebook search API | Contextual search and global search |
| Library search | library route/API | Sidebar/library search |
| Chat history | JSONL and chats routes | Sidebar recent threads |
| Concurrent chat | Conversation state and SSE | Preserve independent requests |
| Save answer as note | Conversation.saveAnswer | One-click save |
| Notes CRUD/merge | notes routes and NotePane | Notebook context panel |
| Note to source | note_to_source route | Explicit add-to-source action |
| Notebook guide | guide route and Guide component | Notebook overview |
| Reports | report route and DraftPane | Chat tool + notebook artifact |
| Flashcards | study generation/review | Study workspace |
| Anki export | StudyPane | Preserve |
| Quiz and attempts | study route/state | Study workspace |
| Mind maps | study route/map page | Study artifact view |
| Tables and CSV export | study/table route and StudyPane | Study artifact view |
| Slides and PPTX export | slides route and pptx module | Study artifact view |
| Infographics and image export | infographic route | Study artifact view |
| Audio overview | speech/Kokoro and AudioOverview | Study artifact view |
| Notebook ZIP/BibTeX | export routes | Notebook menu |
| Themes | theme module | Global preference |
| Persian RTL | i18n and CSS | Must pass |
| Android/desktop/web | Tauri/SvelteKit | Preserve all supported targets |

Do not mark a feature complete merely because its menu item appears. Each row needs an end-to-end test after the redesign.

## 11. Notebook feature behavior to preserve

### 11.1 Source ingestion

Preserve supported file types and the original source file. The import flow must show:
- accepted file types;
- upload/import progress;
- duplicate detection;
- unsupported or corrupt file errors;
- OCR/transcription state;
- indexing/embedding state;
- recoverable failures and retry.

Do not hide background processing. The existing notebook view exposes per-source OCR/transcription/indexing state; retain that behavior in the new visual system.

### 11.2 Source inspection

A source inspector should provide:
- title and source type;
- original file or canonical URL;
- outline/headings;
- page count and passage count;
- processing status;
- included/excluded state;
- passage navigation;
- citation highlights;
- images/figures where extracted;
- rename, reread, remove actions with confirmation where appropriate.

### 11.3 Notes

Notes remain editable local Markdown artifacts. Preserve:
- create;
- edit/autosave;
- save state;
- merge;
- delete;
- convert note into a source;
- citations and source links.

### 11.4 Study workspace

Keep all current study types and their persistence:
- flashcards with review scheduling;
- quizzes with recorded attempts and scores;
- mind maps;
- tables;
- slides;
- infographics;
- audio overviews.

Do not flatten these into static text. Each artifact has its own viewer and interaction model.

### 11.5 Reports and guides

Reports are streamed and saved as notes. The notebook guide is a separate overview tied to the source set. Preserve:
- report kind and custom instructions;
- source-scoped report behavior;
- streamed output;
- citation validation;
- save/edit behavior;
- guide freshness based on source set.

### 11.6 Export

Preserve:
- chat Markdown export with citation footnotes;
- notebook BibTeX;
- notebook ZIP containing original files, notes, chats, study artifacts, guide and references;
- PPTX export;
- CSV table export;
- infographic export;
- Anki export;
- audio download.

---

# Part V — Perplexity and ChatGPT reference research

## 12. Reference products and design observations

The goal is to match the **interaction structure and visual hierarchy** closely, not to copy proprietary brand assets.

The exact UI of these products changes over time and may vary by account, region, device, and rollout. Re-check references at implementation time and save dated screenshots for the design review.

### 12.1 Perplexity — primary visual/interaction reference

Public Perplexity product documentation and recent changelog material show these recurring patterns:

- search/new thread is the primary entry point;
- the main composer is the most visually prominent control on the landing page;
- the left sidebar contains search, history/library and other workspace destinations;
- the composer includes attachment/source controls and mode/model controls;
- the thread presents user messages as compact chat bubbles;
- answers are the central reading surface;
- citations and source access are close to the answer;
- search result categories/tabs can appear at the top of a thread;
- recent threads are accessible from the sidebar/library;
- rename/delete actions are available in the history navigation.

References:
- Getting started with Perplexity: https://www.perplexity.ai/en-GB/hub/blog/getting-started-with-perplexity
- Perplexity's streamlined conversational UI and universal result tabs: https://www.perplexity.ai/changelog/what-we-shipped---december-5th
- Recent desktop interface snapshot (November 30, 2026): https://ai-portal-library.dev/portals/perplexity/2026-11-30

The November 2026 interface snapshot describes a left sidebar taking roughly one fifth of desktop width and a central search box as the strongest focal point. Treat this as a dated third-party observation, not an official permanent specification.

### 12.2 ChatGPT — secondary interaction reference

ChatGPT is a useful reference for:
- persistent conversation navigation;
- global search/history;
- projects/workspace context;
- composer attachment/tool menus;
- responsive navigation;
- consistent conversation surfaces;
- rich answer content in the thread.

References:
- ChatGPT release notes: https://help.openai.com/en/articles/6825453-chatgpt-release-notes
- Current mobile experience guide: https://help.openai.com/en/articles/20001723-using-the-new-experience-in-the-chatgpt-mobile-app

The current mobile experience is rolling out gradually and uses Home/More navigation for eligible users. Do not assume every user has the same mobile interface. Use it as a responsive-navigation reference, not as a requirement to reproduce a rollout-specific tab bar.

### 12.3 Target visual hierarchy

The target should combine:
- Perplexity's search-first landing and source-forward answer presentation;
- ChatGPT's stable conversation shell and capable composer;
- NotebookLM's persistent source collection and study artifact model;
- Barrel's own local-first, source-verification and privacy identity.

Do not copy exact logos, icons, colors, copy, or proprietary illustrations. Build a coherent Barrel design system.

---

# Part VI — Target UX specification

## 13. Global application shell

### 13.1 Desktop shell

Use three logical regions:

1. **Left sidebar:** global navigation, new search/thread, recent threads, notebook/library entry points, settings.
2. **Center workspace:** search landing or conversation thread.
3. **Right contextual panel:** optional notebook/source/research context. It can collapse and should not be mandatory for general web search.

The center column remains dominant. The right panel should be contextual, not a permanent third column at narrow widths.

### 13.2 Sidebar information architecture

Suggested navigation:

- New Search / New Thread
- Search
- Library
- Recent
- Notebooks
- Settings at the bottom

Within Library/Notebooks:
- recent notebooks;
- pinned notebooks only if pin persistence exists;
- search notebooks/sources/notes;
- create notebook.

Do not invent Discover feeds, cloud spaces, teams, bookmarks, sharing, or collaborative features without backend support.

### 13.3 Mobile shell

- Use a drawer for global navigation.
- Use one primary content column.
- Open source details, notes, study artifacts and notebook context in a bottom sheet or full-screen subview.
- Keep the composer above the keyboard and safe-area.
- Do not compress the desktop three-column layout into a phone viewport.
- Preserve back navigation and scroll position when closing a source/notes sheet.

## 14. Search landing

The landing page should communicate "ask/search/research" immediately.

Required structure:
- compact header;
- central question composer;
- scope selector;
- attachment/add-source control;
- optional research-depth control;
- send action;
- concise suggested prompts;
- recent threads/notebooks accessible from sidebar;
- no oversized feature-card wall.

The composer is the visual focal point. Suggestions are secondary. The user should be able to ask a question without first creating a notebook.

## 15. Thread / Chat view

### 15.1 Conversation hierarchy

- compact user question bubble;
- spacious assistant answer;
- readable line length;
- clear headings and lists;
- inline citations;
- compact source summary;
- expandable research activity;
- follow-up prompts;
- discreet overflow menu.

### 15.2 Thread header

The header may contain:
- thread title;
- scope indicator (Web / Notebook / Hybrid);
- notebook name if applicable;
- source count or selected context summary;
- thread actions.

Do not fill the header with model metadata and debug details. Put technical details in a secondary menu/activity panel.

### 15.3 Answer actions

Preserve or provide:
- copy;
- retry;
- stop;
- save as note;
- open cited source;
- export where supported;
- continue with a suggested follow-up.

Do not show share/bookmark actions unless persistence or sharing actually exists.

### 15.4 Universal result tabs

Perplexity has shown result-category tabs such as Links, Images, Videos, Shopping, Places and more. Barrel should use the same idea only for categories it genuinely supports.

For Barrel, a useful thread-level tab set could be:
- Answer
- Sources
- Notebook
- Artifacts

Do not show Shopping/Places/Images/Video tabs merely for visual imitation. Only show a category when the request actually produced content for it.

## 16. Composer

### 16.1 Required layout

- multiline text input;
- attachment/add-source button;
- scope selector;
- research-depth selector where implemented;
- optional model/reasoning control;
- send button;
- stop button during generation;
- selected source chips;
- clear progress/error state.

Keep the main text input visually dominant. Secondary options belong in a compact menu/popover, not a dense row of tiny controls.

### 16.2 Scope selector

Required product states:

- Web
- Notebook
- Hybrid

The default should be clear. If the user is inside a notebook, Notebook may be the default; on the general Search landing, Web may be the default. The user must be able to see and change the scope before sending.

### 16.3 Source selector

For Notebook/Hybrid:
- show active notebook;
- show included source count;
- allow source inclusion/exclusion;
- support selecting individual sources;
- preserve current chat-level exclusions;
- display when a source is globally excluded.

### 16.4 Research depth

The current Deep toggle means source-outline section selection. Do not label it "Deep Research" unless it performs multi-step web research.

Use accurate labels:
- Quick answer;
- Search notebook deeply (existing section-selection behavior);
- Deep Research (future multi-step workflow, only after implemented).

### 16.5 Keyboard and draft behavior

Preserve:
- Enter submits;
- Shift+Enter adds newline;
- IME composition does not submit prematurely;
- draft restoration after failed requests;
- stop cancels only the selected request;
- multiple live requests remain independent;
- attachment progress and indexing state are visible.

## 17. Citations and source cards

### 17.1 One coherent citation system

The UI should visually distinguish:
- notebook source citations;
- web source citations;
- generated-artifact citations.

But all should share a consistent interaction:
- click citation;
- inspect source metadata;
- jump to exact passage or external page;
- see page/section/location;
- see verified/unverified status.

### 17.2 Citation integrity

Preserve the existing quote verification logic. It checks whether the quoted words can be found in the cited passage/source. Do not overstate that as proof that the model's interpretation is correct.

Never:
- fabricate page numbers;
- hide unverified citations;
- make unverified citations look verified;
- remove source IDs or quote strings from saved turns;
- replace real source URLs with search-engine redirect URLs.

### 17.3 Source cards

Each source card should show:
- title;
- domain or filename;
- source type;
- source status (web result, imported, already in notebook, failed);
- optional snippet;
- open action;
- import/save action when applicable.

Keep cards compact. Avoid large visual blocks that push the answer below the fold.

## 18. Research activity

Provide a collapsible activity trace with actual events:

- planning the request;
- choosing scope;
- generating search queries;
- searching the provider;
- fetching candidate pages;
- retrieving notebook passages;
- reading notes or prior chats;
- executing notebook tools;
- generating the answer/report;
- verifying citations;
- saving the result.

Every activity item must have a real status:
- pending;
- running;
- completed;
- partial;
- failed;
- cancelled.

Do not invent progress percentages. Do not show "Reading sources" if no fetch/retrieval happened. A failed web search must not silently disappear.

## 19. Notebook contextual panel

Desktop:
- Sources
- Notes
- Study
- Conversations
- Activity

The panel should be switchable/collapsible. The thread remains the main surface.

Mobile:
- open the same content in a sheet or full-screen route;
- preserve scroll position and active conversation.

The panel should expose the existing Notebook features, not duplicate all of their business logic in the frontend.

## 20. Library

The Library should support:
- notebook list;
- notebook search;
- source/note/chat search using existing API capabilities;
- create notebook;
- last updated/source count;
- recent/pinned items if implemented;
- clear empty and error states.

Keep cross-library search. Search results must identify which notebook they belong to and open the correct passage/note/chat.

---

# Part VII — Architecture changes required

## 21. Shared request orchestrator

Introduce a shared request orchestrator rather than duplicating Web, Notebook and Hybrid logic across routes.

It should:
- accept a typed request scope;
- build a request-scoped context;
- invoke the relevant retrieval/search adapters;
- stream typed activity events;
- call the answer model;
- validate citations;
- persist the answer;
- optionally invoke approved notebook tools;
- return a structured final result.

It must not become a giant function. Split planning, provider adapters, retrieval, tool execution, synthesis and persistence into testable modules.

## 22. Search provider abstraction

Define a provider interface with:
- search(query, options);
- provider status/capabilities;
- typed error categories;
- timeout/retry policy;
- structured result metadata;
- test fixtures.

Implement DuckDuckGo and SearXNG behind the same interface. Do not make the UI depend on provider-specific HTML or response shapes.

## 23. Web evidence lifecycle

Separate:
1. search result candidate;
2. fetched/extracted page;
3. request-scoped evidence;
4. imported notebook source;
5. persisted citation reference.

The current code adds fetched web pages as notebook sources during automatic chat search. New design should make this lifecycle explicit and allow request-scoped evidence without permanent import.

## 24. Unified Notebook context provider

The context provider should be able to retrieve from:
- source passages;
- notes;
- previous chat turns;
- guide/overview;
- selected study artifacts.

Do not immediately index every artifact as if it were a source document. Use typed retrieval adapters and bounded result budgets.

If notes and chats are added to semantic search, create a migration/versioning plan and avoid silently changing old notebook indexes.

## 25. Tool registry and execution loop

Each tool should have:
- stable name;
- typed input schema;
- permission category;
- notebook scope;
- read/write classification;
- timeout;
- cancellation behavior;
- output schema;
- provenance metadata.

Tool calls should be validated server-side. Write operations require confirmation or a clearly reversible UI action. The runtime must have a bounded iteration count and must not accept arbitrary executable content.

## 26. Streaming protocol

Extend the existing SSE protocol with typed events. Preserve current event names for compatibility where possible.

Suggested event families:
- request_started;
- scope_selected;
- planning;
- web_search_started;
- web_search_query;
- web_search_result;
- web_fetch_started;
- web_fetch_result;
- notebook_retrieval_started;
- notebook_retrieval_result;
- tool_call_started;
- tool_call_result;
- answer_text;
- citation;
- artifact_created;
- warning;
- request_completed;
- request_failed;
- request_cancelled.

Every event must include request ID. Concurrent requests must never interleave into one request's UI state.

## 27. Error model

Replace silent fallback with explicit error categories:
- query_planning_failed;
- provider_unavailable;
- provider_refused;
- rate_limited;
- no_results;
- fetch_failed;
- extraction_failed;
- notebook_retrieval_failed;
- embedding_unavailable;
- model_unavailable;
- citation_unverified;
- tool_validation_failed;
- tool_execution_failed;
- cancelled;
- partial_success.

The UI can still continue when safe. It must tell the user what was and was not used.

## 28. Security and privacy

Keep:
- local-first notebook persistence;
- per-request context minimization;
- SSRF protection for page fetches;
- path isolation for notebook IDs/files;
- auth middleware for the local API;
- secure credential store;
- safe download checksum validation;
- safe ZIP/document handling;
- no sensitive prompt/source logging by default.

Any new tool runtime must be constrained to the active notebook and explicit user scope.

---

# Part VIII — Security, licensing, and documentation drift

## 29. Credential handling finding

The built-in model endpoint and a shared credential are defined as constants in the source settings module. The model client sends the built-in credential when using that built-in endpoint.

Because the repository is currently public and the app is distributed to client devices, any credential embedded in source or a binary must be treated as extractable and shared—not as a secret.

Required action:
- do not reproduce the credential in documentation, issues, logs or UI;
- if the credential is intended to be privileged, rotate it;
- treat it as a public client credential if it must remain embedded;
- enforce server-side rate limits, abuse controls and quotas;
- use per-user credentials or a safer authorization model if privileged access is required;
- do not claim that a client-embedded key is secret.

The current source also separates the built-in endpoint credential from a custom model-server key. Preserve that isolation.

## 30. License/permission blocker

The repository LICENSE identifies PolyForm Strict 1.0.0 and states that the published software may be read/studied and used for permitted noncommercial purposes, but does not grant general rights to modify, distribute, or create derivative works. The copyright notice names an upstream individual.

Before implementing or distributing modifications, confirm that the repository owner has an independent written license/permission or copyright ownership that authorizes the intended changes. Do not assume that owning a GitHub fork or repository grants rights to modify upstream copyrighted code.

This document is a product/engineering specification, not legal advice. The implementation agent must flag this blocker rather than silently ignore it.

## 31. Documentation drift and conflicts

The repository's existing docs contain historical statements that no longer match the current source tree or one another. Do not edit them as part of this task; this document records the discrepancies for later reconciliation.

### 31.1 README mismatches

- README says the built-in endpoint is fixed and there is no user key to paste. The settings/client code also contains a custom model-server path and separate custom endpoint key handling. Clarify the actual supported configuration in a later docs-only task.
- README claims eleven languages, while the inspected localization type and dictionaries support English and Persian.
- README release text says v0.3.1 while workspace crate manifests show v0.3.2.
- README describes autonomous web search but does not explain that the automatic chat search is model-decided and can silently continue without web sources after failures.

### 31.2 Existing project specification drift

docs/BARREL_PROJECT_SPECIFICATION.md contains historical repository state from when the repository was described as empty/private, plus mixed endpoint statements and earlier planned/blocked statuses. Later sections record implemented features and CI runs.

Treat it as historical evidence, not the current implementation truth. Do not overwrite it in this task.

### 31.3 Local build/test policy conflict

The accepted project constraint is that builds, compilation, tests, Android packaging, and releases run through GitHub Actions only.

Some existing documentation (README, CONTRIBUTING, TERMUX_GUIDE) contains local build/test commands or suggests local checks. Do not follow those commands for this task. The implementation agent must use GitHub Actions for validation and must not run local builds/tests.

### 31.4 Feature claim discipline

Before promoting a feature in README or UI:
- verify source path;
- verify API route;
- verify persistence;
- verify UI entry point;
- verify automated test;
- verify device/runtime behavior if it depends on Android.

---

# Part IX — CI and testing audit

## 32. Existing automation

The repository has workflows for:
- general CI;
- Android debug build/package;
- release signing and publishing;
- security/dependency checks;
- Pages website.

The main CI performs Rust formatting, Clippy, workspace tests, UI build, server build, Playwright flow tests, UI type checks, and license/advisory checks.

The Android workflow builds a debug APK artifact. The release workflow handles signed releases.

### 32.1 CI gap: live search

The current CI's live model-download command is filtered to one test name. It does not select the live DuckDuckGo search test. Normal workspace tests do not set the live environment variable for that test.

Add a separate scheduled/manual live search workflow. Keep deterministic mocked provider tests in the required PR CI.

### 32.2 Required test layers

**Core unit tests**
- search query parser and provider adapters;
- HTML/JSON result parsing;
- URL normalization/deduplication;
- fetch/extract and SSRF;
- retrieval fusion and source exclusions;
- citation parsing/verification;
- context resolver;
- tool schema/permission validation;
- request lifecycle/cancellation.

**Server integration tests**
- Web / Notebook / Hybrid scope;
- search provider partial failures;
- query-planning fallback;
- notebook context retrieval across sources/notes/chats;
- tool execution;
- write confirmation;
- SSE event order and request IDs;
- concurrent request isolation;
- persistence and backward compatibility.

**UI Playwright tests**
- new search landing;
- sidebar open/close and history;
- thread answer rendering;
- source card/citation inspector;
- Web/Notebook/Hybrid scope behavior;
- search progress and error display;
- source import/preview;
- note/report/study actions from chat;
- notebook contextual panel;
- concurrent answers;
- responsive phone navigation;
- Persian RTL.

**Android**
- GitHub Actions package validation;
- emulator/device smoke test where supported;
- keyboard behavior;
- safe-area and WebView compatibility;
- offline access to saved notebook data;
- source file picker and attachment behavior.

### 32.3 No false test claims

A workflow is not "green" until it has completed successfully. A pending/cancelled/failed run must be reported as such. Do not claim physical-device validation based only on an APK build.

---

# Part X — Implementation roadmap

## 33. Phase 0: baseline and feature map

1. Re-read current source and this document.
2. Treat the current Claude-inspired Barrel theme as locked; do not redesign or replace it.
3. Map every UI feature to component, API route, server handler, core operation, persistence and tests.
3. Record working/partial/broken/missing-from-chat states.
4. Capture current desktop, tablet and mobile screenshots.
5. Confirm license/permission before source modifications.
6. Do not change any existing docs during this phase.

Exit: baseline inventory and risk list are attached to the PR.

## 34. Phase 1: repair Web Search reliability

1. Fix DuckDuckGo request contract or replace with a maintained provider adapter.
2. Keep SearXNG as an optional backend.
3. Make query generation robust with deterministic fallback.
4. Stop suppressing per-query and fetch failures.
5. Add typed activity/error events.
6. Separate temporary evidence from notebook import.
7. Add fixture-based tests to normal CI.
8. Add separate live smoke test.

Exit: Web mode has observable, testable success, no-results, partial, failure and cancellation states.

## 35. Phase 2: unified app shell and navigation

1. Create shared shell for all routes.
2. Add desktop sidebar and responsive mobile drawer.
3. Add Library/Recent/Notebooks/Settings navigation.
4. Preserve route URLs and deep links.
5. Use same shell for general search and notebook pages.

Exit: users can navigate without relying on a history dialog as the only conversation navigation.

## 36. Phase 3: search-first landing and composer

1. Make the central composer the primary focus.
2. Add real scope selector.
3. Add attachment/source menu.
4. Add research-depth control with accurate naming.
5. Add recent threads and notebook shortcuts.
6. Preserve draft restore, stop and concurrent requests.

Exit: Web/Notebook/Hybrid are visible and actually change the backend request.

## 37. Phase 4: answer/thread redesign

1. Redesign Turn answer hierarchy.
2. Add compact user question bubbles.
3. Improve source cards and inline citations.
4. Add request-scoped research activity.
5. Preserve rich Markdown, images, tables and code.
6. Keep follow-up and note-saving behavior.

Exit: answer pages feel like a modern Perplexity-style thread while retaining source verification.

## 38. Phase 5: Notebook context integration

1. Reuse Contents/SourcePane/NotePane/StudyPane through the contextual panel.
2. Add a shared context resolver.
3. Expose source, note and chat retrieval to Chat.
4. Add selected study-artifact context where appropriate.
5. Preserve source exclusion and citations.

Exit: Notebook mode can use the actual notebook context, not just source passages.

## 39. Phase 6: Chat tools and artifact actions

1. Add a typed tool registry.
2. Add read tools first.
3. Add write tools with confirmation.
4. Connect reports, notes, flashcards, quizzes and other artifacts incrementally.
5. Add bounded tool execution and cancellation.
6. Stream activity events to the UI.

Exit: assistant can execute the promised notebook operations, and every operation has an end-to-end test.

## 40. Phase 7: responsive polish and release quality

1. Validate desktop/tablet/phone.
2. Validate Persian RTL and English LTR.
3. Validate themes and accessibility.
4. Validate Android keyboard and safe-area.
5. Run full GitHub Actions CI and Android package workflow.
6. Update documentation only in a separate authorized docs task.

Exit: all acceptance criteria pass without regression.

---

# Part XI — Master implementation prompt

## 41. Agent role

You are the senior product engineer, UX architect, and full-stack implementation agent responsible for evolving Barrel.

Your job is to transform the current application into a Perplexity-inspired research workspace while preserving the existing NotebookLM-style notebook system and fixing the reported Web Search and Chat capability gaps.

This is not a greenfield rewrite. Work with the current Rust, Axum, Svelte 5, SvelteKit, TypeScript, Tauri and local notebook architecture.

## 42. Required first actions

1. Read this entire document.
2. Inspect the current repository tree and all relevant source files again before coding.
3. Verify the current default branch and the latest code; do not assume this audit remains current after new commits.
4. Build a feature map from UI component to API route to server handler to core implementation to persistence to test.
5. Confirm license/permission for modifications before changing upstream-derived source code.
6. Capture the current UI at desktop, tablet and phone sizes.
7. Revisit current Perplexity and ChatGPT reference pages and record dated screenshots/observations.
8. Identify the smallest safe implementation sequence.
9. Do not edit, delete, rename, move or overwrite existing documentation files as part of this task. Add new documentation only when explicitly asked.

## 43. Primary objective

Create a coherent product with:
- Perplexity-like global navigation and search-first landing;
- Perplexity-like conversational answer/thread layout;
- ChatGPT-like capable composer and stable conversation navigation where useful;
- NotebookLM-like persistent notebook, source, notes and study workflows;
- Barrel's local-first storage and verified citations.

The app must look and behave like one product, not separate general-chat and notebook applications. Its information architecture and interaction patterns should be Perplexity-inspired, but its existing Claude-inspired Barrel visual theme must remain intact.

## 44. UI requirements

1. Build a shared shell for all major routes.
2. Add a persistent desktop sidebar with New Search, Search, Library, Recent, Notebooks and Settings.
3. On mobile, use a drawer and contextual sheets.
4. Make Search/New Thread the primary entry point.
5. Redesign the home around a central composer.
6. Redesign user messages as compact bubbles.
7. Keep assistant answers spacious and readable.
8. Show citations inline and source cards near the answer.
9. Add expandable research activity based on real events.
10. Add a contextual notebook panel with Sources, Notes, Study, Conversations and Activity.
11. Preserve all source and study panes and artifact routes.
12. **Preserve the existing Claude-inspired Barrel visual theme.** Do not replace its current palette, typography, light/dark appearance, editorial character, component styling or design tokens with a Perplexity/ChatGPT visual clone.
13. Use the existing design tokens and visual components for all new shell, sidebar, thread, composer, source-card and contextual-panel work. Extend the existing system minimally where necessary.
14. Preserve light/dark theme behavior and existing theme preferences.
15. Preserve Persian RTL and English LTR.
16. Respect reduced motion, keyboard navigation, screen readers and touch targets.
17. Do not copy Perplexity/ChatGPT logos, proprietary artwork, exact brand copy or protected assets.
18. Do not show unsupported tabs or controls.
19. Treat the redesign as an information-architecture and interaction redesign, not a visual rebrand.
20. A current Barrel user must recognize the app's visual identity immediately after the redesign.

## 45. Functional requirements

1. Implement real Web, Notebook and Hybrid request scopes.
2. Repair the DuckDuckGo provider contract or replace it with a stable supported adapter.
3. Keep SearXNG optional and report its configuration errors accurately.
4. Add deterministic query-planning fallback.
5. Do not silently swallow provider/fetch errors.
6. Separate request-scoped web evidence from permanent notebook imports.
7. Preserve source citations and quote verification.
8. Make the assistant able to search notebook sources, notes and previous chats.
9. Add a typed bounded tool registry and execution loop if the model endpoint supports the required structured protocol.
10. If native tool calls are unavailable, use strict JSON action schemas and validated server-side dispatch.
11. Require confirmation for durable/destructive writes.
12. Preserve all current study artifacts and exports.
13. Preserve concurrent chat and independent request cancellation.
14. Preserve saved notebook/chat compatibility.
15. Do not silently change the model endpoint or privacy boundary.

## 46. Engineering constraints

- Use the existing architecture unless a concrete blocker is demonstrated.
- Keep API contracts backward-compatible where possible.
- Use typed request/event schemas.
- Keep request context isolated and bounded.
- Keep tool execution scoped to the active notebook.
- Add tests with each behavior change.
- Avoid broad rewrites and unnecessary dependencies.
- Do not add analytics, remote sync or hosted notebook storage.
- Do not hard-code new secrets.
- Treat any existing client-embedded shared key as public/extractable.
- Do not log prompts, document contents, authorization headers or keys by default.
- Do not edit unrelated source files.
- Do not modify existing docs unless the owner separately authorizes it.

## 47. Build/test policy

All builds, compilation, tests, type checks, Android packaging, and release validation must run through GitHub Actions only.

Do not run:
- local cargo build/test/clippy;
- local npm build/check/test;
- local Android/Gradle packaging;
- local release signing.

Update workflows if necessary, push the working branch, and inspect actual Actions results. Do not report a test as passed until the corresponding job completed successfully.

## 48. Delivery requirements

- Work on a dedicated feature branch.
- Keep changes small and reviewable.
- Do not merge to main without explicit approval.
- Preserve old notebooks and saved chats.
- Provide a PR summary with:
  - changed routes/components;
  - backend changes;
  - preserved features;
  - new tool operations;
  - search provider behavior;
  - tests added;
  - CI run URLs/results;
  - known limitations;
  - license/permission status.

---

# Part XII — Definition of done

## 49. Product acceptance

A first-time user must be able to:

1. Open Barrel and immediately understand it as an AI search/research workspace.
2. Ask a Web question without creating a notebook.
3. Start a Notebook question with explicit source scope.
4. Run Hybrid research with both web and notebook evidence.
5. See which sources were searched and read.
6. Inspect citations and open exact source passages.
7. Save selected web pages into a notebook.
8. Search notes and prior conversations from Chat.
9. Ask the assistant to create a note/report/study artifact through a real operation.
10. Open and continue previous threads from the sidebar.
11. Use notebooks and study artifacts without leaving the coherent app shell.
12. Continue using all existing notebook functionality.
13. Complete the core flow on Android.

## 50. Technical acceptance

- [ ] Search modes change actual backend behavior.
- [ ] DDG/SearXNG errors are surfaced accurately.
- [ ] Query generation has deterministic fallback.
- [ ] No search/fetch failure is silently reported as success.
- [ ] Research activity uses real events.
- [ ] Temporary web evidence is separate from persistent imports.
- [ ] Notebook retrieval includes supported notes/chat context.
- [ ] Tool execution is typed, bounded, cancellable and scoped.
- [ ] Write operations are confirmed/reversible.
- [ ] Citations remain verifiable.
- [ ] Concurrent requests remain independent.
- [ ] Existing notes/reports/study/export workflows remain functional.
- [ ] Old notebooks and chats still load.
- [ ] Desktop/tablet/mobile layouts pass.
- [ ] Persian RTL and English LTR pass.
- [ ] GitHub Actions CI passes.
- [ ] Android package workflow passes.
- [ ] No local build/test/package was run.

---

# Part XIII — Source map and audit references

## 51. Key repository files

### Product and documentation
- README.md
- ARCHITECTURE.md
- CONTRIBUTING.md
- SECURITY.md
- docs/BARREL_PROJECT_SPECIFICATION.md
- docs/TERMUX_GUIDE.md

### Rust core
- crates/core/src/notebook.rs
- crates/core/src/notebook/add.rs
- crates/core/src/notebook/items.rs
- crates/core/src/doc.rs
- crates/core/src/chunk.rs
- crates/core/src/index.rs
- crates/core/src/index/search.rs
- crates/core/src/embed.rs
- crates/core/src/retrieve.rs
- crates/core/src/cite.rs
- crates/core/src/ask.rs
- crates/core/src/ask/client.rs
- crates/core/src/ask/reply.rs
- crates/core/src/ask/failure.rs
- crates/core/src/search.rs
- crates/core/src/web.rs
- crates/core/src/web/extract.rs
- crates/core/src/web/figures.rs
- crates/core/src/ocr.rs
- crates/core/src/pdf.rs
- crates/core/src/youtube.rs
- crates/core/src/study.rs
- crates/core/src/study/parse.rs
- crates/core/src/report.rs
- crates/core/src/export.rs
- crates/core/src/pptx.rs
- crates/core/src/settings.rs
- crates/core/src/secrets.rs
- crates/core/src/download.rs
- crates/core/src/retry.rs
- crates/core/src/zipdoc.rs
- crates/core/src/zipdoc/docx.rs
- crates/core/src/zipdoc/epub.rs
- crates/core/src/transcript.rs

### Server
- crates/server/src/lib.rs
- crates/server/src/main.rs
- crates/server/src/chats.rs
- crates/server/src/notebooks.rs
- crates/server/src/sources.rs
- crates/server/src/research.rs
- crates/server/src/notes.rs
- crates/server/src/guide.rs
- crates/server/src/studio.rs
- crates/server/src/embedding.rs
- crates/server/src/scans.rs
- crates/server/src/speech.rs
- crates/server/src/settings.rs
- crates/server/src/tests.rs

### Frontend
- ui/src/app.css
- ui/src/lib/api.ts
- ui/src/lib/conversation.svelte.ts
- ui/src/lib/i18n.svelte.ts
- ui/src/lib/locales/en.ts
- ui/src/lib/locales/fa.ts
- ui/src/lib/components/Composer.svelte
- ui/src/lib/components/Turn.svelte
- ui/src/lib/components/WebSources.svelte
- ui/src/lib/components/CitedText.svelte
- ui/src/lib/components/Contents.svelte
- ui/src/lib/components/SearchPane.svelte
- ui/src/lib/components/SourcePane.svelte
- ui/src/lib/components/NotePane.svelte
- ui/src/lib/components/StudyPane.svelte
- ui/src/lib/components/AddSources.svelte
- ui/src/lib/components/NotebookHeading.svelte
- ui/src/lib/components/AudioOverview.svelte
- ui/src/routes/+layout.svelte
- ui/src/routes/+page.svelte
- ui/src/routes/library/+page.svelte
- ui/src/routes/n/[slug]/+page.svelte
- ui/src/routes/settings/+page.svelte

### Tests and workflows
- crates/core/tests/live.rs
- crates/server/src/tests.rs
- ui/tests/flows.spec.ts
- ui/tests/notebook.spec.ts
- .github/workflows/ci.yml
- .github/workflows/android-ci.yml
- .github/workflows/release.yml
- .github/workflows/security.yml
- .github/workflows/pages.yml

## 52. Important line-level findings

Line numbers refer to the audit baseline and may move as the repository changes.

| Finding | File and location |
|---|---|
| Search backend defaults to DuckDuckGo | crates/core/src/search.rs:12-18 |
| Search defaults to auto mode | crates/core/src/search.rs:20-45 |
| Model-generated query parsing falls back to empty list | crates/core/src/search.rs:105-135 |
| DuckDuckGo HTML/Lite uses GET | crates/core/src/search.rs:256-285 |
| DDG live test is separately gated | crates/core/src/search.rs:478-510 |
| Web search errors are filtered out | crates/server/src/chats.rs:176-195 |
| Chat auto-search failures are ignored | crates/server/src/chats.rs:321-351 |
| Chat history context limited to three turns | crates/server/src/chats.rs:26-27, 250-255 |
| Chat request has deep/chat/excluded fields, no scope enum | crates/server/src/chats.rs:29-40 |
| Chat uses source retrieval and one answer call | crates/server/src/chats.rs:362-454 |
| Answer model call supplies no tool definitions | crates/core/src/ask.rs:303-346 |
| Source index sync iterates notebook sources | crates/core/src/index.rs:156-194 |
| Notebook search separately returns passages/notes/chats | crates/server/src/notebooks.rs:356-466 |
| Research endpoint returns queries and candidates | crates/server/src/research.rs:31-78 |
| API route families | crates/server/src/lib.rs:117-230 |
| Current Composer props | ui/src/lib/components/Composer.svelte:5-23 |
| General chat masthead and history dialog | ui/src/routes/+page.svelte:188-200, 330-363 |
| General chat source strip and composer dock | ui/src/routes/+page.svelte:250-306 |
| Concurrent request state | ui/src/lib/conversation.svelte.ts:31-67, 100-219 |
| Global CSS and serif-first theme | ui/src/app.css:1-47, 73-80 |
| Only English and Persian locale types | ui/src/lib/i18n.svelte.ts:1-18 |
| Built-in endpoint and shared credential constants | crates/core/src/settings.rs:24-46 |
| Built-in credential applied to model request | crates/core/src/ask/client.rs:145-177 |
| Main CI test selection | .github/workflows/ci.yml:53-74 |
| Existing README claims | README.md:7-37, 45-59 |
| Existing license restrictions | LICENSE:1-5, 18-24 |

## 53. External references

- Perplexity Getting Started: https://www.perplexity.ai/en-GB/hub/blog/getting-started-with-perplexity
- Perplexity streamlined UI changelog: https://www.perplexity.ai/changelog/what-we-shipped---december-5th
- Perplexity desktop snapshot, November 30, 2026: https://ai-portal-library.dev/portals/perplexity/2026-11-30
- ChatGPT release notes: https://help.openai.com/en/articles/6825453-chatgpt-release-notes
- ChatGPT new mobile experience: https://help.openai.com/en/articles/20001723-using-the-new-experience-in-the-chatgpt-mobile-app
- SearXNG DuckDuckGo engine documentation: https://docs.searxng.org/dev/engines/online/duckduckgo.html

---

## Final direction

Barrel should not become "NotebookLM with a Perplexity-colored theme." It should become a genuinely unified research workspace:

- Perplexity-inspired in how users enter questions, navigate threads, read answers, inspect sources and continue research, while retaining Barrel's existing Claude-inspired visual theme;
- NotebookLM-like in how sources, notes, conversations and study artifacts persist and support learning;
- Barrel-specific in its local-first storage, source provenance, citation verification and privacy boundaries.

The most important implementation order is: **repair Web Search and observability; build the shared Perplexity-inspired shell; redesign the thread and composer; integrate notebook context into Chat; then expose real notebook tools.**

A UX redesign without those functional connections is not complete. The current Claude-inspired Barrel theme is a protected product decision: change the structure and interactions, not the visual identity.


---

# Part XIV — Visual identity preservation addendum

## 54. Non-negotiable visual direction

**Preserve Barrel's existing visual theme. Do not redesign, replace, or re-skin it.**

The current visual identity is intentionally preferred by the product owner because it has a Claude-inspired character: calm, warm, restrained, readable, and minimal. This is a deliberate product decision, not a temporary placeholder.

The Perplexity and ChatGPT references in this document apply to interaction design, information architecture, navigation, research workflows, and functional behavior. They are **not** instructions to copy their color systems, typography, visual styling, or brand identity.

### 54.1 What must remain

Unless a concrete accessibility defect makes a narrowly scoped adjustment necessary, preserve:

- Existing color palette, surface/background colors, contrast relationships, and semantic color roles.
- Existing typography choices, font hierarchy, weights, sizes, line heights, and text treatment.
- Existing warm/minimal visual character and overall design language.
- Existing component styling, borders, radii, shadows, spacing rhythm, and icon treatment.
- Existing light/dark theme behavior and current responsive visual conventions.
- Existing Persian RTL and English LTR visual behavior.

Do not replace the current theme with Perplexity's white/blue visual language or ChatGPT's visual language. Do not introduce a new design system merely to make the application look more like a reference product.

### 54.2 What may change

The UX and information architecture may be substantially improved while retaining the current theme:

- Application shell, sidebar organization, navigation hierarchy, and history/library access.
- Chat/thread layout, conversation navigation, and message interaction patterns.
- Composer structure, placement, controls, source scope, and research-mode selection.
- Source cards, citations, source inspection, and evidence presentation.
- Search, research, notebook, and tool workflows.
- Loading, streaming, retry, error, empty, and success states.
- Responsive layout and interaction behavior across mobile, tablet, and desktop.

Implement these changes by reusing and extending the existing design tokens and components wherever practical. New components must visually belong to the existing Barrel theme.

### 54.3 Implementation constraints

1. Before changing UI, inspect the current theme tokens and shared components in `ui/src/app.css` and the existing component tree.
2. Treat existing theme tokens as the source of truth. Do not globally replace CSS variables, fonts, or palette values.
3. Prefer structural/layout changes over stylistic changes.
4. If a new component needs styling, derive it from existing tokens and neighboring components.
5. Do not introduce a Perplexity clone, ChatGPT clone, or Claude clone. Borrow useful interaction patterns only.
6. Do not remove existing visual details simply because the reference products do not have them.
7. If a visual change is genuinely required for accessibility or responsive usability, keep it local, minimal, and consistent with the current design language.
8. Preserve all existing NotebookLM-grade capabilities and all existing Barrel workflows while changing the shell and interaction model.

### 54.4 Acceptance criteria — visual identity

- [ ] The resulting application is recognizably the same Barrel theme as before the UX work.
- [ ] Existing palette and typography remain intact.
- [ ] Existing warm, Claude-inspired visual character is preserved.
- [ ] Perplexity/ChatGPT references influence interaction patterns and information architecture only.
- [ ] New sidebar, thread, composer, source, and research components use existing Barrel design tokens.
- [ ] No global theme replacement or unrelated visual rebranding occurs.
- [ ] Mobile, tablet, desktop, Persian RTL, and English LTR remain coherent.
- [ ] Existing notebook, study, notes, reports, and export features remain accessible and functional.

### 54.5 Mandatory instruction for implementation agents

> Improve Barrel's UX and information architecture using the Perplexity-inspired direction in this specification, but preserve the current Claude-inspired Barrel visual theme. Do not rebrand or reskin the application. Do not replace its palette, typography, design tokens, or established visual language with Perplexity or ChatGPT styling. The references are for interaction patterns, navigation, source presentation, search workflows, and product behavior only. Build the new UX inside the existing Barrel design system, retaining every current NotebookLM-grade capability. If a proposed change alters the visual identity rather than improving usability, do not make that change.

This addendum takes precedence over any ambiguous wording elsewhere in this document that could be interpreted as a request to visually imitate Perplexity or ChatGPT.


---

# Part XV — Perplexity-Inspired UX: Detailed Screen-by-Screen Implementation Specification

> **Purpose:** This is the implementation-level UX brief. It is intentionally explicit. Do not treat it as a loose design mood-board. Every numbered item describes a screen region, component, interaction, state, or acceptance requirement. The implementation agent must inspect the existing code, map each requirement to the current architecture, and implement the behavior—not merely draw a similar-looking interface.
>
> **Visual identity rule:** Part XIV remains mandatory. Preserve Barrel's current Claude-inspired visual theme, typography, palette, spacing character, component styling, and design tokens. This section describes structure and behavior. It does not authorize a Perplexity reskin.

## 55. Product interpretation: what should be borrowed from Perplexity

Perplexity's useful product pattern is not simply "a chat box with web search." It combines a persistent research session, conversational follow-ups, visible evidence, accessible source inspection, and a way to resume earlier work.

Build the following capabilities into Barrel:

1. A user starts from a clean search/home screen with one obvious place to ask a question.
2. Sending the first question creates or opens a persistent thread/session.
3. The submitted question appears as a user message in that thread.
4. The assistant answer is presented as a readable, structured response—not as a raw debug log or an oversized generic chat bubble.
5. Claims that depend on external or notebook material have visible citations.
6. Selecting a citation opens the supporting source beside the answer, without navigating away from the thread.
7. The user can continue with follow-up questions in the same thread; prior context and applicable sources remain available.
8. The user can access previous threads from a searchable Library/history area and can rename, pin/bookmark, archive, or delete them.
9. The composer remains easy to reach at the bottom of a long thread.
10. Search scope and research depth are explicit enough that users understand whether Barrel is consulting the web, a notebook, or both.

Perplexity documents Sessions as conversations that retain the initial question, follow-ups, answers, and sources; its Help Center also describes contextual continuity and session history. Its December 2025 UI update describes simplified user-message bubbles, universal result tabs, and a more useful Library/sidebar. Its July 2026 changelog describes a source side panel that allows citation inspection and comparison without losing the answer context. These are the interaction patterns to learn from—not instructions to copy Perplexity's branding or every product feature.

## 56. Global application shell — desktop

### 56.1 Overall layout

Implement a stable three-region application shell:

- **Left navigation rail/sidebar:** persistent navigation, Library access, notebooks, and recent threads.
- **Main workspace:** home/search screen or the active conversation thread.
- **Optional contextual source panel:** opens on the right when the user inspects a citation or source. It must not replace the main thread.

The shell must occupy the available application viewport. Avoid full-page navigation for routine actions such as opening a recent thread, inspecting a citation, or switching between a thread and its Library.

Suggested desktop sizing is a starting point, not a requirement to reproduce Perplexity's exact CSS:
- Expanded sidebar: approximately 240–280 CSS px.
- Collapsed sidebar: approximately 64–76 CSS px.
- Main reading column: approximately 720–900 CSS px maximum, centered in the remaining workspace.
- Source panel: approximately 340–440 CSS px when there is enough viewport width.
- Keep the main reading column readable; do not stretch answer paragraphs across the entire monitor.

At medium widths, the source panel may overlay or temporarily replace part of the main region. At narrow widths, it becomes a drawer or bottom sheet. The active answer must remain readable.

### 56.2 Sidebar anatomy and exact behavior

Build the sidebar in this order. A section may be omitted only if the corresponding Barrel feature genuinely does not exist; do not add decorative dead links.

1. **Brand/home area**
   - Show the existing Barrel identity using the existing logo/wordmark assets and styling.
   - Clicking it returns to the main Search/Home screen.
   - Do not create a new logo, replace the existing wordmark, or apply Perplexity branding.

2. **Primary new-session action**
   - A visually prominent action labelled "New search" or "New chat" (choose one label and use it consistently).
   - Activating it creates a clean draft state; it must not delete or overwrite the currently open thread.
   - If the current thread contains unsent text, do not silently discard it. Either retain draft state per thread or ask before discarding.
   - Keyboard shortcut may be supported, but the button must remain discoverable.

3. **Primary navigation**
   - "Search": opens the new-search/home surface.
   - "Library": opens the searchable list of previous conversations/research sessions.
   - "Notebooks": opens the existing notebook library.
   - "Study" or "Study tools": expose existing study functionality only if it has a real route and backend.
   - "Settings": opens current Barrel settings.
   - Do not display unsupported destinations, fake counts, or placeholder pages as if they were working.

4. **Notebook shortcuts**
   - Display a compact list of recently used or pinned notebooks when data is available.
   - Each row displays the notebook title and an unambiguous active/selected state.
   - Clicking a notebook opens its existing notebook route.
   - A notebook shortcut must not silently change the current thread's source scope. Selecting a notebook from the sidebar navigates to it; using it as context for a thread is a separate explicit action in the composer.

5. **Recent threads**
   - Place recent threads below primary navigation and notebook shortcuts.
   - Group them by human-readable recency buckets such as "Today", "Yesterday", and "Previous 7 days". Use actual timestamps and the user's locale; do not invent dates.
   - Each row displays the thread title. If the title is absent, derive a safe fallback from the initial user prompt, truncated without cutting a word where practical.
   - The active thread must be visually distinguishable using existing theme tokens.
   - Clicking a row opens that thread and restores its messages, selected notebook context, and scroll position where practical.
   - Hovering or focusing a row reveals a three-dot action menu. On touch devices, the menu must be reachable without hover.

6. **Thread action menu**
   - "Rename": opens a small inline editor or dialog prefilled with the current title. Save persists the title; Cancel restores the old title.
   - "Pin" / "Unpin": moves the thread into or out of a pinned group. Pinning must not duplicate it in the recent list.
   - "Archive" / "Unarchive": removes the thread from the default recent list without deleting its content.
   - "Delete": destructive action. Show a confirmation dialog that identifies the thread. Do not delete on a single accidental click.
   - "Move to notebook" or "Add to notebook": only show if the relationship is supported by the data model. It must not duplicate or move source files without the user's explicit intent.
   - Every menu action must have loading and error feedback. Do not optimistically remove an item permanently before the server confirms the operation.

7. **Sidebar collapse**
   - Add a collapse/expand control.
   - In collapsed mode, show icons with accessible tooltips/labels; do not leave unexplained icon-only controls.
   - Preserve the selected route and active thread when toggling.
   - Remember the user's preference if the existing settings/storage architecture supports it. Do not introduce a new persistence dependency solely for this preference.

8. **Sidebar scrolling**
   - The brand and primary navigation should remain reachable.
   - The recent-thread list may scroll independently from the main conversation.
   - A long thread list must not push Settings or primary navigation off-screen.

### 56.3 Main workspace header

The main region must have a predictable header area.

- On the home screen, show a restrained welcome/search heading and no fake conversation title.
- In a thread, show the thread title or a safe fallback.
- If the thread is associated with a notebook, show a compact notebook context indicator that opens the notebook when clicked.
- Provide actions such as Share and Export only when the corresponding operation exists.
- Put secondary actions in an overflow menu rather than crowding the header.
- Do not let the header consume excessive vertical space on mobile.
- When the source panel is open, keep the thread title and current conversation context visible.

### 56.4 Main reading column

- Center the reading column in the available workspace.
- Use a consistent left edge for user prompts, assistant answers, section headings, and the composer.
- Do not force the assistant answer into a narrow rounded bubble. The user prompt may use a compact bubble/card treatment; the assistant answer should use the existing Barrel typography and content layout.
- Preserve readable line length, paragraph spacing, heading hierarchy, code formatting, lists, and tables.
- Avoid excessive nested cards. The interface should feel like a continuous research conversation.
- On very long answers, the user must be able to scroll naturally; do not render each paragraph in a separate floating card.

## 57. Home / new-search screen — exact composition

The home screen is the starting point for a new research session.

### 57.1 Empty state

1. Display a concise heading that communicates that the user can ask a question or begin research.
2. Place the primary composer directly below the heading.
3. Keep the composer as the most visually prominent interactive element on the page.
4. Under the composer, show a small number of useful example prompts or capability shortcuts. Every shortcut must lead to a real supported workflow.
5. Optionally show recent threads or recently opened notebooks below the main interaction area, but do not compete visually with the composer.
6. Do not show a large marketing hero, oversized illustration, fake dashboard metrics, or decorative feature cards that push the prompt below the fold.
7. If the user has no notebooks or no previous conversations, show useful empty-state guidance and a direct action to create/import the first notebook or start a search.

### 57.2 Example prompt chips

- Each example is a complete, understandable prompt.
- Clicking a chip fills the composer; it should not automatically submit unless the interaction clearly communicates that behavior.
- Keep examples short and relevant to real Barrel capabilities: summarize a file, compare two sources, explain a topic with citations, or research a question.
- Do not show examples for video generation, shopping, maps, or other unsupported Perplexity-only features.
- The example area should disappear or reduce in prominence once a session is started.

### 57.3 Recent work on the home screen

- Show a compact list of the user's most recent threads or notebooks only if it helps resume work.
- Each item opens the exact existing object.
- Do not create a second, disconnected history implementation on the home screen. Reuse the same Library/session data source as the sidebar.

## 58. Conversation thread — anatomy from top to bottom

The thread is the primary product surface. Implement its regions in this order.

### 58.1 Thread header

- Display the title.
- Display a notebook/context chip if a notebook is attached.
- Display Share and Export only when implemented.
- Display a "More" menu for secondary actions.
- Do not place a large search box in the header; the composer is the place to ask follow-up questions.

### 58.2 User message block

- Render the exact user prompt as a distinct message block.
- Preserve line breaks and basic formatting.
- Render file attachments and URL attachments as compact attachment chips/cards with filenames or hostnames.
- Clicking an attachment opens its preview or the relevant existing source detail.
- A user message must remain visible after refresh and when reopening the thread.
- Provide an Edit action for the user's own prompt only if the backend supports safe regeneration/version handling. Editing an old prompt must not silently rewrite later turns or destroy source provenance.
- Long user prompts should be collapsible after a sensible length, with an explicit "Show more" / "Show less" control.

### 58.3 Assistant response block

- Render a clear assistant identity/response area without adding oversized avatar decorations.
- Render Markdown semantically: headings, paragraphs, ordered/unordered lists, tables, code blocks, blockquotes, and links.
- Preserve code syntax formatting and provide a Copy control for code blocks where useful.
- Use meaningful paragraph spacing; do not flatten structured answers into one text blob.
- Support streamed output only if the API actually streams. If it does, append chunks to the active assistant message without replacing the whole page.
- Keep the response container stable during streaming to avoid scroll jumps.
- Do not fabricate "Searching the web..." or "Reading sources..." states if no corresponding work is occurring.

### 58.4 Conversation continuity

- A follow-up question is a new user turn in the same thread, not a new unrelated session.
- The assistant must receive the applicable prior conversation context according to a deliberate context-window policy.
- Keep earlier messages visible in the UI even if the backend only sends a summarized/selected context to the model.
- Context truncation must never delete visible conversation history.
- If a thread is forked or copied into a new thread, retain a reference to the parent thread where supported, and clearly indicate that the user is now in a separate thread.
- Concurrent requests must have independent loading, cancellation, and result state. A response to one thread must never appear in another thread.

## 59. Universal result navigation — adapt, do not blindly copy

Perplexity exposes result-type navigation near the top of a thread (for example Links, Images, Videos, Shopping, Places). Barrel should apply the principle of contextually accessible result views, but it must not show unsupported categories.

For Barrel, use a small contextual tab row only when the active response actually has the relevant data:

1. "Answer": the synthesized answer and conversation.
2. "Sources": all web and notebook sources used or made available to this answer.
3. "Files": attached or referenced files, if this thread has any.
4. "Images": only when image search or image extraction is implemented and results exist.
5. "Research report": only when an actual research report artifact exists.

Rules:
- "Answer" is the default active view.
- Do not show empty tabs. Do not display "Videos", "Shopping", "Places", or other tabs just because Perplexity has them.
- Selecting a tab must preserve the thread and its scroll/context.
- Switching tabs must not rerun model inference or web search.
- The "Sources" view must use the same source records as inline citations and the source side panel; do not maintain a second inconsistent list.
- On mobile, the tab row may scroll horizontally, but its labels must remain readable and tappable.

## 60. Citation design — exact interaction contract

Citations are a core trust feature, not decorative superscript numbers.

### 60.1 Inline citation appearance

- Display citations immediately after the sentence, paragraph, table cell, or claim they support.
- Use compact numbered or source-labelled citation markers consistent with the existing theme.
- A marker must have a sufficiently large clickable/tappable target even if the visual marker is small.
- Distinguish citations that refer to web sources from citations that refer to notebook sources through accessible labels or metadata, not through color alone.
- Multiple citations after one claim must remain individually selectable.
- Do not append a generic source list with no connection between claims and evidence.

### 60.2 Clicking a citation

When a user clicks citation marker n:

1. Keep the current thread route unchanged.
2. Open the source side panel on desktop or the source drawer/bottom sheet on narrow screens.
3. Select and highlight the matching source record.
4. Scroll the source panel to the supporting passage, not merely to the top of a long page.
5. Keep the cited answer sentence visible in the main reading column.
6. If the same citation is clicked again while selected, either close the panel or keep it open; choose one behavior consistently.
7. When another citation is clicked, update the selected source and passage without closing/reopening the entire thread.
8. If the source record is unavailable, show an explicit source-unavailable state; do not silently open an unrelated URL.

### 60.3 Citation data integrity

Each citation must map to a stable source identifier. Do not identify sources only by their current array index because ordering may change.

For every cited source retain, where available:
- Stable source ID.
- Source type (web, notebook file, note, study artifact, or other supported type).
- Title.
- Canonical URL or internal source route.
- Host/domain for web pages.
- Supporting excerpt or passage reference.
- Retrieval/creation timestamp when meaningful.
- Notebook ID/source ID for internal material.
- Any provenance information required by the existing citation layer.

A citation must not claim that a source supports a sentence unless the backend has associated that source with the claim. If a source is merely related context, label it as related context rather than a direct citation.

## 61. Source side panel — desktop and mobile

The source side panel is one of the most important UX patterns to implement.

### 61.1 Desktop panel anatomy

When opened, the panel occupies the right side of the workspace while the thread stays visible.

Render these elements from top to bottom:

1. **Panel header**
   - Label: "Sources" or "Source details".
   - Close button with accessible name.
   - Optional source position indicator such as "2 of 5", based on actual list order.

2. **Source navigation**
   - A list of sources used by the current answer.
   - Each item shows source title, domain or internal source type, and a short excerpt if available.
   - Selecting an item updates the detail area.
   - Distinguish currently selected item clearly.

3. **Selected source identity**
   - Source title.
   - Host/domain for web sources; notebook/file label for internal sources.
   - Source type label.
   - Open-original action for web sources, or open-source-in-notebook action for internal sources.

4. **Evidence excerpt**
   - Show the exact retrieved passage that supports the citation when available.
   - Highlight the relevant phrase or passage only when the backend provides a reliable range.
   - Do not fabricate a highlighted excerpt from a summary.
   - If the source has no excerpt, say that the supporting passage is unavailable and provide the available metadata.

5. **Source actions**
   - "Open original" for a web page.
   - "Open in notebook" for a notebook source.
   - "Copy link" when a stable URL exists.
   - "Add to notebook" only if the operation is implemented and the user confirms the target notebook.
   - Never present a dead action.

### 61.2 Source panel behavior

- Opening the panel must not navigate away from the thread.
- Closing it restores the full-width thread without changing the selected turn or losing scroll position.
- Selecting several sources in sequence must be fast and should not remount the whole conversation.
- If the source is a PDF or file with page/chunk metadata, show the page or location when the backend knows it.
- If a web page was fetched but extraction failed, show the source card with a clear extraction warning; do not pretend the full page was read.
- If a source has changed or is no longer reachable, preserve the stored metadata and explain that the live original cannot currently be opened.
- Source panel scroll must be independent from thread scroll.

### 61.3 Mobile source inspection

- Open the panel as a bottom sheet or full-height drawer.
- Keep a visible close/back affordance.
- Allow the user to swipe/scroll within the source content without accidentally scrolling the underlying thread.
- The user must be able to return to the same citation and answer position.
- Do not force a new browser tab merely to inspect a citation.

### 61.4 Source verification

A future "Check support" / "Verify citations" action may evaluate whether individual claims are supported by the associated sources. Do not add a button that appears to verify evidence unless the backend actually performs claim-level source checking and returns a result. If implemented later, show clear statuses such as supported, partially supported, unsupported, or not checked, and make the evidence inspectable.

## 62. Composer — detailed specification

The composer is persistent, contextual, and must be the same component family on the home screen and within a thread.

### 62.1 Placement and dimensions

- On the home screen, place it centrally below the welcome heading.
- In a thread, dock it near the bottom of the main workspace.
- Keep it aligned to the same horizontal reading column as the conversation.
- On desktop, it may use a sticky/fixed bottom container, but it must not cover the last answer paragraph or the source panel.
- Add bottom padding to the scroll area so the final message is never hidden behind the composer.
- On mobile, account for the on-screen keyboard and safe-area insets.

### 62.2 Text input behavior

- Use an auto-growing multiline text area with a sensible maximum height; after that height, the text area scrolls internally.
- Enter submits on desktop only when the text is non-empty and no IME composition is active.
- Shift+Enter inserts a newline.
- On mobile, use the platform-appropriate send action and do not make newline entry impossible.
- Preserve the draft when the user opens a menu, switches focus scope, or closes a temporary panel.
- Clear the draft only after the send operation has been accepted by the application.
- Disable Send for empty/whitespace-only input.
- During an active request, replace Send with a visible Stop/Cancel control when cancellation is supported.
- Prevent accidental double-submit while a request is being initiated.

### 62.3 Composer control row

The lower row should be organized in a stable order:

1. **Add/attach button (+)**
   - Opens a menu for supported input types.
   - Initially expose only working actions: attach local file, add a URL, or choose an existing notebook/source where supported.
   - If an action is unsupported on the current platform, hide it or show a clearly disabled explanation; do not make it appear functional.
   - Never silently upload or add an attachment before the user selects it.

2. **Source scope selector**
   - Show the current scope as a readable chip or menu.
   - Supported conceptual values:
     - "Web": search the web; do not silently include notebook content.
     - "Notebook": use the selected notebook's indexed sources and supported notebook context; do not silently perform web search.
     - "Hybrid": combine selected notebook context with web search and keep provenance distinct.
     - "Auto": let the backend choose a scope only when it can reliably explain the choice. This may be a later enhancement; do not make it the default if the current backend cannot implement it correctly.
   - For a notebook-specific page, preselect that notebook as context, but show the context explicitly.
   - For the global Search page, start with the actual product default selected by the implementation. Do not show a scope label that does not match the backend request.
   - The selection must be included in the API request, persisted with the turn where appropriate, and visible when reopening the thread.

3. **Research depth / mode selector**
   - Separate scope from depth. "Web" is a source scope; "Deep Research" is a research strategy. They are not interchangeable.
   - Offer "Quick Search" for one-pass or low-depth questions.
   - Offer "Deep Research" only when the multi-step research pipeline is implemented.
   - Offer "Academic" only if an academic-source provider/filter exists.
   - Offer notebook-specific operations through existing Notebook/Study features, not as fake search modes.
   - Each menu option needs a short description of what will happen.
   - The selected mode must be reflected in the backend request and thread metadata.

4. **Optional model selector**
   - Retain the existing model configuration where it already exists and works.
   - Do not invent a model picker or show models that the configured endpoint cannot serve.
   - Do not mix model selection with source scope.

5. **Send button**
   - Use a clear primary send action.
   - While a request is running, present Stop only if the server supports cancellation; otherwise show a non-interactive progress indicator and prevent duplicate requests.
   - On failure, restore Send and preserve the user's draft.

### 62.4 Context chips above or inside the composer

- Display selected files, URLs, and notebooks as removable chips/cards.
- Each chip must identify what is being included.
- A chip removal action removes that context from the pending request; it must not delete the underlying notebook source/file.
- If several notebooks can be selected, show the selected notebook names and allow the user to remove one independently.
- If a thread already has notebook context, display it persistently and make it editable through a clear action. Do not hide inherited context.
- Distinguish persistent thread context from one-message attachments.

### 62.5 Mention/autocomplete pattern

If Barrel implements @ mentions:
- Typing @ opens a searchable menu of available notebooks, files, notes, or other real context objects.
- Search results must be scoped to items the current user can access.
- Arrow keys move through suggestions; Enter selects; Escape closes.
- A selected item becomes a context token/chip; it must not remain an ambiguous literal @name string only.
- If this feature is not implemented end-to-end, do not advertise it in placeholder text.

## 63. Search and research behavior exposed by the UI

### 63.1 Quick Search

Quick Search is intended for focused questions and short research tasks.

The UI must:
- Start promptly and show actual request progress.
- Collect a bounded set of relevant results.
- Display concise source cards/links.
- Produce an answer with claim-level citations where the source association exists.
- Make it easy to ask a follow-up in the same thread.
- Clearly disclose when no results were found or search failed.

Do not label the current one-call RAG answer path as Deep Research. The source audit found that the current Chat path is primarily retrieval followed by a single model response, while current multi-step research is not equivalent to Perplexity-style web Deep Research.

### 63.2 Deep Research

Deep Research is a separate multi-step workflow, not merely a larger loading spinner or a different prompt string.

When implemented, its UI should include:
1. A clear indication that the user started a research task.
2. A visible plan or set of subquestions, if generated.
3. A progress area showing real stages, such as planning, searching, fetching/reading, extracting evidence, identifying gaps, and drafting the report.
4. Search iteration: the system may generate follow-up queries based on gaps in the material.
5. A source collection that grows as the task progresses.
6. A final structured report with citations, headings, and a source list.
7. A completion state with export actions for formats actually supported by Barrel.
8. A failure/cancelled state that preserves any useful results already collected.

Important:
- Progress labels must map to real backend events/stages.
- If a stage fails, show which stage failed and whether the user can retry it.
- Do not fake percentage completion when no reliable percentage is available. Use named stages or indeterminate progress.
- Do not present partial results as a complete report.
- Deep Research must use an actual orchestration loop or research endpoint; it must not be a cosmetic toggle over the existing one-shot answer request.

Perplexity's official Help Center describes Deep Research as a workflow that searches, reads, decides what to investigate next, refines its plan, and writes a detailed report. That is the level of behavior implied by the label.

### 63.3 Failure and fallback states for search

The current source audit found that some search/fetch errors are swallowed or filtered out. Fix the data path and the UI together.

- Distinguish "no results" from "provider unavailable", "request timed out", "page extraction failed", and "model response failed".
- Show a small, non-blocking status explaining what happened.
- Offer Retry where safe.
- Preserve the original user prompt.
- If some providers succeeded and others failed, show partial results with a warning instead of discarding all successes.
- If web search failed but notebook retrieval succeeded, clearly label the answer as notebook-only.
- Never imply that the web was searched when it was not.
- Never silently downgrade Hybrid to Notebook or Web without explaining the fallback.

## 64. Assistant answer actions

Place a compact action row at the end of each assistant answer. Keep it visually secondary to the answer.

Actions and required behavior:

1. **Copy**
   - Copy the answer's text in a useful format.
   - Show a brief confirmation that copying succeeded.
   - Do not copy hidden metadata or UI labels.

2. **Good / Bad feedback**
   - Capture user feedback only if an actual feedback endpoint or local feedback store exists.
   - Avoid requiring a long form for a simple rating.
   - Do not display feedback controls as decoration.

3. **Regenerate**
   - Re-run the answer for the same user turn only if the backend supports it.
   - Make it clear that a new answer version is being generated.
   - Do not create a duplicate user prompt or silently discard the prior answer.
   - Preserve the previous version or use a defined replacement strategy.

4. **Save to notebook**
   - Open a notebook picker.
   - Show destination notebook and what will be saved (answer, selected excerpt, or source).
   - Confirm the action and report success/failure.
   - Do not automatically save every web result as a permanent notebook source.

5. **Export**
   - Offer only formats supported by the existing export layer.
   - Export the current answer or full thread according to a clearly labelled choice.
   - Keep citations and source metadata in the export where the format supports it.

6. **More**
   - Keep less-frequent actions here: report a problem, view answer metadata, or delete a turn if the backend supports safe deletion.
   - Do not put destructive actions next to Copy or Feedback.

## 65. Related follow-up suggestions

Perplexity often offers suggested questions that help continue the topic. Use this pattern carefully.

- Place suggested follow-ups after the assistant answer and before the composer.
- Suggestions must be based on the actual answer, sources, or user question.
- Each suggestion must be a complete follow-up prompt.
- Clicking one fills or submits the prompt according to a consistent interaction. Prefer filling the composer first if accidental sends are a concern.
- Keep the number small (usually two to four).
- Do not repeat the same generic prompts such as "Tell me more" for every answer.
- Do not show suggestions while the answer is still streaming unless they are clearly marked as provisional.

## 66. Library / history screen — detailed behavior

The Library is the persistent home for previous research threads. It must use the same underlying session data as the sidebar recents.

### 66.1 Page structure

1. Page title: "Library".
2. Search field: searches thread titles and message content where the backend supports full-text search.
3. Filter controls: notebook, date range, pinned/archive state, and session type only when the corresponding metadata exists.
4. Sort control: newest first and oldest first at minimum.
5. Main result list: each item shows title, preview of the last meaningful message, updated time, and notebook/context indicator where relevant.
6. Empty state: explain that new conversations will appear here and provide a button to start one.
7. No-results state: preserve the query and explain that no matching threads were found.

### 66.2 Thread list item

Each row/card should provide:
- Thread title.
- Short preview.
- Updated time formatted according to locale.
- Notebook label when applicable.
- Pinned state when applicable.
- A clear click target to open the thread.
- An overflow action menu for rename, pin/unpin, archive/unarchive, and delete.

Do not show ratings, message counts, or source counts unless those values are real and useful.

### 66.3 Search behavior

- Search should debounce keystrokes to avoid one request per character.
- Show a loading state while querying.
- Preserve the entered search query when a result is opened and the user returns to the Library, if practical.
- Search should match content in long threads, not only titles, once backend full-text search is implemented.
- If only title search is available, label/describe that limitation honestly.
- Search results should identify the matched snippet so the user understands why the thread matched.

### 66.4 Archive and delete

- Archive is reversible and must not delete the source data.
- Delete requires confirmation and must clearly explain whether the operation is permanent.
- If deleting a notebook-linked thread, do not delete the notebook or its sources unless a separate explicit deletion operation exists.
- Handle server failure by keeping the item visible and showing an error.

## 67. NotebookLM capabilities inside the Perplexity-inspired shell

This is a critical Barrel-specific requirement. The new Search/Thread shell must not make the product a web-search-only chat client.

### 67.1 Notebook context selection

- The user must be able to start from a notebook page and ask questions against that notebook.
- The user must also be able to start from global Search and explicitly attach one or more notebooks as context, where the data model supports it.
- Show the active notebook context in the composer and thread header.
- Distinguish source scope from notebook selection.
- Removing a notebook context from the composer must not delete the notebook.

### 67.2 Sources and notebook objects

Preserve access to:
- Imported source files and URLs.
- Source previews and metadata.
- Notes.
- Chat history.
- Study materials and study sets.
- Reports and guides.
- Existing audio/podcast-related UI or artifacts if they remain in the product; do not delete them as part of this UX work.
- Existing document and export workflows.
- Existing notebook search and source management.

Do not assume these objects are all currently indexed into the same RAG index. The earlier audit found that notebook source indexing, note/chat search, and Chat retrieval are not fully unified. The implementation must connect the existing capabilities through explicit supported APIs and must not pretend that all notebook objects are already part of Chat retrieval.

### 67.3 Notebook tools exposed in conversation

Where a real backend/API action exists, let the user invoke notebook capabilities from the thread without navigating away. Examples:
- Search this notebook.
- Summarize selected sources.
- Create or edit a note.
- Generate a study set.
- Generate a report or guide.
- Export an existing artifact.

Rules:
- Show a result preview before creating or replacing persistent notebook artifacts.
- Ask for confirmation before overwriting or deleting.
- Identify which notebook receives the output.
- Keep these operations in a visible activity/result area in the thread.
- If no API exists, keep the feature in its existing Notebook UI and record the missing integration as a backend task. Do not add a fake chat tool button.

### 67.4 Web results versus saved notebook sources

- Web search results used for one answer should be represented as temporary/session sources unless the user explicitly saves/imports them into a notebook.
- A source imported into a notebook becomes a persistent notebook source with its own stable ID and provenance.
- The UI must distinguish "used in this answer" from "saved in notebook".
- Adding a web result to a notebook must be a deliberate action.

## 68. Share, export, and thread-level actions

- Keep thread-level actions in the header or overflow menu.
- Sharing must be disabled until a real share mechanism and privacy policy exist. Do not publish private threads by generating a public URL without consent.
- Export may use the existing export capabilities. The user must be able to distinguish export of one answer from export of the entire thread.
- Include citations in Markdown/PDF/DOCX output when technically supported.
- If export generation fails, preserve the thread and provide a retry action.
- A share link, if implemented later, must clearly disclose its access scope and whether the content is public or private before creation.

## 69. Responsive behavior — explicit rules

### 69.1 Desktop (wide viewport)

- Sidebar is visible by default.
- Main conversation is centered within the remaining workspace.
- Source panel can open beside the answer.
- Composer stays aligned to the main reading column.
- Sidebar and source panel scroll independently.
- Do not allow the source panel to compress the answer to an unreadable width; switch to overlay behavior before that happens.

### 69.2 Tablet / medium viewport

- Sidebar may default to collapsed or become an overlay drawer.
- The source panel should overlay or open as a drawer.
- Keep the main answer readable; do not force three narrow columns.
- Composer controls may wrap to a second row without overlapping the textarea.
- Touch targets must remain comfortable.

### 69.3 Mobile / narrow viewport

1. Use a single-column conversation layout.
2. Open the sidebar through a clearly visible menu control.
3. Close the sidebar after the user selects a destination.
4. Keep the composer fixed/sticky near the bottom while accounting for the mobile keyboard and safe-area insets.
5. Keep the send/stop control reachable without horizontal scrolling.
6. Place secondary composer controls in a compact menu or a second row; do not shrink them to tiny icons.
7. Show source details in a bottom sheet or full-height drawer.
8. Provide a visible close action and preserve the answer position when the source sheet closes.
9. Tables and code blocks may scroll horizontally within their own container; the entire page must not become horizontally scrollable.
10. Avoid hover-only actions. All thread, source, and sidebar actions must work with touch.
11. Keep long answers readable; do not reduce the body font to fit a desktop layout.
12. The prompt composer must not cover the last conversation message. Add sufficient scroll padding.

## 70. Persian RTL and English LTR requirements

Barrel supports Persian and English, so the UX must not be implemented as an English-only layout with a superficial text-direction toggle.

- Determine direction from the active locale and apply it at the correct application/layout boundary.
- In Persian RTL, mirror directional navigation and alignment where appropriate.
- Keep external URLs, domains, code, file paths, and technical identifiers LTR even inside RTL paragraphs.
- Keep citation markers adjacent to the claim they support; verify punctuation and marker order in RTL.
- Source panel placement should feel natural in RTL and must not reverse the reading order of source excerpts.
- Composer controls should remain in a logical order; do not mechanically reverse all icons.
- Menus, popovers, tooltips, and dropdowns must anchor correctly in both directions.
- Test long English titles in a Persian sidebar and Persian text in source cards.
- Test mixed Persian/English paragraphs, inline code, Markdown tables, citations, and numbered lists.
- Do not change fonts or the existing type scale as part of RTL support; preserve Part XIV.

## 71. Loading, streaming, error, and empty states

Every asynchronous surface must have explicit states. Avoid blank screens and unexplained spinners.

### 71.1 Home screen

- Initial load: show stable shell and a lightweight loading placeholder only where needed.
- No notebooks: explain how to create/import one.
- No history: show a clear first-question prompt.
- API unavailable: keep the composer available if possible and show a useful error when sending.

### 71.2 Thread load

- Loading: preserve header/sidebar and show message placeholders in the reading column.
- Not found/deleted: show a clear not-found state and a path back to Library.
- Permission error: explain that this thread cannot be accessed; do not show another user's content.
- Network error: show retry without clearing the route.

### 71.3 Assistant request

Represent the actual lifecycle:
- idle
- submitting
- searching (only when real web search is running)
- retrieving_notebook (only when notebook retrieval is running)
- fetching_sources (only when pages are being fetched)
- generating
- completed
- partial
- failed
- cancelled

These are UI state concepts; map them to actual backend events or request state. Do not display stages that the server does not report or cannot reliably infer.

### 71.4 Partial success

- If search succeeds but one page extraction fails, keep the successful results.
- If notebook retrieval succeeds but web search fails, label the answer's scope accurately.
- If the model fails after sources are retrieved, preserve the retrieved sources and let the user retry generation.
- If some sources are inaccessible, identify them as unavailable and keep valid sources.
- Never convert an error into a generic unsourced answer without telling the user.

### 71.5 Stop/cancel

- Stop should cancel the current request where the backend supports cancellation.
- A stopped response should be marked as cancelled/partial, not complete.
- Preserve partial content and sources where safe.
- Do not allow a stale cancelled request to overwrite a newer response.

## 72. Keyboard, accessibility, and interaction quality

- All interactive controls must be reachable by keyboard.
- Focus indicators must be visible and consistent with the existing theme.
- Every icon-only control must have an accessible name and tooltip where appropriate.
- Use semantic buttons, links, headings, lists, and dialogs.
- Dropdowns and menus must support Arrow keys, Enter, and Escape.
- Dialogs must manage focus, close on Escape when safe, and return focus to the trigger.
- Citation buttons must expose an accessible label identifying the source number/title.
- Do not encode state using color alone; add text, icon, or accessible state.
- Maintain sufficient contrast using the current palette; if a specific component fails contrast, make a local token-compatible adjustment rather than a global theme change.
- Respect reduced-motion preferences.
- Do not animate every message or panel. Use restrained transitions for opening/closing drawers and menus.
- Avoid layout shifts during streaming and panel transitions.
- Prevent duplicate submission through both UI state and server/request safeguards.

## 73. Information architecture and component mapping to the existing Barrel repository

Use the current repository as the starting point. Do not rebuild the UI from scratch or introduce a second parallel chat implementation.

| UX responsibility | Existing code to inspect first | Required direction |
|---|---|---|
| Global application shell | ui/src/routes/+layout.svelte | Own shared sidebar, responsive navigation, and workspace layout. |
| Global Search/Home | ui/src/routes/+page.svelte | Evolve into the clean new-search surface and global thread entry point. |
| Library/history | ui/src/routes/library/+page.svelte | Reuse for searchable session history; do not create disconnected history storage. |
| Notebook screen | ui/src/routes/n/[slug]/+page.svelte | Preserve notebook source/study workflows and integrate contextual chat. |
| Composer | ui/src/lib/components/Composer.svelte | Extend into the single shared composer with scope, depth, attachments, and proper state. |
| Conversation state | ui/src/lib/conversation.svelte.ts | Maintain independent sessions/requests, drafts, cancellation, and streaming state. |
| Message/answer | ui/src/lib/components/Turn.svelte | Render user prompts, structured assistant answers, actions, and loading/error states. |
| Web/source list | ui/src/lib/components/WebSources.svelte | Use stable source records and connect to citations/source panel. |
| Inline citations | ui/src/lib/components/CitedText.svelte | Make every citation an accessible, stable source selector. |
| Notebook source browsing | Contents.svelte, SourcePane.svelte, SearchPane.svelte | Preserve existing notebook UI and reuse source data where appropriate. |
| Notes/study | NotePane.svelte, StudyPane.svelte | Preserve capabilities; expose from conversation only through real APIs. |
| API contracts | ui/src/lib/api.ts | Add typed scope/session/source actions only after inspecting the server contract. |
| Global visual system | ui/src/app.css | Preserve existing tokens and visual identity per Part XIV. |

The table is a map for inspection, not permission to assume that every desired API exists. Verify actual route names, types, and server behavior before editing.

### 73.1 Avoid duplicate component systems

- There must be one shared composer implementation or one clearly shared component family; do not maintain separate home and notebook composers with divergent behavior.
- There must be one canonical thread/session model.
- There must be one canonical source record format for inline citations, the Sources tab, and the source panel.
- There must be one clear owner for active request state.
- Do not duplicate notebook source-management logic inside the global chat page.

### 73.2 Backend/UI truthfulness

The audit identified backend gaps: Chat currently behaves primarily as retrieval followed by one model call, tool definitions are not passed into the current answer call, some search/fetch errors are discarded, and notes/chats are not fully unified with source indexing. Therefore:

- Do not represent a new UI action as implemented until its API path exists.
- If the UI requires a backend capability, list the exact missing API/contract and implement it in a separate, testable step.
- Never mock a successful search, citation, notebook action, export, or cancellation in production code.
- Make error and partial-success contracts explicit.
- Keep Web search sources temporary/session-scoped unless the user explicitly imports them into a notebook.

## 74. Suggested implementation sequence for the coding agent

Implement in small, reviewable phases. Do not attempt a one-shot rewrite.

### Phase A — Inspect and map

1. Read the current UI components, routes, CSS tokens, state stores, and server API definitions named in Section 73.
2. Write a short implementation map in the PR description: which existing component will own each new behavior and which backend APIs are missing.
3. Record current screenshots or a visual baseline if the project already has a screenshot workflow.
4. Do not change theme tokens during this phase.

### Phase B — Shell and navigation

1. Implement or consolidate the shared app shell in the existing layout.
2. Add responsive sidebar behavior.
3. Add stable navigation for Search, Library, Notebooks, Settings, and only the currently supported study destinations.
4. Add recent-thread rows backed by the canonical session data.
5. Implement rename/pin/archive/delete only against real server operations.
6. Verify that opening and switching threads does not lose their state.

### Phase C — Home and shared composer

1. Simplify the home screen around one primary composer.
2. Reuse the same composer in the conversation thread and notebook context where practical.
3. Implement text input semantics, attachment menu, scope selector, and research-depth selector.
4. Make the selected scope and depth part of the request contract.
5. Keep the existing theme unchanged.

### Phase D — Thread and answer rendering

1. Render user prompt and assistant answer as distinct, readable blocks.
2. Support structured Markdown, streaming where available, and stable scroll behavior.
3. Add answer action row with only implemented actions.
4. Preserve thread continuity and independent request state.
5. Add related follow-up suggestions only after answer generation and only when supported.

### Phase E — Citations and source side panel

1. Normalize source records around stable IDs.
2. Connect inline citations to exact source records.
3. Implement the desktop side panel and mobile drawer.
4. Display supporting excerpts and original-source actions.
5. Preserve source/answer scroll context.
6. Handle unavailable sources and extraction failures explicitly.

### Phase F — Library and notebook integration

1. Make Library a searchable view of the same session records used by the sidebar.
2. Add filters and sorting backed by real metadata.
3. Connect notebook context to global Search and thread composer.
4. Preserve the existing notebook source, note, study, report, guide, and export workflows.
5. Add chat tool actions only when their backend APIs exist and are tested.

### Phase G — Research orchestration

1. Repair and instrument the current Quick Search path.
2. Ensure provider errors and partial results reach the UI.
3. Implement the actual multi-step Deep Research orchestration separately.
4. Map backend research events to visible progress states.
5. Generate a report artifact with source provenance and supported export actions.
6. Do not label the current one-shot chat path as Deep Research.

### Phase H — Responsive, RTL, and accessibility

1. Validate wide desktop.
2. Validate medium/tablet widths.
3. Validate narrow mobile layouts and keyboard interaction.
4. Validate Persian RTL and English LTR, including mixed-direction text.
5. Validate keyboard-only navigation and focus management.
6. Check reduced motion and contrast without replacing the theme.

### Phase I — Validation and delivery

1. Add/update UI tests for the core flows below.
2. Add/update backend tests for new contracts and failure paths.
3. Run all builds, tests, Android packaging, and release validation only through GitHub Actions, in accordance with the repository owner's CI-only requirement.
4. Do not run local build/test/package commands.
5. Report which workflows ran, their actual result, and any unverified capability.
6. Do not claim production-ready or tested status when a workflow did not run or failed.

## 75. Required end-to-end acceptance scenarios

The implementation is incomplete until these scenarios work with real data and real API responses.

### Scenario 1 — Start a new web search

1. Open Barrel.
2. The home screen displays the current theme and a prominent composer.
3. Select Web scope.
4. Enter a question and submit.
5. A new thread is created.
6. The user prompt appears in the thread.
7. The UI shows actual search/generation activity.
8. The answer appears with citations linked to stable source records.
9. The thread appears in Sidebar recents and Library.
10. Refresh the page; the same thread and sources still load.

### Scenario 2 — Inspect a citation

1. Open a thread with a cited answer.
2. Click a citation marker.
3. The source panel opens without navigating away.
4. The matching source is selected.
5. The supporting passage is visible.
6. The original source can be opened.
7. Close the panel.
8. The thread remains at the same answer and scroll position.

### Scenario 3 — Continue a conversation

1. Open an existing thread.
2. Submit a follow-up question.
3. The new user message is appended to the same thread.
4. The backend receives the required prior context.
5. The answer refers to the previous discussion when relevant.
6. Refresh and verify that both turns remain visible.

### Scenario 4 — Search within a notebook

1. Open a notebook.
2. Start a contextual question from the notebook.
3. The composer shows the notebook context.
4. Select Notebook scope.
5. Submit a question answerable from notebook sources.
6. The response cites the correct internal source records.
7. Clicking a citation opens the internal source detail/page.
8. No web source is falsely claimed.

### Scenario 5 — Hybrid research

1. Start a new thread or open an existing thread.
2. Select a notebook and Hybrid scope.
3. Submit a question requiring both internal material and current web information.
4. The backend performs both retrieval paths.
5. The answer distinguishes web citations from notebook citations.
6. If one path fails, the UI shows partial success and does not mislabel the answer.

### Scenario 6 — Deep Research

1. Select Deep Research only when the feature is available.
2. Submit a broad question.
3. The UI displays the real plan/stages received from the backend.
4. The research process performs multiple search/read/refinement steps.
5. The source collection grows during the task.
6. The final output is a structured report with source links.
7. A supported export action produces a valid artifact.
8. Cancellation and partial failure preserve useful completed work.

### Scenario 7 — Manage Library history

1. Open Library.
2. Search by a phrase that appears in a prior message.
3. Open the matching thread.
4. Return to Library and verify the query/filter state is retained.
5. Rename the thread and verify the title updates in Library and Sidebar.
6. Pin and unpin it.
7. Archive and restore it.
8. Delete another test thread only after confirmation.

### Scenario 8 — Attach and save a source

1. Start a web search or open a thread.
2. Add a URL or file through the attachment menu.
3. Verify that the attachment chip correctly identifies the item.
4. Submit a question using that item.
5. Inspect the resulting source/citation.
6. Explicitly save/import the source to a chosen notebook.
7. Verify that the saved notebook source is persistent and distinct from the temporary session source.

### Scenario 9 — Mobile and RTL

1. Open the same thread at a narrow mobile width.
2. Open and close the sidebar.
3. Submit a follow-up while the keyboard is visible.
4. Open a citation in the source drawer and close it.
5. Verify the answer position is preserved.
6. Repeat in Persian RTL.
7. Verify code, domains, filenames, URLs, and inline citations remain correctly ordered.

### Scenario 10 — Search failure

1. Force or simulate a provider timeout in a controlled test.
2. Submit a Web-scope question.
3. Verify the UI reports that web search failed.
4. Verify the prompt remains available for retry.
5. If another provider succeeded, display partial results.
6. Verify the UI never presents an unsourced generic answer as if it were web-grounded.

## 76. Test coverage checklist

- [ ] Home screen first-load and empty state.
- [ ] New thread creation.
- [ ] Thread persistence after refresh.
- [ ] Sidebar navigation and collapse.
- [ ] Recent thread sorting and grouping.
- [ ] Rename/pin/archive/delete flows.
- [ ] Library search, filter, and sort.
- [ ] Shared composer on home and thread.
- [ ] Enter/Shift+Enter behavior and IME handling.
- [ ] Attachment menu and attachment removal.
- [ ] Web/Notebook/Hybrid scope selection.
- [ ] Quick Search and Deep Research are distinct.
- [ ] Streamed response does not cause layout jumps, if streaming exists.
- [ ] Separate concurrent request state per thread.
- [ ] Stop/cancel does not allow stale responses to overwrite newer ones.
- [ ] Citation opens the correct source panel record.
- [ ] Source excerpt/page metadata is accurate.
- [ ] Source panel preserves thread scroll.
- [ ] Missing source and extraction failure states.
- [ ] Notebook source, note, study, report, guide, and export workflows remain available.
- [ ] Temporary web sources are not silently imported into notebooks.
- [ ] Share/export actions are only enabled when implemented.
- [ ] Desktop, tablet, and mobile layouts.
- [ ] Persian RTL and English LTR.
- [ ] Keyboard-only interaction and visible focus.
- [ ] Reduced motion and accessible labels.
- [ ] Provider failure and partial-success handling.
- [ ] GitHub Actions CI and Android workflows pass.
- [ ] No local build/test/package command was run.

## 77. Explicit non-goals and prohibited shortcuts

Do not do any of the following:

1. Do not change Barrel's current visual theme, palette, typography, or Claude-inspired character.
2. Do not copy Perplexity's logo, wordmark, exact colors, proprietary assets, or exact visual identity.
3. Do not replace Barrel's notebook model with a generic Perplexity-style chat history.
4. Do not remove NotebookLM capabilities to simplify the new shell.
5. Do not create a fake Deep Research toggle over the existing one-shot chat flow.
6. Do not show tabs for unsupported result types.
7. Do not show source citations that are not linked to stable supporting source records.
8. Do not silently drop web-search, fetch, or model errors.
9. Do not permanently save every transient web result into a notebook automatically.
10. Do not add non-functional sidebar items, model options, menu actions, or decorative buttons.
11. Do not create separate home, notebook, and thread composers with inconsistent behavior.
12. Do not use hard-coded sample threads or fake source counts in production.
13. Do not introduce a new CSS theme or replace design tokens.
14. Do not rewrite the entire frontend before mapping existing routes and components.
15. Do not run local build, test, Android package, or release commands.
16. Do not modify the existing documentation files that predate this audit unless explicitly instructed. This comprehensive specification is the target document for this UX work.
17. Do not start implementation work that violates the repository's existing license restrictions. Resolve the licensing/authorization blocker identified in the earlier audit first.

## 78. Reference material and interpretation

Use these references to understand the interaction patterns. They are references, not pixel-perfect reproduction targets.

### Official Perplexity product references

- [Perplexity changelog — Memory and streamlined UI (December 4, 2025)](https://www.perplexity.ai/changelog/what-we-shipped---december-5th)
  - Conversation-style user message bubbles.
  - Universal result tabs such as Links, Images, Videos, Shopping, and Places.
  - Library at the top of the sidebar.
  - Recent threads with rename/delete actions and customizable shortcuts.

- [Perplexity Help Center — What is a Session?](https://www.perplexity.ai/help-center/en/articles/10354769-what-is-a-thread)
  - Session continuity across follow-up questions.
  - Initial query, follow-ups, assistant answers, and used sources retained together.
  - Session history, search, sorting, management, and export/share actions.
  - Help Center page last modified December 9, 2026.

- [Perplexity Help Center — What is Pro Search?](https://www.perplexity.ai/help-center/en/articles/10352903-what-is-pro-search)
  - Multi-search behavior for complex questions.
  - Source reading and synthesis.
  - Citation and follow-up continuity.
  - Distinction between quick/basic search and more involved search behavior.

- [Perplexity Help Center — What is Deep Research?](https://www.perplexity.ai/help-center/en/articles/10738684-what-is-research-mode)
  - Iterative research: search, read, decide what to inspect next, refine the plan, and produce a detailed report.
  - Use for report-style multi-source tasks, not quick factual answers.
  - Help Center page last modified November 19, 2026.

- [Perplexity changelog — source verification and source side panel (July 27, 2026)](https://www.perplexity.ai/changelog/role-based-access-controls-api-credentials-and-brain-for-max)
  - Inspect an individual citation while retaining the surrounding answer.
  - Compare sources side-by-side.
  - Continue the conversation using inspected evidence.
  - Check source support only when claim-level verification is actually implemented.

- [Perplexity changelog — current product updates](https://www.perplexity.ai/changelog)
  - Use for current interaction patterns, but re-check the relevant feature page before implementing a feature whose behavior may have changed.

### Supplemental visual reference

- [Perplexity desktop UI snapshot — week of November 30, 2026](https://ai-portal-library.dev/portals/perplexity/2026-11-30)
  - A third-party archived screenshot and analysis of the desktop landing screen.
  - Use only as a visual reference for hierarchy and layout; official product documentation and actual behavior take precedence.

### How to use the references

- Compare behavior, not brand styling.
- Prefer the explicit Barrel requirements in Parts XIV and XV whenever a reference product behaves differently.
- The Barrel source audit is the authority on what already exists in this repository.
- If a referenced Perplexity feature has no equivalent backend capability in Barrel, record it as a future capability or a backend prerequisite; do not create a non-working imitation.

---

## Final implementation instruction — read before touching UI code

Build a Perplexity-inspired research experience inside Barrel, not a Perplexity clone. Preserve Barrel's existing Claude-inspired visual theme exactly in spirit and keep all current NotebookLM-grade features. Implement the interface region-by-region and interaction-by-interaction using Parts XIV and XV as binding requirements. Inspect existing code and server contracts before making changes. Reuse the existing shell, routes, composer, conversation state, Turn, WebSources, CitedText, notebook panes, and API layer wherever practical. Make every visible control functional, every citation traceable, every scope selection truthful, and every error visible. Implement Quick Search and multi-step Deep Research as distinct behaviors. Treat the source side panel, Library/session history, responsive behavior, RTL/LTR support, and notebook integration as first-class requirements. Do not perform a full rewrite, do not invent backend success, do not remove existing capabilities, do not alter the visual identity, and do not run local build/test/package commands. Validate through GitHub Actions only. If any requirement cannot be implemented because the backend or license does not permit it, document the blocker explicitly instead of shipping a fake UI.
