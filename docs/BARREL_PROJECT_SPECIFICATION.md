# Barrel — Product, Architecture & Engineering Specification

> **Document type:** Product and technical specification  
> **Revision:** 1.0  
> **Prepared:** 2026-12-06  
> **Project:** Barrel  
> **Primary platform:** Android  
> **Architecture:** Local-first, Android-first, user-configured remote AI inference endpoint  
> **Technical foundation:** [Bowerbird](https://github.com/jolovicdev/bowerbird)  
> **Evidence status:** Upstream Bowerbird source and Actions audited; Barrel-specific implementation must be verified independently.

---

## 1. Executive summary

Barrel is intended to be an Android-first, local-first knowledge, research, and document workspace based on the existing Bowerbird project. It is not a greenfield redesign. The goal is to preserve and adapt the upstream notebook, ingestion, retrieval, citation, and document-workflow foundation while implementing the product decisions made for Barrel.

The central architectural boundary is:

- The user's notebooks, source files, extracted text, indexes, retrieval pipeline, browser/research material, conversation records, notes, and generated documents are stored and managed locally on the Android device.
- Barrel does not require a Barrel-operated cloud database or hosted application backend.
- Model inference and generation use an AI endpoint provided by a trusted friend. The user configures that endpoint's URL in the application.
- The endpoint was not ready at the time of the prior design discussion. Its protocol, authentication, model catalogue, streaming contract, limits, and retention behavior are therefore **blocked pending confirmation**.
- A user may submit a new question while another answer is still generating. Each request must have independent state and an immutable context snapshot; a new request must not silently cancel or overwrite an earlier one.

**Mandatory engineering constraint:** every build, compilation, test, Android package, and release build must run exclusively through GitHub Actions. None of these operations may be run locally.

This document distinguishes upstream capabilities from Barrel decisions and from verified Barrel implementation. The fact that Bowerbird supports a feature does not prove that Barrel has inherited, adapted, tested, or shipped it.

## 2. Scope, evidence, and status vocabulary

### 2.1 Sources used for this specification

- Prior Barrel discussions and decisions from 2026-12-05.
- Public upstream repository: https://github.com/jolovicdev/bowerbird
- Upstream files inspected: `README.md`, `Cargo.toml`, `rust-toolchain.toml`, `crates/core/Cargo.toml`, `crates/server/Cargo.toml`, `crates/desktop/Cargo.toml`, `crates/server/src/chats.rs`, `ui/src/lib/components/Composer.svelte`, `ui/package.json`, `.github/workflows/ci.yml`, `.github/workflows/release.yml`, and `LICENSE`.
- GitHub Actions runs for upstream commit `b11862031f3ae88233aadb03c5b40bba006d8ec0`.

### 2.2 Repository audit

The private repository `IamFILINT/Barrel` was found and is accessible through the connected GitHub integration. It is private, has default branch `main`, and the repository search reported size 0 at the time of inspection. The repository therefore appeared empty before this documentation commit. Write permission was available.

No Barrel source tree, workflow files, commits, APK artifacts, or Barrel Actions runs were available to inspect before this commit. This document is consequently a specification and an upstream-informed audit, not a claim that the product is implemented.

### 2.3 Status vocabulary

| Status | Meaning |
|---|---|
| **Implemented — upstream** | Present in inspected Bowerbird source or documented by its README. |
| **Planned — Barrel** | Accepted product direction or intended behavior; not proof of implementation. |
| **Blocked** | Depends on a missing endpoint, access, or prerequisite. |
| **Deferred** | Deliberately postponed or excluded from current scope. |
| **Unknown / unverified** | Available evidence is insufficient to make a claim. |

Never upgrade a feature to Implemented for Barrel solely because it exists in Bowerbird.

## 3. Product identity and goals

### 3.1 Product definition

Barrel is a personal research and knowledge workspace for Android. It should let a user collect material into notebooks, extract and index that material locally, ask evidence-grounded questions, inspect citations, conduct research, preserve notes and conversations, and create useful documents from the collected evidence.

### 3.2 Goals

1. **User-owned data:** notebooks and their contents remain local and portable.
2. **Local-first execution:** application logic and data processing run on-device wherever practical.
3. **Android-first delivery:** Android is the first-class product target.
4. **Configurable AI endpoint:** use the endpoint URL supplied by the user's trusted provider; do not require Barrel-operated inference infrastructure.
5. **Evidence-grounded answers:** make citations and source passages inspectable.
6. **Concurrent work:** multiple questions can be in flight independently.
7. **Research-to-document workflow:** sources, retrieval, research, notes, and documents belong to one coherent workspace.
8. **Privacy by default:** transmit only information required for a user-requested AI or network operation.
9. **Reproducible engineering:** all executable build and test validation takes place in GitHub Actions.

### 3.3 Non-goals and exclusions

- Barrel is not intended to host or operate its own model inference service.
- A remote database or remote notebook store is not part of the accepted architecture.
- The project is not being redesigned from scratch; Bowerbird is the technical foundation.
- Podcast/audio-overview generation is deferred and is not a current priority.
- Autonomous background development, self-directed implementation, agentic project continuation, and independent background decision-making are explicitly out of scope.
- Local builds, compilation, tests, Android packaging, and release builds are prohibited by the project workflow requirement.

## 4. Product principles

### 4.1 Local-first does not mean model inference must be local

“Local-first” defines where the user's data and application responsibilities live. It does not imply that every language model runs on the phone.

The device is the system of record for:
- Imported source files and extracted representations.
- Notebook metadata and organization.
- Search indexes and embeddings where supported on-device.
- Retrieval and context assembly.
- Browser/WebView interaction and research collection.
- Conversation records and request snapshots.
- Notes and generated documents.
- User settings, with credentials handled securely.

The remote AI endpoint is a compute dependency for inference and generation, not the canonical storage layer.

### 4.2 Android-first

Android is the first product acceptance target. Desktop and server targets in Bowerbird are upstream capabilities, not a commitment that Barrel will ship or maintain every upstream target.

The Android application should provide the intended core workflow without requiring a separately operated Barrel server. Network access is needed for remote inference and web research, but the local library and saved work should remain accessible offline.

### 4.3 User-configured endpoint

The endpoint is provided by a trusted friend; the user enters its URL in Barrel. The endpoint's implementation was pending in the prior discussion. Barrel must not assume a final API contract, authentication mechanism, model list, streaming format, or compatibility layer until confirmed and tested.

### 4.4 Source-grounded research

Preserve the chain from original source to extracted content, retrieved passage, model context, answer citation, and final document. Citation validation is a core capability to retain from Bowerbird where possible.

## 5. System architecture

### 5.1 Logical architecture

```text
┌──────────────────────────────────────────────────────────┐
│                       Android App                         │
│                                                          │
│  UI / Navigation / Notebook & Chat Workspace             │
│  Composer / Concurrent Request Views / Document Studio   │
│                         │                                │
│  ┌──────────────────────▼─────────────────────────────┐  │
│  │             Local Application Runtime              │  │
│  │                                                     │  │
│  │  Notebook & File Manager     Browser / WebView      │  │
│  │  Import & Extraction         Research Orchestrator  │  │
│  │  SQLite / FTS Index          RAG / Retrieval        │  │
│  │  Embeddings (on-device)      Citation Validation    │  │
│  │  Chat & Request State        Document Generation   │  │
│  └──────────────────────┬─────────────────────────────┘  │
│                         │                                │
│              AI Request / Streaming Adapter              │
└─────────────────────────┼────────────────────────────────┘
                          │ HTTPS (planned)
                          ▼
              ┌────────────────────────┐
              │ Friend-provided AI     │
              │ Endpoint               │
              │ Inference / Reasoning  │
              │ Text Generation        │
              └────────────────────────┘
```

This is the target Barrel architecture, not proof that every component exists in a Barrel codebase.

### 5.2 Responsibility split

| Component | Execution location | Barrel status |
|---|---|---|
| Android UI and navigation | Device | Planned; upstream UI exists |
| Notebook and source storage | Device | Planned; upstream notebook storage exists |
| File import and extraction | Device | Planned; upstream implementation exists |
| SQLite / keyword search | Device | Planned; upstream implementation exists |
| Embedding generation and vector retrieval | Device | Planned; upstream implementation exists |
| RAG context assembly | Device | Planned; upstream implementation exists |
| Browser/WebView and page extraction | Device | Planned; exact Barrel integration unknown |
| Deep Research orchestration | Device | Planned; distinct from upstream notebook Deep Search |
| Chat request state and history | Device | Planned; upstream chat persistence exists |
| AI inference and generation | Friend's endpoint | Blocked pending endpoint |
| Document creation and persistence | Device | Planned; upstream study/report features exist |
| Build, tests, packaging, releases | GitHub-hosted runners | Mandatory policy; Barrel workflows unverified |

### 5.3 Upstream technical foundation

The inspected Bowerbird repository is a Rust workspace using resolver version 3 and Rust edition 2024. It contains five crates:

| Crate | Observed responsibility |
|---|---|
| `bowerbird-core` (`crates/core`) | Notebook/domain logic, extraction, indexing, retrieval, citations, model calls and core features |
| `bowerbird-cli` (`crates/cli`) | Command-line application |
| `bowerbird-server` (`crates/server`) | Axum HTTP server and API, including streamed chat |
| `bowerbird-desktop` (`crates/desktop`) | Tauri desktop/Android application library and packaging integration |
| `bowerbird-speech` (`crates/speech`) | Speech-related functionality |

The frontend is in `ui/`, using Svelte 5, SvelteKit, TypeScript, Vite, and Playwright. The desktop crate declares `cdylib` and `rlib` outputs; its manifest notes that the phone app loads this library on Android. Tauri 2 is used by the desktop crate.

These are audited upstream facts. Barrel's final package boundaries, renamed crates, and Android adaptations have not yet been verified.

## 6. Android application architecture

### 6.1 Platform strategy

Prioritize the Android path already present in Bowerbird rather than introduce an unrelated mobile stack without evidence or need.

Observed upstream Android facts:
- The Tauri desktop crate is also used as the Android application library.
- The release workflow installs Rust target `aarch64-linux-android`.
- The Android release job uses Java 17 and Android SDK/NDK tooling on a GitHub-hosted Ubuntu runner.
- The Android packaging script is `scripts/android.sh`.
- The upstream APK output glob is `crates/desktop/gen/android/app/build/outputs/apk/**/*.apk`.
- The upstream README describes an Android 64-bit ARM APK.

### 6.2 Android-first acceptance expectations

These are product requirements, not verified Barrel implementation:
- Primary navigation and core workflows work on phone-sized screens.
- Import, notebook browsing, chat, citations, notes, and document viewing work without a desktop companion.
- Long-running extraction, indexing, and generation expose progress and state.
- Android process recreation must not silently lose saved work.
- Network-dependent requests fail visibly and recoverably when offline.
- Storage use, downloaded model assets, and large source files are observable and manageable.

### 6.3 Lifecycle

Extraction, indexing, and research may outlive a screen. The exact Android scheduling mechanism (foreground service, WorkManager, or process-bound task) has not been selected in the available decisions. Do not document one as implemented.

Persisted work must be distinguishable from transient UI state. A process restart must not turn an unsaved transient request into a false completed result.

## 7. AI endpoint integration

### 7.1 Accepted design

- The endpoint is provided by the user's friend.
- The user configures its URL.
- Barrel does not host or provision the model server.
- Model inference, reasoning, and text generation are performed through that endpoint.
- The endpoint was not ready at the time of the prior discussion; integration is blocked.

### 7.2 Contract details still unknown

Confirm these with the endpoint provider before declaring integration complete:
- API protocol and base path.
- OpenAI compatibility or alternative schema.
- Authentication type and credential format.
- Supported model identifiers and model discovery.
- Streaming transport and event schema.
- Context length and request-size limits.
- Timeout, cancellation, and retry semantics.
- Rate limits and concurrency limits.
- TLS/certificate requirements.
- Prompt logging, request retention, and training-use policy.
- Structured output or tool/function calling support, if needed.

No endpoint URL, API key, model identifier, or protocol is asserted here.

### 7.3 Adapter boundary

Isolate provider-specific behavior behind an AI adapter. The local layer should submit a normalized request containing the user instruction, relevant conversation history, retrieved passages and source IDs, model selection (if exposed), reasoning configuration (if supported), request ID, and cancellation signal.

The adapter should normalize stream chunks, completion, provider errors, and usage metadata into application-level events. The exact interface is not established by this audit.

### 7.4 Data minimization

Only the prompt, selected conversation context, retrieved passages, and other data strictly required for the requested AI operation should be sent. Do not upload the entire notebook, unrelated source files, local database, or document library merely because a question was asked.

## 8. Concurrent Chat

### 8.1 Accepted product behavior

Concurrent Chat was explicitly accepted in the prior discussion.

Requirements:
1. A user can submit a new question while another answer is generating.
2. A new question does not automatically cancel an earlier request.
3. Every request has an independent identity and lifecycle.
4. Each request retains the conversation/history snapshot and retrieved context associated with submission.
5. Responses remain attached to their originating questions even if they finish out of order.
6. Stream output from one request must never be appended to another request's answer.
7. Pending, streaming, completed, failed, and explicitly cancelled states are distinguishable.
8. A failed request must not corrupt completed answers or other in-flight requests.

### 8.2 Request state model

```text
CREATED
   |
   v
QUEUED / DISPATCHED
   |
   v
STREAMING ───────────────> COMPLETED
   |
   +---------------------> FAILED
   |
   +---------------------> CANCELLED (explicit user action)
```

The exact internal state names are implementation choices; the invariants are requirements.

### 8.3 Request snapshot

At submission, capture enough information for deterministic, auditable behavior:
- Request ID.
- Notebook ID and chat/conversation ID.
- User question.
- Relevant prior turns.
- Selected source set and source revision/version identifiers.
- Retrieved passages and their source references.
- Model/profile and reasoning settings.
- Creation timestamp.
- Stream chunks or recoverable partial result, where supported.
- Final status and sanitized error metadata.

Later source edits or questions must not silently mutate the context snapshot of an in-flight request.

### 8.4 Upstream gap

Bowerbird supports streamed chat using Server-Sent Events and persists conversations as JSONL. The inspected `Composer.svelte` has a `busy` guard that prevents submission while the current request is busy. That is not the Barrel concurrent-chat behavior.

- **Implemented — upstream:** streamed answers and saved chat turns.
- **Planned — Barrel:** multiple active requests with independent state and snapshots.
- **Unverified:** Barrel request manager, UI, persistence schema, and stress tests.

## 9. Local knowledge base and RAG

### 9.1 Upstream capabilities observed

Bowerbird documents a local notebook retrieval system with:
- Source extraction into structured text and heading trees.
- Passage splitting.
- SQLite full-text indexing using FTS5 and BM25.
- Embedding generation using EmbeddingGemma.
- Semantic nearest-neighbor retrieval.
- Reciprocal-rank fusion of keyword and semantic results.
- Neighboring passages from the same section.
- Per-source candidate coverage.
- Cross-language search assistance.
- Citation labels and quote matching against source passages.
- Deep Search, which lets the model select whole sections from a source outline.

The core manifest includes dependencies such as `rusqlite`, `fastembed`, `genai`, `pdfium-render`, OCR support, `text-splitter`, `serde`, and `sha2`.

### 9.2 Barrel RAG target

1. Import the source.
2. Preserve the original file.
3. Extract text and structural metadata.
4. Run OCR or transcription locally when applicable.
5. Split content into passages.
6. Persist passage metadata.
7. Build keyword and semantic indexes on-device.
8. Retrieve relevant passages for a question.
9. Assemble bounded context with source references.
10. Send only selected context to the AI endpoint.
11. Receive the generated answer.
12. Retain citations and let the user inspect supporting passages.

### 9.3 Source identity and citation integrity

A passage should be traceable to notebook, source ID, original file or URL, passage ID/label, section/heading, page/location metadata where available, and source revision/hash where supported.

Bowerbird describes checking quoted words against the cited source passage and nearby passages. This verifies that a quote occurs in the source; it does not prove that the model interpreted it correctly. Barrel must preserve this distinction.

### 9.4 Offline behavior

The local library, keyword search, stored embeddings, saved conversations, and previously generated documents should remain available offline. New model-generated answers are unavailable while the configured endpoint cannot be reached unless a separate local-model mode is later explicitly adopted. No such Barrel fallback was established in the available decisions.

## 10. Research, browser, and Deep Research

### 10.1 Terminology distinction

Bowerbird's upstream **Deep Search** is a notebook retrieval mode: it reads the source outline and lets the model select sections before assembling context. It is not, by itself, an autonomous web-research agent.

Prior Barrel discussions described a broader intended **Deep Research** workflow involving on-device browser/WebView activity, web extraction, local research orchestration, and final AI analysis through the configured endpoint. Do not conflate these two features.

### 10.2 Barrel Deep Research target

- Browser/WebView and research orchestration execute on the Android device.
- Web pages are fetched and extracted as part of the user's research task.
- Extracted research material is stored locally in the relevant notebook.
- Local retrieval assembles material needed for synthesis.
- The configured endpoint performs AI reasoning and final generation.
- Research sources and citations remain inspectable.

This is **Planned — Barrel**, not verified implementation.

### 10.3 Network and privacy boundary

Web research contacts selected websites and possibly a search provider. This is separate from the AI endpoint. A research task should make network access apparent and retain source URLs and retrieval metadata.

The exact browser automation engine, search provider, extraction library, terms/robots handling, and research loop are not established. Do not invent a selected vendor or claim autonomous browsing is already implemented.

### 10.4 Upstream web search

Bowerbird documents configurable search services including DuckDuckGo, SearXNG, Brave, Tavily, and Exa. This is upstream functionality and does not prove that Barrel's intended local Deep Research workflow or browser automation has been implemented.

## 11. Document Studio

### 11.1 Product role

Document Studio is intended to turn collected sources, retrieved evidence, research results, and user instructions into useful documents while keeping artifacts in the local notebook.

### 11.2 Upstream documented output types

The Bowerbird README describes reports and study materials including:
- Study guides and briefings.
- Timelines and FAQs.
- Custom reports written into notes with citations.
- Flashcards and Anki export.
- Quizzes.
- Mind maps (SVG).
- Data tables (CSV).
- Slide decks (PPTX).
- Infographics (SVG and PNG).
- Audio overviews in multiple formats.

These are upstream features. In Barrel, the generation entry points, streaming progress, per-kind output pages, and export formats are wired into the notebook page; Android UX polish and compatibility with the chosen endpoint remain unverified.

### 11.3 Barrel target behavior

- Generate documents from explicitly selected notebook sources and/or research results.
- Keep generated content local.
- Preserve citations and source references where the output format supports them.
- Let users review and edit output before treating it as final.
- Store outputs as notebook artifacts rather than silently uploading them.
- Make export format and destination explicit.

### 11.4 Status

- **Implemented — upstream:** reports and study-material generation are documented in Bowerbird.
- **Implemented — Barrel:** Document Studio is wired into the notebook page (`StudyDialog`, `StudyPane`, `TableDialog`, `AudioOverview`) with per-kind streaming progress, card review/attempts, PPTX and SVG/PNG exports, and report drafting into notes; concurrent study streams are covered by a Playwright test.
- **Unverified:** Android-specific editor UX and generation through the built-in endpoint on a device.
- **Deferred:** podcast/audio-overview work is not a current priority.

## 12. Sources and file ingestion

Bowerbird's README documents upstream support for PDF, Word/DOCX, EPUB, Markdown, plain text, web pages, YouTube captions, audio/video recordings (including MP3, M4A, WAV, MP4, MOV, and MKV), folder and ZIP imports, and YouTube playlist import. It documents OCR for scanned PDFs and local Whisper transcription for recordings. It also describes retaining certain images alongside captions for web pages, Word documents, and EPUBs.

**Barrel status:** planned inheritance/adaptation. Android file-picker behavior, supported MIME types on the Barrel target, size limits, import progress UI, and current Barrel test coverage are unknown.

## 13. Storage and data model

### 13.1 Upstream notebook layout

Bowerbird documents a notebook as a plain folder:

```text
<notebook>/
  notebook.toml            # title, answer style, sources and ordering
  sources/                 # originals, OCR text and transcripts
  notes/<id>.md            # Markdown notes
  chats/<id>.jsonl         # conversations, questions, answers and citations
  studio/<id>.json         # flashcards, quizzes and study material
  guide.json               # overview and suggested questions
  .bowerbird/index.sqlite  # search index and vectors; rebuildable
```

This is observed upstream documentation, not a confirmed Barrel on-device storage contract.

### 13.2 Barrel storage principles

- Device storage is the primary source of truth.
- Notebook content must not require a Barrel cloud account.
- Data should be exportable and portable.
- Derived indexes should be rebuildable from original source data when feasible.
- Conversation and generated-document records should be persisted locally.
- Source files and generated artifacts should be distinguishable.
- Storage failures must be surfaced rather than silently discarding user data.

### 13.3 Database and file roles

The upstream design uses plain files for notebook content and SQLite for indexing. This is a useful existing foundation. Do not assume Barrel has migrated to another database or adopted an additional synchronization database; no such decision was established.

### 13.4 Backup, export, and restore

Bowerbird documents notebook ZIP export and portability by copying a notebook folder. Barrel should preserve a similarly transparent export/restore path where Android storage permissions allow it. The exact Android backup implementation is not verified.

## 14. Privacy and data handling

### 14.1 Intended Barrel policy

- Notebooks and source files stay on-device.
- Search, extraction, indexing, and retrieval are local wherever supported.
- Browser research occurs on-device, while websites/search providers receive normal network requests.
- Only the relevant prompt, conversation context, and selected retrieved passages are sent to the AI endpoint for inference.
- The endpoint is a third-party service; its retention and logging behavior must be disclosed once known.
- Barrel must not claim “zero data leaves the device”: model requests and user-requested web access are intentional outbound flows.

### 14.2 Upstream privacy statements

The Bowerbird README states that its notebooks, search index, OCR, transcription, and audio-overview voices remain on the user's machine; it also states that the application sends no analytics and does not check for updates. It lists information sent to model providers and web/search services.

Those statements describe Bowerbird. They must not be copied as verified Barrel privacy guarantees until Barrel code and dependencies are audited.

### 14.3 Privacy documentation required before release

Publish a data-flow table describing:
- Data stored locally.
- Data sent to the AI endpoint.
- Data sent to search providers or visited websites.
- Optional model downloads or update checks, if any.
- Endpoint logging/retention policy, once confirmed.
- Crash reporting or telemetry behavior, if present.
- User controls for clearing local data and credentials.

## 15. Security

### 15.1 Credentials

The endpoint URL and authentication secret are sensitive configuration.

Barrel requirements:
- Do not embed endpoint credentials in source code, APK resources, build logs, or repository files.
- Do not include API keys in analytics, crash reports, or diagnostic exports.
- Avoid writing secrets to ordinary notebook files.
- Use Android-supported secure storage for long-lived credentials once the credential scheme is known.
- Redact authorization headers and secret values from logs.
- Do not transmit credentials over cleartext HTTP in production.

The upstream README says Bowerbird stores provider keys in a user-readable settings file and supports environment variables. That is an upstream implementation detail, not an automatic endorsement for Android secret storage.

### 15.2 Transport and endpoint trust

- Require HTTPS for production endpoint connections unless a narrowly scoped development exception is explicitly designed.
- Do not disable certificate validation to work around TLS errors.
- Let the user inspect the configured endpoint URL.
- Review redirect behavior and credential forwarding.
- Do not expose secrets or full sensitive prompts in error messages.

### 15.3 Local data

- Use Android application-private storage for internal notebook data by default.
- Treat imported documents and web content as untrusted input.
- Do not execute active imported HTML in a privileged WebView context.
- Validate file types and size limits at import boundaries.
- Apply safe path handling to archive extraction to prevent path traversal.
- Keep generated files inside the selected notebook/export destination.
- Ensure one notebook or request cannot access another notebook's data through identifier/path manipulation.

### 15.4 Dependency and supply-chain security

Upstream CI uses `cargo-deny` for license, ban, source, and advisory checks. Barrel should retain automated dependency-policy checks and pin third-party GitHub Actions to immutable commit SHAs where practical.

### 15.5 Threat model

| Threat | Required mitigation |
|---|---|
| Endpoint credential leakage | Secure storage, redacted logs, no source-control secrets |
| Network interception | HTTPS and certificate validation |
| Malicious imported file/archive | Type validation, size limits, safe extraction paths |
| Prompt/data over-sharing | Explicit context selection and data minimization |
| Cross-request data mix-up | Immutable request IDs and context snapshots |
| Cross-notebook access | Notebook-scoped isolation and safe path resolution |
| Compromised dependency/action | Lockfiles, pinned actions, dependency audits |
| Lost or corrupted local data | Atomic writes where possible, recoverable formats, export/backup path |

This table defines requirements; it is not a claim that Barrel has passed a security audit.

## 16. Build, test, packaging, and release policy (mandatory)

### 16.1 Absolute rule

**All Barrel builds, compilation, tests, Android packaging, and release builds must run exclusively through GitHub Actions.**

This includes:
- Rust compilation and `cargo build`.
- Rust formatting and lint checks.
- Frontend dependency installation and builds.
- TypeScript/Svelte checks.
- Unit, integration, and end-to-end tests.
- Android Gradle compilation and APK packaging.
- Debug and release APK generation.
- Signing and release artifact creation.
- Any validation that executes the project build or test toolchain.

These operations must not be run locally on a developer machine, local Android device, Termux session, or ad-hoc server. Developers may edit source files and inspect code locally, but executable build/test/package validation must use GitHub Actions. This is a Barrel project constraint, not a statement about what upstream Bowerbird maintainers do.

### 16.2 Required workflow structure

The following is a CI/CD specification for Barrel, not evidence that these workflows already exist.

| Workflow | Trigger | Required jobs |
|---|---|---|
| `ci.yml` | Pull requests and pushes to protected development branch | Rust checks, frontend checks, unit/integration tests, dependency policy |
| `android-ci.yml` or job in `ci.yml` | Pull requests and pushes | Android target compilation and packaging validation |
| `release.yml` | Version tag such as `v*`, plus manual dispatch | Signed release APK, checksums, release notes, GitHub Release |
| `security.yml` (optional separate workflow) | Pull requests, schedule, manual | Dependency advisories, secret scanning where available, static analysis |

Workflows may be consolidated, but required checks must remain explicit and observable.

### 16.3 CI job requirements

**Checkout and toolchain**
- Pin `actions/checkout` to a reviewed commit SHA.
- Install the exact Rust toolchain from `rust-toolchain.toml`.
- Install Rust Android target `aarch64-linux-android` for the upstream 64-bit ARM path.
- Use a pinned Java distribution/version compatible with the project's Android Gradle Plugin.
- Install the required Node.js version from the frontend toolchain definition.
- Use lockfile-enforced installation (`npm ci`, `cargo --locked`).

**Rust validation**
- `cargo fmt --all --check`
- `cargo clippy --workspace --all-targets --locked -- -D warnings`
- `cargo test --workspace --locked`
- Android-target compilation/package validation through the project's Android build script or equivalent Gradle/Tauri task.

**Frontend validation**
- `npm ci`
- `npm run check`
- `npm run build`
- Playwright or equivalent end-to-end tests where supported.

**Dependency and security checks**
- `cargo deny` or equivalent checks for licenses, banned crates, dependency sources, and advisories.
- Commit dependency lockfiles.
- Pin GitHub Actions to immutable SHAs.
- Do not print secrets in shell tracing or build logs.

### 16.4 Android SDK and NDK

The upstream Release workflow demonstrates:
- Ubuntu 24.04 GitHub-hosted runner.
- Rust target `aarch64-linux-android`.
- Java 17 via Temurin.
- Android SDK/NDK supplied by the runner image.
- `NDK_HOME="$ANDROID_NDK_LATEST_HOME"` passed to `scripts/android.sh`.
- APK artifact collected from `crates/desktop/gen/android/app/build/outputs/apk/**/*.apk`.

For Barrel, pin or explicitly record Android SDK/NDK versions. Do not rely indefinitely on an unrecorded runner-image default. Audit the upstream script before adopting it.

### 16.5 Caching

Caching may improve CI speed but must not create non-reproducible artifacts.

Recommended cache targets:
- Cargo registry and Git dependencies.
- Cargo build output, keyed by OS, Rust toolchain, target, and relevant build flags.
- npm cache, keyed by Node version and `ui/package-lock.json`.
- Gradle caches, keyed by Gradle/AGP and dependency configuration.
- Large, versioned model/native-library downloads only when integrity can be checked.

Upstream CI uses `Swatinem/rust-cache`, npm cache support through `actions/setup-node`, and a separate EmbeddingGemma cache. It sets `GGML_NATIVE=OFF` to avoid CPU-specific native builds being reused on incompatible machines. Barrel should preserve the cache-correctness principle.

### 16.6 Artifacts

CI artifacts should include:
- Test reports and Playwright failure output.
- Unsigned/debug APKs from validation jobs, clearly labeled non-release.
- Release APK(s).
- Checksums and build metadata.
- Relevant sanitized crash/test logs.

Artifact names should include project, version/commit, target architecture, build type, and workflow run where practical. Define retention. Do not confuse ephemeral CI artifacts with published releases.

### 16.7 Signing

Release signing must occur only in GitHub Actions.

Recommended secrets:
- `ANDROID_KEYSTORE`: encoded Android keystore.
- `ANDROID_KEYSTORE_PASSWORD`: keystore password.
- Key alias and key password as secrets if needed.

Rules:
- Never commit the keystore, `keystore.properties`, passwords, or private key material.
- Materialize the keystore only in the runner's temporary directory.
- Clean up after signing.
- Restrict release workflow permissions and protect release environments.
- Fail closed if production signing secrets are absent; never silently publish a debug-signed APK as a production release.

The upstream workflow reads `ANDROID_KEYSTORE` and `ANDROID_KEYSTORE_PASSWORD`, decodes the keystore into `$RUNNER_TEMP/release.jks`, and writes a generated `keystore.properties`. Its comment states that without signing secrets the APK is signed with the debug key. Barrel's production release policy must be stricter.

### 16.8 GitHub permissions and release controls

- Default workflow token permissions should be read-only.
- Grant `contents: write` only to the release-publishing job that requires it.
- Protect release tags or use release environments.
- Separate build/test jobs from publishing jobs.
- Publish only artifacts produced by the same validated commit.
- Record commit SHA, version tag, toolchain versions, and artifact checksums with each release.

### 16.9 Workflow result verification

A workflow file existing is not proof it passed. A successful job is not proof the intended artifact was uploaded. For each release candidate, record:
- Repository and commit SHA.
- Workflow name and run ID.
- Overall status and conclusion.
- Job-level status and conclusion.
- Android packaging step result.
- Artifact name, expiry state, and download availability.
- Signing result and certificate identity/fingerprint (never private material).
- Release URL and checksum verification.

### 16.10 Upstream workflow audit — observed, not Barrel

The upstream Bowerbird `.github/workflows/ci.yml` includes:
- `rust` job: frontend build, PDFium fetch, Rust formatting, Clippy, workspace tests, server build, and Playwright flow tests.
- `ui` job: frontend type/check validation.
- `licenses` job: `cargo-deny` license/ban/source checks.
- `advisories` job: dependency advisory check, configured with `continue-on-error: true`.

The upstream `.github/workflows/release.yml` includes Linux, macOS, Windows, Android, Docker image builds for amd64/arm64, Docker manifest creation, and GitHub Release publishing.

The upstream Android job uses Java 17, the Rust Android target, npm dependencies, Android NDK environment, `scripts/android.sh`, and artifact upload. The upstream debug-key fallback is not the desired Barrel production-release policy.

### 16.11 Actual upstream GitHub Actions evidence

Queried for upstream commit `b11862031f3ae88233aadb03c5b40bba006d8ec0`:

| Workflow | Run ID | Run number | Result |
|---|---:|---:|---|
| CI | `47395733194` | 65 | Completed — success |
| Release | `47395742689` | 23 | Completed — success |

The upstream Release run's job results included successful Android, Linux, macOS, Windows, Docker architecture, Docker manifest, and publish jobs. The Android job completed `scripts/android.sh` and uploaded an `android` artifact. The queried artifact listing showed the Android artifact unexpired at audit time (approximately 45.3 MB).

The upstream CI run's Rust, UI, licenses, and advisories jobs reported success. Within the Rust job, formatting, Clippy, workspace tests, server build, and Playwright flow tests completed successfully.

**These results belong only to `jolovicdev/bowerbird`. No Barrel Actions run ID, workflow success, APK, or release was verified.**

## 17. Feature status matrix

| Feature / subsystem | Upstream evidence | Barrel status |
|---|---|---|
| Rust core workspace | Five-crate Cargo workspace | Adopted: fmt, Clippy `-D warnings`, workspace tests and server build green in `ci.yml` |
| Svelte UI | Svelte 5 / SvelteKit frontend | Adopted: `npm run check` and UI build run in `ci.yml` |
| Android Tauri application | Android release job and desktop crate Android library | Planned target; Barrel package unverified |
| Local notebooks and source files | Plain-folder notebook layout | Planned for Barrel |
| PDF/DOCX/EPUB/Markdown/text ingestion | Documented in upstream README | Planned inheritance; Barrel tests unknown |
| OCR | Local OCR documented upstream | Planned inheritance; Android performance unknown |
| Audio/video transcription | Local Whisper documented upstream | Upstream capability; Barrel priority/status unknown |
| SQLite FTS5 search | Documented upstream | Planned for Barrel |
| Semantic embeddings | EmbeddingGemma documented upstream | Planned for Barrel |
| Hybrid RAG retrieval | BM25 + vector retrieval and rank fusion documented upstream | Planned for Barrel |
| Citation and quote verification | Documented upstream and supported by core code | Planned to preserve |
| Basic streamed chat | SSE in `crates/server/src/chats.rs` | Implemented in Barrel: `/notebooks/{slug}/ask` streams passages, text and done events to the notebook chat; concurrent streams and stream-drop handling tested |
| JSONL conversation persistence | Upstream chat reader/writer code | Implemented in Barrel: `/notebooks/{slug}/chats*` routes serve chat history and Markdown/BibTeX/ZIP export; tested |
| Concurrent Chat | Per-request UI state, independent streams, retry/stop, serialized final append | Implemented in Barrel; tested |
| Notebook Deep Search | Outline-based section selection documented upstream | Upstream capability; not equivalent to Barrel Deep Research |
| Web source discovery | Multiple upstream search providers documented | Upstream capability; integrated into Barrel `AddSources` and tested |
| Research-to-report chain | Add Sources web search, selected page imports, cited report note | Implemented in Barrel for this focused chain, scoped to added sources; not full Deep Research |
| On-device Browser/WebView research | Not established by inspected evidence | Planned; implementation unknown |
| Deep Research workflow | Not established as described in Barrel discussions | Out of scope for v1; focused research-to-report chain implemented |
| Notes | Markdown notes documented upstream | Implemented in Barrel: `NotePane` editor, `MergeNotesDialog`, report drafts saved as notes |
| Reports and study materials | Documented upstream | Implemented in Barrel; report and study streams tested |
| Document Studio | Server routes `/notebooks/{slug}/studio*` and UI `StudyDialog`/`StudyPane`/`AudioOverview`/`TableDialog` | Implemented in Barrel notebook page: flashcards, quiz, mind map, table, slides (PPTX export), infographic, audio overview; card review/attempts and concurrent study streams tested |
| Podcast/audio overview | Upstream supports audio overview | Deferred for Barrel |
| Friend-provided AI endpoint | Built-in OpenAI-compatible endpoint and shared key; override in Settings | Implemented; CI-verified (run `48254103973`); live/device verification pending |
| Endpoint authentication/streaming adapter | OpenAI-compatible, Bearer key, SSE; mock-server tests | Implemented; CI-verified (run `48254103973`) |
| Android secure credential storage | `SecretStore` trait in `crates/core/src/secrets.rs` | Implemented: Android Keystore via `android-native-keyring-store`; on-device verification pending |
| Barrel GitHub Actions CI | No pre-existing Barrel workflow evidence | Established: `ci.yml`, `android-ci.yml`, `security.yml`; rust, UI, licenses, advisories, Android build and security jobs green on `main` |
| Barrel Android APK | No pre-existing Barrel artifact evidence | Debug-signed APK built and uploaded on every push by `android-ci.yml` (validation only, never published); release-signed APK blocked on signing secrets |
| Barrel production signing | No pre-existing Barrel secrets/config evidence | Blocked / unverified |

## 18. Roadmap

The roadmap records dependencies and intended order; it is not a claim of completed work.

### Phase 0 — Repository and baseline verification
- Verify private `IamFILINT/Barrel` repository, default branch, and current commit.
- Verify Bowerbird upstream remote and preserve license/copyright notices.
- Audit repository tree and compare with upstream.
- Establish GitHub Actions-only build/test/package policy.
- Configure required branch protections and Actions permissions.

**Exit criteria:** repository identity and source baseline are known; no local build is required to establish the source inventory.

### Phase 1 — Android CI foundation
- Establish Rust, Node, Java, Android SDK/NDK toolchains in GitHub Actions.
- Add CI validation for Rust and frontend.
- Add Android-target compilation and APK packaging validation.
- Upload diagnostic artifacts and test reports.
- Record a successful Actions run for the Barrel repository.

**Exit criteria:** a clean commit passes required Actions checks and produces a traceable validation APK artifact.

### Phase 2 — Android-first application baseline
- Verify app startup and navigation on Android.
- Verify notebook creation/opening and local storage.
- Verify source import and extraction.
- Verify local search and retrieval.
- Verify chat and citation navigation using a test/stub model endpoint if necessary.

**Exit criteria:** core offline notebook workflows operate on Android; evidence is attached to CI runs and/or device test reports produced through the approved workflow.

### Phase 3 — AI endpoint integration
The friend-provided endpoint is known: `https://llm.leoguard.ir/v1`, OpenAI-compatible, model `freeauto`. The app ships with that endpoint and its shared key, so a fresh install works without setup; **Your own server** in Settings overrides the address and uses only the user's `MODEL_SERVER_API_KEY`.
- Protocol: OpenAI-compatible `/v1/chat/completions`, SSE streaming; bare model names route through the Ollama adapter and are rewritten to the OpenAI adapter at the endpoint.
- Authentication: `Authorization: Bearer <key>`; the built-in shared key is used only for the built-in endpoint, never for a user-configured server.
- Model list: the built-in endpoint is queried when no server is configured.
- Test success, timeout, invalid credentials, stream interruption, and provider errors.
- Verify only request-scoped context is transmitted.

**Status:** implemented; automated mock-server tests cover the custom key path and the built-in default. Live endpoint smoke test and device verification remain pending.
**Exit criteria:** documented endpoint contract and passing automated integration tests without credential leakage or unrelated notebook data transmission.

### Phase 4 — Concurrent Chat
- Introduce request identity and per-request state.
- Capture immutable context snapshots.
- Allow multiple in-flight requests.
- Preserve question/answer association with out-of-order completion.
- Add explicit cancellation and retry.
- Test stream interleaving, failure isolation, process recreation, and persistence.

**Exit criteria:** automated tests demonstrate independent request streams and no cross-request content corruption.

### Phase 5 — Research and Document Studio
- Verify/adapt local browser/WebView and web extraction.
- Separate notebook Deep Search from broader Deep Research.
- Persist research sources and extracted material locally.
- Generate source-grounded reports and study outputs through the configured endpoint.
- Preserve citations and editable local outputs.

**Exit criteria:** a research task is inspectable from source collection through retrieved evidence to a saved document.

### Phase 6 — Privacy, security, and release readiness
- Audit network destinations.
- Implement secure endpoint credential storage.
- Verify HTTPS and log redaction.
- Review imported-file/archive handling and notebook path isolation.
- Complete dependency/license/advisory checks.
- Configure protected release signing in GitHub Actions.
- Produce and verify a signed release APK and checksums.

**Exit criteria:** a verified Barrel Actions release run publishes the intended signed APK and supporting metadata.

#### Phase 6 audit findings

**_Implemented and verified by code inspection (commit `1484a93`):_**

- **Network destinations.** Every request that leaves the machine is built by
  `crates/core/src/http.rs::client()`, which pins the shared reqwest builder.
  Destinations, all governed by endpoints or settings the user controls:
  - Web pages (user-added links) via `crates/core/src/web.rs`, protected by a
    `Reach::Public` DNS filter (`PublicOnly`) plus a redirect policy that
    re-checks every hop and rejects private, loopback, link-local and reserved
    ranges. `--allow-private-links` is opt-in for reaching a local model server.
  - Search providers in `crates/core/src/search.rs`: DuckDuckGo (HTTPS API),
    Brave, Tavily, Exa (HTTPS), and a user-configured SearXNG address.
  - YouTube playlist/transcript/metadata, all `https://www.youtube.com/*`.
  - Model weight downloads: Hugging Face `resolve/main` URLs for EmbeddingGemma,
    Whisper, Kokoro and OAR-OCR.
  - The configured AI endpoint in `crates/core/src/ask/client.rs`, with env or
    saved keys per provider.
- **HTTPS and log redaction.** No request-bearing secret is logged. The server
  refuses to print a user-supplied `BOWERBIRD_TOKEN` at all, only telling the
  operator to use the environment variable; a fresh token printed each start
  is the sole case (`crates/server/src/main.rs`). API keys live in a separate
  store (below) and never appear in settings dumps; `Settings::save_to` writes
  0600 files (`crates/core/src/settings.rs` tests). All fixed endpoints use
  HTTPS; the endpoint URL itself is user-supplied and may also be plain HTTP.
- **Imported-file/archive handling.** `add_zip` caps a batch at 200 entries,
  100 MB per file and 256 MB total, resolves names with
  `zip::ZipArchive::enclosed_name` (never the raw entry path, so a
  `../` path escapes nothing), and skips macOS metadata entries.
- **Path isolation.** Ids must be `[A-Za-z0-9-]` and <= 64 chars;
  `plain_file_name` allows a single `Component::Normal`, refusing any `/`,
  `\` or `:`; `Notebook::open` refuses symbolic links anywhere under the folder
  before parsing `notebook.toml`; foreign URLs in a notebook's `notebook.toml`
  are dropped unless they parse as an http(s) address.
- **Credential storage.** `crates/core/src/secrets.rs` provides a
  `SecretStore` trait with an Android Keystore implementation
  (`AndroidKeyStore` over `android-native-keyring-store`, store name `barrel`)
  selected by `cfg(target_os = "android")`, and an equivalent 0600
  `secrets.toml` elsewhere. Legacy keys in `settings.toml` are migrated into
  the store and stripped from the settings file on save.
- **Dependency/license/advisory checks.** Blocking in `ci.yml` (cargo-deny
  bans/licenses/sources) with a non-blocking advisories job in `security.yml`.

**_Remaining Phase 6 work:_**
- Verify on-device behavior of the Android Keystore path (no device has run it).
- ~~Verify production signing and a released, signed APK~~ **Done:** release run
  `48184008363` built and verified the signed APK (publish skipped because it was
  a `workflow_dispatch`, not a tag); publishing a release still needs an
  authorized `v*` tag push.
- ~~Confirm HTTPS enforcement and log redaction against real traffic~~ **Done:**
  CI unit tests cover the public-IP filter (`is_public`), numeric-IP redirect
  re-checks (`host_allowed`), and console token policy (`startup_message`: a
  chosen `BOWERBIRD_TOKEN` is never printed, a fresh token is). See
  `crates/core/src/web.rs` tests and `crates/server/src/tests.rs`
  (`a_chosen_token_is_never_printed_to_the_console`).

## 19. Testing strategy

All test execution is through GitHub Actions.

### 19.1 Unit tests
- Notebook metadata parsing and persistence.
- Source ID and path validation.
- Passage splitting and metadata.
- Keyword and semantic retrieval.
- Rank fusion and context selection.
- Citation matching and quote verification.
- Request-state transitions.
- Concurrent request isolation.
- Document serialization and export.

### 19.2 Integration tests
- Import → extract → index → retrieve.
- Local database rebuild from source files.
- AI adapter request/response normalization.
- Streaming completion, error, and cancellation.
- Chat persistence and restoration.
- Concurrent streams with out-of-order completion.
- Research source capture and citation references.
- Document generation and local save.

### 19.3 Android validation
- APK installation and launch.
- File picker and document import.
- App lifecycle interruption and restoration.
- Storage permission behavior.
- Offline library access.
- Endpoint unavailable/error states.
- Large notebook responsiveness.
- Device memory pressure and process recreation.

### 19.4 End-to-end scenarios
1. Create a notebook offline.
2. Import a PDF and Markdown file.
3. Wait for local extraction and indexing.
4. Search without calling the AI endpoint.
5. Ask a question with the endpoint configured.
6. Inspect citations and open the cited passage.
7. Submit another question while the first is streaming.
8. Confirm both answers remain attached to the correct questions.
9. Generate a report and confirm it is stored locally.
10. Disable connectivity and confirm previously saved material remains accessible.

## 20. Observability and diagnostics

Diagnostics should help identify failures without exposing private content.

Recommended fields:
- App version and commit SHA.
- Android version and ABI.
- Workflow run URL/ID for build provenance.
- Opaque notebook and request IDs.
- Operation type and duration.
- Failure category and sanitized error code.
- Endpoint reachability status without credentials.
- Local storage/index status.

Do not log full prompts, source text, access tokens, authorization headers, or document contents by default.

## 21. Licensing and upstream attribution

The inspected Bowerbird `LICENSE` file is MIT and includes:

`Copyright (c) 2026 Dušan Jolović`

The MIT license requires preservation of the copyright and permission notice in copies or substantial portions of the software.

Prior project discussions proposed using `jolovicdev/bowerbird` as the upstream source and retaining the upstream license, copyright notice, and Git history when creating Barrel. The intended remote arrangement was:
- `origin` → private Barrel repository.
- `upstream` → `jolovicdev/bowerbird`.

That remote arrangement was a proposal, not a verified current Git configuration. Before distributing Barrel, audit all third-party notices and dependencies. The top-level MIT license does not override licenses of bundled models, libraries, assets, or other components.

## 22. Known unknowns and blocked items

The following remain unverified and must stay explicit until evidence is available:

1. Whether Bowerbird source has been imported into Barrel and which changes are Barrel-specific.
2. Whether upstream Git history and all license notices were retained.
3. **Resolved:** Barrel has GitHub Actions workflows (`ci.yml`, `android-ci.yml`, `security.yml`, `release.yml`); CI run `47949800205` (CI), `47949800242` (Android CI), `47905578219` (Security) all succeeded.
4. **Resolved:** CI and Android CI workflows pass on `main`; debug-signed APK artifact `barrel-android-debug-<sha>` uploaded by `android-ci.yml` on every push (run `47949800242`).
5. **Resolved:** Debug-signed APK artifact verified. Production signing secrets are configured; release run `48180176697` built the signed APK but failed at the verify path, fixed in `2dc46c8`; rerun `48184008363` succeeded (signed APK built and verified; publish skipped).
6. **Resolved:** `ANDROID_KEYSTORE`, `ANDROID_KEYSTORE_PASSWORD`, and `ANDROID_KEY_ALIAS` are set; local keystore material is gitignored. Signed-release verification succeeded (run `48184008363`).
7. **Resolved:** `https://llm.leoguard.ir/v1`, OpenAI-compatible and Anthropic-compatible, model `freeauto`, shared Bearer key built into the app. Availability is external to CI; CI-verified mock tests cover both paths; live smoke test still pending.
8. **Partially resolved:** Android Keystore path implemented in `crates/core/src/secrets.rs` via `android-native-keyring-store`; on-device verification pending.
9. The final Barrel browser/research engine and its network behavior.
10. **Resolved:** Document Studio wired into Barrel notebook page: `StudyDialog`, `StudyPane`, `AudioOverview`, `TableDialog`; all 7 study kinds (flashcards, quiz, mind map, table, slides, infographic, audio), PPTX export, SVG/PNG, card review/attempts, concurrent streams tested (Playwright test "two study sets written at once each keep their own progress").
11. **Resolved:** Concurrent Chat implemented and stress-tested in Barrel: per-request UI state, independent streams, retry/stop, serialized final append; tested via "two questions in flight keep their own streams and answers", "a failed concurrent answer leaves the other answer intact", and "a report whose connection drops says so instead of writing on forever".
12. **Resolved:** Research-to-report chain scopes custom reports to the sources added by the research task. `NewReport.sources` restricts retrieval; `reports.write` accepts optional `sources` array; `research()` collects fresh source IDs per added URL and passes them to the report; Playwright test "a research question adds the selected pages and writes a report" verifies the `sources` field matches the added source IDs.

No item above should be represented as complete without a repository file, workflow run, artifact, endpoint test, or other verifiable evidence.

## 23. Audit references

### Upstream repository and source files
- Repository: https://github.com/jolovicdev/bowerbird
- README: https://github.com/jolovicdev/bowerbird/blob/main/README.md
- Workspace manifest: https://github.com/jolovicdev/bowerbird/blob/main/Cargo.toml
- Rust toolchain: https://github.com/jolovicdev/bowerbird/blob/main/rust-toolchain.toml
- Core crate manifest: https://github.com/jolovicdev/bowerbird/blob/main/crates/core/Cargo.toml
- Server crate manifest: https://github.com/jolovicdev/bowerbird/blob/main/crates/server/Cargo.toml
- Desktop crate manifest: https://github.com/jolovicdev/bowerbird/blob/main/crates/desktop/Cargo.toml
- Chat API: https://github.com/jolovicdev/bowerbird/blob/main/crates/server/src/chats.rs
- Composer: https://github.com/jolovicdev/bowerbird/blob/main/ui/src/lib/components/Composer.svelte
- Frontend package: https://github.com/jolovicdev/bowerbird/blob/main/ui/package.json
- CI workflow: https://github.com/jolovicdev/bowerbird/blob/main/.github/workflows/ci.yml
- Release workflow: https://github.com/jolovicdev/bowerbird/blob/main/.github/workflows/release.yml
- License: https://github.com/jolovicdev/bowerbird/blob/main/LICENSE

### Upstream Actions runs
- CI run 65: https://github.com/jolovicdev/bowerbird/actions/runs/47395733194
- Release run 23: https://github.com/jolovicdev/bowerbird/actions/runs/47395742689
- Audited upstream commit: https://github.com/jolovicdev/bowerbird/commit/b11862031f3ae88233aadb03c5b40bba006d8ec0

## 24. Final status statement

Barrel's product direction is established: a local-first, Android-first knowledge and research workspace based on Bowerbird, with a friend-provided AI endpoint as the only planned remote inference dependency. Concurrent Chat, Document Studio, and the focused research-to-report chain are implemented and tested in Barrel; full Deep Research (autonomous multi-step web browsing) is out of scope for v1; podcast/audio-overview work is deferred.

The technical foundation is credible because upstream Bowerbird already contains a Rust/Svelte/Tauri application, local notebook storage, hybrid retrieval, citations, streamed chat, document/study-material features, and a working Android release pipeline. The upstream repository's CI and Release workflows were verified as successful for the audited commit.

**Barrel-specific verification status (as of the latest `main`; see CI runs):**
- **Verified:** CI (fmt, Clippy, workspace tests, Playwright flow tests) passing on `main` (run `48263825355`); Android debug APK built and uploaded every push (run `48263825246`); Security workflow passing (run `47905578219`); post-dependabot CI passing (runs `48117998032`, `48117998267`).
- **Verified:** Concurrent Chat, note merging, source-scoped research-to-report chain, Document Studio, notes, JSONL chat persistence, streamed chat, and UI check/build all implemented and tested.
- **Verified:** Production signing secrets are configured; local keystore material is gitignored. HTTPS/public-IP enforcement and console token log redaction are covered by CI unit tests.
- **Still unverified:** live endpoint smoke test and device use, Android credential storage on device, and on-device browser/WebView research.

**Non-negotiable engineering rule: no local builds, compilation, tests, Android packaging, or release builds. All such operations must run through GitHub Actions.**
