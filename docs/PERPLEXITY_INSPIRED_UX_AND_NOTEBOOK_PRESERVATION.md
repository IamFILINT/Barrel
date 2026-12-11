# Barrel UX Evolution: Perplexity-Inspired Research Experience with NotebookLM-Grade Notebook Workflows

> **Document type:** Product direction, UX specification, repository audit, and implementation prompt  
> **Target repository:** `IamFILINT/Barrel`  
> **Target branch:** `docs/perplexity-inspired-ux-spec`  
> **Audit baseline:** repository default branch `main`, inspected on 2026-12-11  
> **Primary objective:** Move Barrel's interaction model and visual hierarchy toward a modern Perplexity-style answer/research engine while retaining and integrating the existing NotebookLM-style notebook capabilities.  
> **Implementation rule:** This is an evolution of the existing product and codebase, not a rewrite.

---

## 1. Product direction

Barrel should become a **research-first AI workspace**: the speed, clarity, and conversational search experience of Perplexity, combined with the persistent, source-grounded knowledge workspace and study tools associated with NotebookLM.

The desired change is not "turn NotebookLM into a search box" and it is not "copy Perplexity and discard notebooks." It is:

- **Perplexity-inspired UX:** search-first entry point, clean conversational thread, compact user message bubbles, readable answer typography, visible source cards and citations, clear search/research activity, follow-up prompts, persistent navigation, and a focused composer.
- **NotebookLM-inspired capability model:** notebooks, source collections, imported documents, source-grounded RAG, source inspection, verified citations, notes, study guides, flashcards, quizzes, mind maps, tables, slides, infographics, audio overviews, and saved conversations.
- **Barrel identity:** retain the product name, local-first data model, privacy boundaries, portable notebook storage, checked quotations, and existing technical foundation.

The notebook should become the **persistent research context** behind the conversation, not a separate product area that feels disconnected from chat.

### Product promise

> Ask anything. Search the web. Research your own sources. Combine both. Verify every important claim. Keep the work in a notebook and turn it into useful study material or documents.

## 2. Non-negotiable principles

1. **Preserve working features.** Do not remove, silently disable, or regress an existing notebook, source, citation, study, report, export, or concurrent-chat capability as a shortcut to a visual redesign.
2. **Unify workflows, not necessarily every screen.** Search, chat, notebook, sources, notes, and study tools should feel like one product with coherent navigation and shared context.
3. **Search-first, notebook-aware.** A user can begin with a web question, a notebook question, or a question that combines both.
4. **Make context visible.** Users must understand whether an answer used web sources, notebook sources, both, or neither.
5. **Citations remain inspectable and verifiable.** Do not replace real citations with decorative source chips or fabricated references.
6. **Local-first remains true.** Notebook files, indexes, notes, conversations, and generated artifacts remain under the existing local storage model unless a documented product decision explicitly changes this.
7. **Keep existing platform targets working.** The app is Android-first in its product promise but the repository currently supports desktop and web delivery too. Do not regress Linux, macOS, Windows, web, or Android.
8. **Responsive from the beginning.** Desktop can use multiple columns; phones must retain a clear single-column flow and thumb-friendly navigation.
9. **Accessibility and localization are product requirements.** Preserve keyboard navigation, screen-reader semantics, reduced-motion behavior, Persian translations, and RTL layout.
10. **No fake functionality.** Do not show a control as enabled if the underlying operation is not implemented and connected. Distinguish implemented, partial, planned, and unavailable states.
11. **No provider or endpoint secrets in the client or documentation.** Follow the repository's current endpoint and secret-handling policy.
12. **No local builds or tests.** All compilation, type checks, tests, packaging, and release validation must run through GitHub Actions. This is a mandatory project constraint.

## 3. Reference-product research and design interpretation

The following research was performed against public product documentation and current product-update pages. These are reference patterns, not a request to reuse proprietary assets.

### 3.1 Perplexity patterns to adopt

- Search input is the primary focal point on the landing/new-thread state.
- The input supports context selection (for example, web focus or source scope) and file attachment.
- Results are delivered as a direct answer, not merely a list of links.
- Citations are clickable and lead to inspectable sources.
- Search/research activity is visible enough to communicate what the system is doing.
- Follow-up questions continue the same thread naturally.
- A persistent sidebar makes Search, history/library, saved collections/spaces, and settings easy to reach.
- The answer thread can expose result categories/tabs above the response when those categories exist in the product.
- User messages are visually distinct and compact; assistant answers remain spacious and readable.
- Thread actions such as rename, delete, save, and share should be easy to discover without dominating the screen.

### 3.2 ChatGPT patterns to adopt

- A consistent global navigation shell with a clear new-chat action and access to recent conversations/projects.
- A multipurpose composer with attachment and tool/mode controls, while keeping the text-entry area visually dominant.
- Clear separation between the conversation itself and optional tools, files, projects, or workspace context.
- Responsive behavior that does not let the sidebar or tool chrome overwhelm the chat on mobile.
- Rich answer content should remain part of the conversation rather than forcing every output into a separate page.

### 3.3 What not to copy

Do not copy Perplexity or ChatGPT logos, names, proprietary illustrations, exact icon artwork, exact proprietary copy, or protected brand assets. Do not use screenshots as production UI assets. Recreate the **interaction grammar and broad layout principles** with Barrel's own design tokens, icons, typography, and visual identity.

### 3.4 Reference links

- Perplexity, Getting started: https://www.perplexity.ai/en-GB/hub/blog/getting-started-with-perplexity
- Perplexity, streamlined conversational UI and universal result tabs: https://www.perplexity.ai/changelog/what-we-shipped---december-5th
- ChatGPT release notes and current product experience updates: https://help.openai.com/en/articles/6825453-chatgpt-release-notes

Reference observations should be rechecked during implementation because these products evolve frequently.

---

## 4. Repository audit: current state

This section records concrete observations from the inspected `main` branch. It is a focused product/UX and integration audit, not a claim that every line of the repository has been formally verified.

### 4.1 Repository and stack

- Repository: `IamFILINT/Barrel`
- Default branch: `main`
- Visibility at audit time: public
- Root structure includes `crates/`, `ui/`, `docs/`, `site/`, `.github/workflows/`, `ARCHITECTURE.md`, and `README.md`.
- Backend: Rust workspace; core domain and retrieval logic in `crates/core`; Axum API/server in `crates/server`; Tauri desktop/mobile integration in `crates/desktop`; speech in `crates/speech`; CLI in `crates/cli`.
- Frontend: Svelte 5, SvelteKit, TypeScript, Vite, Playwright.
- UI route entry points include:
  - `ui/src/routes/+page.svelte` — general chat landing/thread.
  - `ui/src/routes/library/+page.svelte` — notebook library.
  - `ui/src/routes/n/[slug]/+page.svelte` — notebook workspace.
  - `ui/src/routes/settings/+page.svelte` — settings.
- Shared styling is primarily in `ui/src/app.css`; reusable components are under `ui/src/lib/components/`.

### 4.2 Current visual language

The current interface has a deliberate editorial/book-like design:

- Global typography uses Literata Variable as the principal serif family.
- The global palette is paper/ink based, with a red rubric accent.
- CSS variables include `--page`, `--raised`, `--sunken`, `--ink`, `--ink-2`, `--line`, `--rubric`, and a serif-first type scale.
- The global content measure is narrow (`--measure: 34rem`); the general chat page itself uses a maximum width around 48rem.
- The chat landing has a centered greeting, suggestion chips, and a single composer dock.
- The result feels like a refined digital book or notebook. It does not yet read visually as a fast, modern answer engine.

**Design implication:** introduce a more neutral, modern sans-serif-first interface hierarchy, stronger spatial structure, and a persistent workspace shell. Literata may remain available for selected long-form reading or editorial surfaces, but it should no longer dictate every control, label, and chat interaction.

### 4.3 General chat route

In `ui/src/routes/+page.svelte`:

- A single general chat notebook is created/reused under a stored chat slug.
- Chat history is opened in a native dialog rather than shown in a persistent sidebar.
- The page header contains the Barrel mark, history, library, language, and theme controls.
- The landing state centers the greeting and suggestions.
- The source strip appears above the composer when sources exist.
- The composer is sticky at the bottom during a conversation.
- The general chat page owns source inclusion/exclusion state.
- The general chat flow has a separate `AddSources` dialog.

**UX gap:** no persistent navigation rail, no clear first-class Search/Web/Notebook mode selector, no visible research scope, and no unified navigation between a general search thread and a named notebook. The home experience is closer to a minimalist Notebook chat than a search-first answer engine.

### 4.4 Notebook route

In `ui/src/routes/n/[slug]/+page.svelte`:

- The notebook page composes many existing capabilities: notebook heading, conversation, contents, sources, notes, reports, study panes, style dialog, research dialog, and other sheets.
- The `Contents` component organizes Sources, Study, Notes, and Conversations.
- On wide screens the notebook has a dedicated contents column; on medium screens it becomes a drawer; on phones it becomes a bottom strip/sheet.
- Source, note, and study items open in panes/sheets.
- The route includes notebook-level chat, guide/overview handling, study flows, reports, and research-related behavior.

**UX gap:** the route is functionally rich but its structure is notebook-first and pane/sheet-heavy. The user should not have to understand a complex collection of separate panels before asking a question. The redesigned workspace should put the thread and composer at the center, while making the notebook's sources and artifacts easy to inspect in contextual side panels/drawers.

### 4.5 Existing frontend components to preserve and reuse

The audit found existing components including:

- `Composer.svelte`
- `Turn.svelte`
- `WebSources.svelte`
- `Contents.svelte`
- `SearchPane.svelte`
- `SourcePane.svelte`
- `NotePane.svelte`
- `StudyPane.svelte`
- `Guide.svelte`
- `DraftPane.svelte`
- `NotebookHeading.svelte`
- `AddSources.svelte`
- `ReportDialog.svelte`
- `StudyDialog.svelte`
- `AudioOverview.svelte`
- `CitedText.svelte`
- `PageView.svelte`
- `DropZone.svelte`
- `ThemeSwitch.svelte`
- `LanguageSwitch.svelte`

Do not discard these components just to make the markup look simpler. Inspect their props, event contracts, API dependencies, keyboard behavior, and responsive behavior before changing component boundaries.

### 4.6 Existing capabilities advertised by README

The current README advertises:

- Import of PDF, Word, EPUB, Markdown, plain text, web pages, YouTube captions, and audio/video recordings transcribed on-device.
- OCR for scanned PDFs.
- SQLite FTS5/BM25 plus EmbeddingGemma semantic retrieval and weighted reciprocal-rank fusion.
- Autonomous web search that generates queries and cites retrieved pages.
- Saving answers to notes.
- Study guides, briefings, timelines, FAQs, custom reports.
- Flashcards and Anki export, quizzes, mind maps, data tables, slide decks (PPTX), infographics, and audio overviews voiced on-device with Kokoro.
- Concurrent chat requests with independent streams, answers, and citations.
- Android APK, Linux/macOS/Windows desktop apps, and web app.
- Light/dark themes and eleven languages.
- Checked quotations: citations are verified against the source they claim to quote.

These are README-level product claims. Before exposing any one of them as a prominent UI action, verify its actual code path and current runtime behavior. The redesign must not imply that a feature works merely because it appears in README.

### 4.7 Backend and product-integration observations

The inspected backend contains separate route/domain modules for chats, notebooks, notes, research, study/studio, guides, sources, settings, scans, speech, and other workflows.

Important architectural distinction:

- The existing chat request path is primarily a **source-grounded RAG answer pipeline**: retrieve passages, assemble a prompt/history, stream a model response, parse citations, verify quotes, and save the turn.
- Web search is a distinct operation/path and can be invoked automatically in the chat flow or explicitly through the research flow. The research route returns search queries and candidate pages; the UI then allows source selection/import and can produce a report.
- Notebook search is a separate search surface that returns passage, note, and chat hits.
- Notes, reports, study sets, and notebook search are not automatically equivalent to callable chat tools. Do not assume the chat can create or query every notebook artifact unless a real integration exists.
- The UI already has a research-oriented workflow, but the redesign must make the distinction between **search results**, **imported notebook sources**, and **generated reports** explicit.
- The search provider implementation and failure behavior need a separate reliability audit; do not treat a redesigned search button as a fix for provider errors.

This means there are two separate workstreams:
1. UX integration: make the existing capabilities discoverable and coherent.
2. Capability integration: where the product promises chat-driven actions, connect the relevant API operations through a validated orchestration layer. Do not fake this with prompt wording alone.

### 4.8 Documentation drift

The existing `docs/BARREL_PROJECT_SPECIFICATION.md` appears to contain historical assumptions that conflict with the current repository README and inspected code. For example, it describes a configurable endpoint URL and claims the repository/source tree was absent at its audit time, while the current README describes a built-in fixed OpenAI-compatible endpoint and the repository has a substantial implementation. Treat this document as historical until reconciled.

During implementation:
- Do not blindly treat the old specification as current truth.
- Reconcile contradictory endpoint, platform, storage, and feature-status statements with the current code and README.
- Preserve the distinction between verified implementation and product intent.
- Do not change the endpoint contract as part of a UI-only task.

---

## 5. Target information architecture

Design one coherent application shell with these principal destinations:

### 5.1 Global navigation

Desktop sidebar (collapsible):

1. **New search / New thread** — primary action.
2. **Search** — general answer-engine entry point.
3. **Library** — all notebooks and saved research.
4. **Recent** — recent conversations/threads.
5. **Notebooks / Spaces** — user notebooks, optionally grouped or pinned.
6. **Settings** — bottom anchored.

The exact labels can be localized and adjusted to existing routes, but the navigation model must make the following distinction understandable:

- A general thread can search the public web without being tied to a notebook.
- A notebook thread uses selected notebook sources as its context.
- A combined thread can use both public web material and notebook sources, with clear scope controls.
- A notebook is a durable container for sources, conversations, notes, reports, and study artifacts.

Avoid inventing cloud sync, teams, sharing, or collaboration features not supported by the current backend.

### 5.2 Search home

The initial page should feel like an answer engine:

- Compact global top bar with Barrel identity and workspace controls.
- A centered but not excessively tall search introduction.
- Large, high-contrast search composer as the main focal point.
- Mode/scope controls attached to or directly below the composer.
- Optional suggested prompts or recent notebooks below, not a wall of feature cards.
- Easy access to recent threads and notebooks via the sidebar.
- File/source attachment available from the composer.
- The user can choose Web, Notebook, or Hybrid scope; the default must be explicit and must not silently search the web when the user expects notebook-only answers.

### 5.3 Conversation/thread page

The thread should be a clean, readable answer surface:

- User question displayed in a compact, visually distinct bubble or contained block.
- Assistant response uses a wider readable measure and clear heading hierarchy.
- Source/citation summary is visible near the answer, not hidden at the bottom of the page.
- Web citations and notebook citations are visually distinguishable but use one coherent citation interaction.
- Search/research activity appears as a compact expandable activity trace (for example: query generation, searching, pages opened, notebook retrieval, synthesis).
- Answer content supports Markdown, tables, figures, code, and other current rich content.
- Follow-up suggestions appear after the answer and can populate the composer.
- Thread actions (rename, save/bookmark if supported, export/share if supported, delete) live in a discreet overflow menu.
- The composer stays available at the bottom without covering the answer or citations.
- Concurrent requests remain independent and each response is associated with its own question, context snapshot, state, citations, and stop/retry actions.

### 5.4 Notebook workspace

The notebook workspace should share the same shell and conversation visual language.

Recommended desktop layout:

- **Left global sidebar:** app navigation and notebook list.
- **Main center column:** notebook conversation and composer.
- **Right contextual panel:** notebook sources, selected source details, notes, and study artifacts. This panel can collapse or switch tabs.
- A compact notebook header identifies the current notebook and exposes rename/export/settings actions.
- A contextual source selector in the composer indicates which sources are included.
- A source can be inspected without losing the current conversation.
- A user can switch between Sources, Notes, Study, and Activity/History in the contextual panel.
- Research results should be importable into the current notebook with a clear preview and selection step.

Recommended mobile layout:

- One primary content column.
- Sidebar becomes a drawer.
- Notebook context becomes a bottom sheet or top-level tab/sheet, not a permanently visible narrow column.
- Composer remains accessible above system navigation and respects safe-area insets.
- Source and citation details open as a sheet and can return to the same scroll position/thread state.
- Never squeeze desktop's three columns into a phone viewport.

### 5.5 Notebook library

The library should look like a modern knowledge workspace:

- Search notebooks, sources, notes, and conversations using existing search capability where available.
- Create notebook action is prominent but not dominant.
- Notebook cards/rows show title, source count, last updated, and a useful preview where available.
- Recent notebooks and pinned/favorite notebooks may be added only if persistence is implemented.
- Empty state explains how to create a notebook and add sources.
- Keep existing cross-notebook search behavior.

---

## 6. Composer specification

The composer is a central product surface and must be redesigned as a multi-purpose but uncluttered control.

### 6.1 Structure

A preferred desktop layout:

- Main text area with natural multiline growth.
- Attach/add button for files, URLs, pasted text, or supported source types.
- Scope control: Web / Notebook / Hybrid.
- Research depth control: Fast answer / Deep research (only when backed by actual behavior).
- Optional model/reasoning selector only if the current settings and API support it.
- Send button.
- Stop button while streaming.
- Selected files/sources shown as removable chips above or inside the composer.
- Clear disabled/loading/error states.

Do not put every control in a row of tiny buttons. Use a compact toolbar and a popover/menu for secondary controls.

### 6.2 Scope semantics

The UI must communicate scope precisely:

- **Web:** use external search results; do not silently treat notebook sources as primary context.
- **Notebook:** use the active notebook's included sources and explicitly supported notebook context.
- **Hybrid:** retrieve from notebook sources and perform web research; citations must identify which evidence came from which scope.
- **No sources:** ordinary chat/model response, with no false source-grounding claim.

If the backend cannot support one of these modes yet, display it as unavailable/coming soon or omit the control. Do not implement a cosmetic toggle that has no effect.

### 6.3 Research depth

The current `deep` option should not be relabeled as autonomous Deep Research unless its implementation truly performs multi-step planning, search, source evaluation, reading, and synthesis. If it only selects source sections before answering, name it accurately (for example, "Search deeply in notebook") and implement a separate multi-step research workflow when ready.

### 6.4 Composer interactions

- Enter submits; Shift+Enter inserts a newline; IME composition must not submit prematurely.
- File attachment supports keyboard and drag/drop where the current platform permits.
- Upload progress and indexing progress are visible and recoverable.
- A failed request must preserve or restore the user's draft.
- Stop cancels only the intended request, not other concurrent requests.
- Starting a second request must not overwrite the first request's state.
- Follow-up suggestions populate the composer and remain editable before submission.

---

## 7. Answer and source presentation

### 7.1 Answer hierarchy

Each assistant answer should support:

1. A concise direct answer/opening.
2. Structured sections and subheadings.
3. Evidence and citations inline.
4. Optional source summary/cards.
5. Expandable research activity.
6. Follow-up prompts and answer actions.

Avoid rendering every answer as one large undifferentiated Markdown block.

### 7.2 Citation model

Preserve the existing checked-citation mechanism:

- Notebook citations must retain source letter, passage/label, quote, page/section location, and verification status.
- Web citations must retain the canonical source URL, title, host, and enough metadata to open the source.
- Visually distinguish web source and notebook source without creating two unrelated citation systems.
- Clicking a notebook citation should open the exact source passage and highlight the cited quote when possible.
- Clicking a web citation should open the external page safely.
- Unverified or missing citations must be visibly marked; do not silently style them as valid.
- The source list should show title, domain/filename, source type, and relevant metadata.
- Do not fabricate favicons, source counts, page numbers, or citation confidence.

### 7.3 Research activity trace

A compact expandable "Research steps" / "Activity" component should represent real events only. Potential events:

- Understanding the question.
- Selecting search scope.
- Generating web queries.
- Searching a provider.
- Opening/fetching pages.
- Importing pages into a notebook.
- Retrieving notebook passages.
- Reading notes or prior chat context (only once implemented).
- Writing the answer/report.
- Verifying citations.

Every stage needs a clear state: pending, running, complete, partial, failed, cancelled. Errors must not disappear into an apparently successful answer.

### 7.4 Source cards

Source cards should be compact and useful, with:

- source title;
- hostname or notebook/source type;
- favicon or stable source marker if available;
- citation index where relevant;
- open-source action;
- optional snippet/metadata;
- imported/already-in-notebook status.

Use responsive horizontal cards or a compact list depending on viewport. Do not use oversized cards that push the answer below the fold.

---

## 8. Preserve and integrate existing Notebook capabilities

The following matrix is the minimum preservation checklist. The implementation agent must inspect the actual code and test each flow before moving or replacing UI.

| Existing capability | Required UX after redesign | Preservation rule |
|---|---|---|
| Notebook creation/list/library | Global Library navigation, create action, notebook rows/cards | Keep storage/API and search behavior |
| Source import | Composer attachment and notebook Add Source action | Preserve all supported source types and error handling |
| PDF/Word/EPUB/Markdown/text/web/YouTube/audio sources | Unified import UI with type-aware progress | Do not narrow supported types |
| OCR and transcription | Visible processing status in source list/details | Keep background processing and retry behavior |
| Keyword + semantic retrieval | Notebook scope in composer and search | Keep FTS5/BM25 + vector retrieval behavior |
| Source inclusion/exclusion | Visible source-scope chips/panel | Preserve exclusions exactly |
| Checked citations | Inline citations and source inspector | Never weaken verification |
| Concurrent chat | Independent in-flight answer cards/threads | Do not serialize requests as a UI shortcut |
| Chat history | Sidebar recent threads and history search | Keep saved chat IDs and deep links |
| Notebook search | Search sources/passages, notes, and conversations | Preserve distinct result categories |
| Notes | Notes tab/panel, editor, create/merge/delete | Keep existing note storage and citation validation |
| Reports | Research/report workflow and saved note result | Preserve streamed writing and saved output |
| Guide/overview | Notebook overview or "Start here" panel | Preserve stale/fresh behavior and citation display |
| Flashcards | Study area with review progress | Keep scheduling and review persistence |
| Quizzes | Study area with attempts and score | Keep answer checking and attempt persistence |
| Mind maps | Study artifact viewer and navigation to ask about topics | Preserve node/topic interactions |
| Tables | Table viewer and CSV export | Preserve columns, rows, citations, export |
| Slides | Slide deck viewer and PPTX export | Preserve output format and download |
| Infographics | Artifact viewer with citation details | Preserve all supported fields |
| Audio overview | Study artifact with on-device playback/progress | Preserve if currently working; do not silently remove |
| Notebook export | Notebook actions menu | Preserve ZIP/BibTeX export |
| Theme/language | Global preferences | Preserve light/dark and all locales, especially Persian RTL |
| Local-first persistence | Library and offline browsing | Do not move user data to a hosted service |

A redesigned layout may reorganize the entry points, but each capability must remain reachable and functional.

---

## 9. Visual design direction

### 9.1 Overall character

Aim for:

- modern answer engine;
- quiet, neutral surfaces;
- crisp sans-serif UI typography;
- clear spacing and alignment;
- high information density without clutter;
- readable long-form answers;
- subtle borders and restrained shadows;
- strong focus on the question, answer, and sources.

Barrel should not become a generic clone. Retain a restrained red or warm accent derived from its current rubric identity, but reduce the book-page metaphor.

### 9.2 Typography

- Use a high-quality sans-serif family for navigation, labels, controls, buttons, message bubbles, and most interface text.
- Keep a highly readable text face for long answers if appropriate.
- Literata may be retained selectively for editorial/reading contexts, not as the default font for every component.
- Establish consistent type scales for desktop and mobile.
- Keep line length comfortable; answer text should be wider than the current narrow landing layout but not full-viewport width.

### 9.3 Color and surfaces

- Provide cohesive light and dark themes.
- Use neutral backgrounds for app chrome and slightly raised surfaces for composer, panels, cards, and menus.
- Keep one primary accent color for active state, primary actions, and focus.
- Use semantic colors for success, warning, failure, and destructive actions.
- Avoid making every border or button red.
- Ensure sufficient contrast in both themes.

### 9.4 Motion

- Short, subtle transitions for sidebar, drawers, source panels, and menus.
- Streaming state should feel responsive without distracting animation.
- Respect `prefers-reduced-motion`.
- Avoid layout jumps when citations, source cards, or activity rows appear.

### 9.5 Design tokens

Centralize tokens in `ui/src/app.css` or a dedicated token module. Avoid one-off hardcoded colors and spacing values across components. Define tokens for:

- app background / surface / raised / overlay;
- primary text / secondary text / muted text;
- border / divider / focus;
- accent / on-accent;
- semantic status colors;
- typography families and sizes;
- sidebar width and collapsed width;
- main thread max-width;
- right panel width;
- composer radius and shadow;
- spacing scale;
- z-index layers;
- motion durations/easing.

Do not overfit tokens to one desktop screenshot.

---

## 10. Responsive and platform behavior

### Desktop / wide tablet

- Persistent collapsible left sidebar.
- Center thread column with a comfortable maximum width.
- Optional right context panel for sources/notebook artifacts.
- Sticky composer at bottom of thread.
- Panels can collapse without losing state.
- Avoid horizontal scrolling.

### Tablet / medium width

- Left sidebar can collapse to icons or drawer.
- Right panel becomes an overlay/drawer.
- Thread remains the dominant column.
- Keep controls touch-friendly.

### Phone / Android

- Sidebar opens as a drawer.
- No permanent right panel.
- Source/notes/study content opens in a bottom sheet or full-screen subview.
- Composer has a full-width text area and compact toolbar.
- Keep important actions within thumb reach.
- Respect keyboard resize and safe-area insets.
- Preserve current Android WebView/Tauri constraints.
- Test portrait and landscape where practical.

### RTL and localization

- Use logical CSS properties (`margin-inline`, `padding-inline`, `inset-inline`) rather than left/right assumptions.
- Sidebar placement and drawer direction must follow document direction.
- Icons with directional meaning must flip where appropriate.
- Preserve translation keys and locale fallback behavior.
- Check Persian and English at minimum; ensure long translated labels do not break controls.

---

## 11. Architecture and integration requirements

### 11.1 Do not turn this into a frontend-only illusion

A visual redesign can make existing capabilities easier to find, but it cannot make disconnected APIs callable by the assistant. If the product is going to promise that a user can say "make flashcards from these notes" or "search my notebook and the web," the backend must expose a real, permission-checked operation and the frontend must render its progress and result.

### 11.2 Unified context model

Design a typed context/scope model for each request. At minimum, the request should record:

- conversation/thread ID;
- active notebook ID, if any;
- selected source IDs and exclusions;
- web-search enabled/disabled state;
- research depth/mode;
- selected model/reasoning setting, if supported;
- immutable context snapshot or snapshot identifier;
- request lifecycle state;
- citations and source provenance.

Do not silently mutate the context of an already-running request when the user changes source selection or starts another question.

### 11.3 Agent/tool integration (only where needed)

If chat-driven notebook actions are part of the product scope, implement a real orchestration layer rather than relying on system prompt instructions.

Potential read tools:
- search notebook passages;
- search notes;
- search previous conversations;
- list notebook sources and metadata;
- read a source passage;
- search the web;
- fetch a public web page;
- inspect study artifacts.

Potential write tools:
- create/update a note;
- create a report;
- create flashcards or quiz;
- create a mind map/table/slides/infographic;
- import selected web pages into the active notebook.

Requirements:
- typed schemas and strict validation;
- explicit notebook scoping;
- read-only operations can run automatically when in scope;
- mutations require a user-visible confirmation or a clearly reversible action;
- bounded tool iterations, timeouts, cancellation, and error handling;
- no arbitrary shell/code execution;
- SSRF protections for URL fetching;
- tool activity events surfaced to the UI;
- tool outputs must retain source provenance and citations.

Do not add all tools in one untested change. Start with the smallest set that closes the user-facing workflow gaps.

### 11.4 Web search reliability

The redesign must expose search errors and partial results instead of hiding them. Keep provider configuration separate from the UI. Provide:

- clear provider status and error states;
- query list/activity where appropriate;
- per-query failure diagnostics in logs/events;
- timeout and retry behavior;
- tests with mocked provider responses;
- optional live smoke tests in GitHub Actions.

Do not make the user provide a search API key if the current product promise is keyless search. Do not change the current endpoint or search-provider architecture without a separately documented reason.

### 11.5 API compatibility

- Keep existing API contracts unless there is a justified versioned change.
- Do not rename serialized fields or route paths casually.
- Reuse existing API operations where possible.
- Add tests for any changed event payloads or request schemas.
- Keep old saved notebooks and conversations readable.

---

## 12. Implementation plan

Work incrementally. Each phase must leave the app buildable and existing behavior intact.

### Phase 0 — Baseline and feature map

1. Inspect the entire current repository, not only README.
2. Map every route, component, API method, server route, core operation, and test to the capability matrix in Section 8.
3. Mark each feature as:
   - working and tested;
   - implemented but unverified;
   - partial;
   - broken;
   - planned/not implemented.
4. Identify current route ownership and duplicated state between general chat and notebook chat.
5. Record the actual current UI at desktop, tablet, and phone widths.
6. Do not begin destructive refactors until this map exists.

### Phase 1 — Shared application shell

1. Build a reusable global shell with sidebar, main content area, and optional contextual panel.
2. Add responsive navigation and a consistent header.
3. Preserve route URLs and deep links.
4. Keep the notebook and general search routes distinct in data semantics, but visually consistent.
5. Preserve language/theme controls and keyboard accessibility.

### Phase 2 — Search-first landing and composer

1. Redesign the landing page around the central search composer.
2. Add explicit scope controls only for backend-supported modes.
3. Integrate existing source/file import entry points.
4. Add recent threads/notebooks in the sidebar.
5. Keep suggestion prompts useful but visually secondary.
6. Ensure empty/loading/error states are complete.

### Phase 3 — Thread and answer UI

1. Redesign `Turn.svelte` and associated answer rendering for a modern conversational thread.
2. Improve user message presentation.
3. Improve inline citations and compact source cards.
4. Add an expandable activity trace based on actual backend events.
5. Preserve concurrent requests, retry, stop, follow-ups, and saved chat history.
6. Avoid regressions in rich Markdown, figures, tables, and code.

### Phase 4 — Notebook workspace integration

1. Bring notebook contents into a contextual panel/drawer.
2. Make Sources, Notes, Study, Conversations, and Activity discoverable.
3. Keep the center conversation dominant.
4. Make source inclusion/exclusion visible from the composer and context panel.
5. Make citation clicks open the correct source passage.
6. Preserve note editing, reports, guide, study artifacts, exports, and source operations.

### Phase 5 — Capability wiring

1. Verify which notebook operations are callable from chat today.
2. Implement only the required missing backend orchestration and typed tools.
3. Add a hybrid web + notebook context mode if the backend can support it safely.
4. Make the research trace accurately reflect real steps.
5. Preserve source provenance and citation verification.
6. Ensure all mutations are scoped and appropriately confirmed.

### Phase 6 — Visual polish and quality

1. Consolidate design tokens.
2. Refine spacing, typography, color, hover/focus states, and motion.
3. Validate light and dark themes.
4. Validate Persian RTL and English LTR.
5. Validate keyboard, touch, reduced motion, and screen-reader behavior.
6. Run full CI and fix regressions.

---

## 13. Acceptance criteria

The redesign is not complete until all applicable criteria pass.

### Navigation and layout
- [ ] New global navigation is consistent across landing, library, and notebook.
- [ ] Search/new thread is easy to reach.
- [ ] Recent conversations and notebooks are discoverable.
- [ ] Desktop sidebar can collapse and restore.
- [ ] Phone navigation uses a drawer/sheet and does not permanently consume thread width.
- [ ] No horizontal overflow at supported widths.
- [ ] Existing deep links still open the correct notebook, source, note, or chat.

### Composer
- [ ] Text entry, Enter, Shift+Enter, and IME composition work.
- [ ] Attach/import works for every currently supported type.
- [ ] Scope selection changes actual request behavior.
- [ ] Unavailable modes are not presented as functional.
- [ ] Draft is preserved after recoverable failure.
- [ ] Stop affects only the intended request.
- [ ] Multiple requests can remain in flight independently.

### Answers and sources
- [ ] User messages and assistant answers are visually distinct.
- [ ] Answers remain readable at desktop and phone widths.
- [ ] Web and notebook citations are distinguishable and clickable.
- [ ] Notebook citation opens the correct source/passage.
- [ ] Quote verification state remains visible.
- [ ] Source cards contain correct metadata and open the correct destination.
- [ ] Activity trace only shows events that actually happened.
- [ ] Partial search failures are visible and do not masquerade as full success.

### Notebook preservation
- [ ] Create, rename, delete, and list notebooks.
- [ ] Import all supported source types.
- [ ] OCR/transcription/indexing progress remains visible.
- [ ] Include/exclude sources works.
- [ ] Notebook search covers passages, notes, and chats.
- [ ] Notes create/edit/merge/delete work.
- [ ] Reports and guide generation work.
- [ ] Flashcards review and Anki export work.
- [ ] Quiz attempts and scores persist.
- [ ] Mind maps, tables, slides, infographics, and audio overview remain reachable and functional.
- [ ] ZIP/BibTeX exports work.
- [ ] Existing saved notebooks and chats remain readable.

### Quality
- [ ] Light and dark themes pass.
- [ ] Persian RTL and English LTR pass.
- [ ] Keyboard and screen-reader interactions remain usable.
- [ ] Reduced-motion preference is respected.
- [ ] Existing Playwright flows pass.
- [ ] New tests cover the redesigned flows.
- [ ] Rust formatting, clippy, and tests pass in CI.
- [ ] Android packaging and desktop/web builds pass in their existing CI workflows.
- [ ] No build/test/compilation was run locally.

---

## 14. Testing strategy

Use the existing test infrastructure first:

- `npm --prefix ui run check`
- `npm --prefix ui run test:flows`
- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace`
- Existing Playwright end-to-end suites and GitHub Actions workflows.

**Execution constraint:** do not run these commands on the developer's local machine. Update or extend GitHub Actions workflows and use GitHub-hosted runners for all validation. Do not claim a test passed unless the corresponding workflow actually completed successfully.

Add focused tests for:
- sidebar navigation and responsive drawer;
- search scope semantics;
- source selection/exclusion;
- concurrent chat requests;
- citation/source inspector;
- research activity states;
- notebook artifacts and exports;
- Persian RTL;
- mobile composer and keyboard behavior.

---

## 15. Implementation-agent master prompt

The following is the actual task prompt. Treat it as the source of truth for the redesign. Read this document and the current repository before changing code.

### ROLE

You are the senior product engineer and UX implementation agent responsible for evolving Barrel into a Perplexity-inspired research and answer experience while preserving its existing NotebookLM-style notebook functionality.

### OBJECTIVE

Redesign and improve the entire Barrel UI/UX so that the product feels like a polished, modern answer engine:

- Perplexity-inspired in layout, navigation, search-first interaction, conversational threads, source cards, and research visibility.
- NotebookLM-inspired in persistent notebooks, source-grounded research, notes, study artifacts, and source inspection.
- Distinctly Barrel in branding, local-first architecture, privacy, citation integrity, and product identity.

Do not merely restyle the current screen. Improve the information architecture and connect existing workflows coherently.

### REQUIRED FIRST ACTIONS

1. Audit the full current repository and current branch. Read `README.md`, `ARCHITECTURE.md`, existing product specifications, all UI routes, all shared UI components, API client methods, server route modules, core retrieval/search/citation code, tests, and GitHub Actions workflows.
2. Build a capability inventory. For each existing feature, identify its UI entry point, frontend state, API route, backend implementation, persistence behavior, and tests.
3. Compare the actual implementation with README and documentation. Mark contradictions and stale claims. Do not assume that a README bullet means the feature is fully functional.
4. Inspect the current UI in desktop, tablet, and mobile layouts. Record the existing behavior before modifying it.
5. Revisit the public Perplexity and ChatGPT references listed in this document for current interaction patterns. Use them as UX references only; do not copy logos, assets, protected illustrations, exact brand styling, or proprietary text.
6. Produce a short internal implementation map in the relevant documentation or PR description before major refactoring.

### PRODUCT REQUIREMENTS

1. Build one consistent application shell with a collapsible desktop sidebar, responsive mobile drawer, central thread area, and optional contextual notebook panel.
2. Make Search/New Thread the primary entry point.
3. Provide a clear route into the Notebook Library and recent conversations.
4. Make a general web-search thread and a notebook-scoped conversation understandable as different scopes.
5. Provide Web / Notebook / Hybrid modes only when each mode is genuinely supported by backend behavior. Never ship cosmetic toggles.
6. Redesign the composer as a multipurpose input with attachment, scope, research depth, and send/stop controls. Keep it uncluttered.
7. Redesign the thread with compact user messages, readable assistant answers, inline citations, source summaries, follow-up prompts, and discreet thread actions.
8. Add an expandable research activity trace using real server events and real operation states.
9. Make notebook Sources, Notes, Study, Conversations, and Activity discoverable from a contextual panel/drawer.
10. Preserve source inclusion/exclusion, citation verification, source inspection, and source passage highlighting.
11. Preserve all existing notebook artifacts and operations: notes, reports, guides, flashcards, quizzes, mind maps, tables, slides, infographics, audio overviews, and exports.
12. Preserve concurrent chat behavior. Each request must retain independent state, context, streaming output, citations, stop/retry behavior, and saved result.
13. Keep notebook and conversation persistence compatible with existing saved data and URLs.
14. Preserve all currently supported import types, OCR, transcription, indexing, semantic retrieval, and keyword search.
15. Maintain local-first storage and current privacy boundaries. Do not add a hosted database or sync service.
16. Preserve Android, desktop, and web targets.
17. Preserve light/dark theme, Persian RTL, English LTR, accessibility, keyboard navigation, and reduced motion.

### VISUAL REQUIREMENTS

- Replace the current book/editorial-first global hierarchy with a modern, neutral, clean answer-engine hierarchy.
- Use a sans-serif-first family for controls, navigation, labels, and chat chrome.
- Keep long-form answer readability high; Literata may remain as a selective reading face.
- Use restrained surfaces, subtle borders, consistent radii, clean spacing, and a single coherent accent.
- Retain a subtle Barrel identity; do not make every control red.
- Use compact source cards and clear citation markers.
- Keep the main answer column wide enough to read comfortably, but not full viewport width.
- Avoid oversized hero sections, unnecessary cards, excessive borders, excessive animations, and dense toolbar rows.
- Make mobile layout purpose-designed rather than a squeezed desktop layout.

### FUNCTIONAL REQUIREMENTS

- Before changing a component, understand its existing API and event contract.
- Reuse existing components when sound; refactor them only when needed.
- Do not delete functionality to simplify the layout.
- Do not change backend behavior as a side effect of CSS or route refactoring.
- If the new UX promises an assistant action that is not currently wired, implement a real typed backend operation and test it, or clearly mark it unavailable.
- If chat needs tool execution, implement a bounded and validated orchestration loop; changing only the prompt is insufficient.
- Preserve provenance across web sources, notebook sources, passages, citations, and generated artifacts.
- Never suppress provider errors into a false successful answer.
- Keep request state isolated for concurrent operations.
- Protect mutations with validation, notebook scoping, and user confirmation where appropriate.

### ENGINEERING RULES

- Use the existing Svelte 5 / SvelteKit / TypeScript frontend and Rust/Axum backend unless a concrete technical blocker is demonstrated.
- Keep API contracts backward-compatible where possible.
- Add typed interfaces for new state and event payloads.
- Keep design tokens centralized.
- Prefer small, reviewable changes over a large rewrite.
- Do not introduce dependencies without a clear need.
- Do not embed endpoint URLs, tokens, API keys, or other secrets in frontend source or documentation.
- Do not add unsupported claims to README.
- Update stale documentation only after verifying current code.
- Maintain existing license and third-party notices.
- Do not change the product's endpoint configuration or network/privacy model as part of the visual redesign unless a separate approved technical requirement demands it.

### TEST AND DELIVERY RULES

- All builds, tests, formatting checks, type checks, Android packaging, and releases must run only through GitHub Actions.
- Do not run local builds, local cargo tests, local npm builds, or local Android packaging.
- Add or update CI jobs as needed.
- Run the relevant GitHub Actions workflows and inspect their actual results.
- Do not claim success if CI is pending, cancelled, or failed.
- Keep the branch focused and provide a summary of changed routes/components, preserved features, new behavior, test results, and known limitations.
- Do not merge directly to `main` unless explicitly authorized; open a pull request for review.

### DEFINITION OF DONE

The redesign is done only when the new Perplexity-inspired navigation and chat experience is implemented, the NotebookLM-style capabilities remain accessible and functional, web/notebook scope is explicit, citations remain verifiable, concurrent requests remain independent, responsive/RTL behavior passes, and GitHub Actions validates the changes.

If time or implementation capacity is limited, prioritize in this order:

1. Shared application shell and navigation.
2. Search-first landing and composer.
3. Thread/answer/source presentation.
4. Notebook contextual panel and feature discoverability.
5. Capability wiring and research activity.
6. Visual polish and secondary interactions.

Do not sacrifice preservation, data integrity, or citation correctness to reach a visual milestone.

---

## 16. Suggested code areas to inspect first

| Area | Files |
|---|---|
| Global shell and landing | `ui/src/routes/+layout.svelte`, `ui/src/routes/+page.svelte` |
| Library | `ui/src/routes/library/+page.svelte` |
| Notebook workspace | `ui/src/routes/n/[slug]/+page.svelte` |
| Global tokens | `ui/src/app.css` |
| Composer | `ui/src/lib/components/Composer.svelte` |
| Answer/thread | `ui/src/lib/components/Turn.svelte` |
| Sources/citations | `ui/src/lib/components/WebSources.svelte`, `CitedText.svelte`, `SourcePane.svelte` |
| Notebook navigation | `ui/src/lib/components/Contents.svelte`, `NotebookHeading.svelte` |
| Search | `ui/src/lib/components/SearchPane.svelte`, `crates/core/src/search.rs`, `crates/server/src/research.rs` |
| Chat orchestration | `crates/server/src/chats.rs`, `crates/core/src/ask.rs`, `crates/core/src/retrieve.rs` |
| Notebook APIs | `crates/server/src/notebooks.rs`, `notes.rs`, `guide.rs`, `studio.rs` |
| API client | `ui/src/lib/api.ts` |
| CI | `.github/workflows/ci.yml`, `android-ci.yml`, `release.yml` |

This is a starting map, not a complete list. Search for all imports, callers, route registrations, and tests before refactoring.

## 17. Final product test

A first-time user should be able to:

1. Open Barrel and immediately understand that it is an AI search/research workspace.
2. Ask a web question without first creating a notebook.
3. Create or open a notebook and add documents, links, or text.
4. Ask questions grounded in the notebook and inspect the citations.
5. Combine web research with notebook sources when the mode is enabled.
6. Follow research steps and understand where the answer came from.
7. Save useful findings as notes or reports.
8. Generate and use study artifacts.
9. Return later to the same notebook and conversation without losing work.
10. Complete the core flow comfortably on Android.

If the redesign makes the first question easier but makes any of steps 3–9 harder, it is not a successful redesign.
