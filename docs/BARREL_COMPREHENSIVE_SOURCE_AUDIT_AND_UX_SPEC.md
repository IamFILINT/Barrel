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
