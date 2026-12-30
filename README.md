# Barrel

**Languages:** [English](README.md) · [Русский](README.ru.md) · [中文](README.zh.md) · [فارسی](README.fa.md) · [العربية](README.ar.md)

[![License: PolyForm Strict 1.0.0](https://img.shields.io/badge/license-PolyForm%20Strict%201.0.0-a3161f)](LICENSE)

**Website:** <https://iamfilint.github.io/Barrel/>

Barrel is an Android-first, local-first research and knowledge workspace.
Notebooks, sources, indexes, conversations and generated documents stay on the
device. Model inference uses a built-in OpenAI-compatible endpoint provided by
a trusted operator. No credential is embedded or configurable through the web UI.
See [operator model setup](docs/OPERATOR_MODEL.md) to use a local or hosted model.

Builds, tests, Android packaging and releases run in GitHub Actions.

## Highlights

- **Checked quotes.** Every citation carries the words it quotes. Barrel looks
  them up in the source the citation names, across passage boundaries, and
  marks a quote that isn't there, or that is attributed to the wrong source.
- **Your sources.** PDF, Word, EPUB, Markdown, plain text, web pages, YouTube
  captions, and audio or video recordings transcribed on-device with Whisper.
  Scanned PDFs are read with PP-OCRv5.
- **Search by keyword and by meaning.** SQLite FTS5 (BM25) fused with
  EmbeddingGemma vectors by weighted reciprocal rank, so a question worded
  differently from the source still finds it.
- **Autonomous web search.** Since 0.3, Barrel decides whether a question needs
  fresh information and writes its own search queries, then cites what it
  finds. No checkbox, no API key.
- **Notes and reports.** Save answers to notes; write a study guide, briefing,
  timeline, FAQ or a report you describe, each written with citations.
- **Study material.** Flashcards with Anki export, quizzes, mind maps, data
  tables, slide decks (PPTX), infographics, and audio overviews voiced
  on-device with Kokoro.
- **Concurrent chat.** Several questions can be in flight at once; each keeps
  its own stream, answer and citations.
- **Runs where you work.** An Android APK, desktop apps for Linux, macOS and
  Windows, and a web app served from your own machine. Light and dark themes,
  eleven languages.

## Download

Signed 64-bit ARM Android APKs and their `SHA256SUMS` are attached to each
[release](https://github.com/IamFILINT/Barrel/releases).
Verify the checksum before installing.

## What leaves your device

Notebooks, the search index, OCR, transcription and the voices of audio
overviews stay on the device. Barrel sends no analytics and doesn't check for
updates. This is everything that goes out:

| What | Where | When |
| --- | --- | --- |
| Your question, earlier turns of that conversation, and the passages found for it | The built-in model endpoint | Each question |
| The parts of your sources behind a notebook's overview | The same endpoint | When a notebook's sources change |
| The parts a report or study set draws on | The same endpoint | Each time you make one |
| A link you add | That website, and the sites its pictures are on | When you add it |
| A YouTube video you add | YouTube, for the video's captions | When you add it |
| A web search for sources | DuckDuckGo, or your own SearXNG set in Settings | Each search |
| Requests for the local models | Hugging Face and GitHub, each file checked against its recorded SHA-256 | Each model's first use |

## Build and run

Barrel needs Rust 1.95 or newer and Node.js 22.17 or newer, plus PDFium for
reading PDFs. On Debian or Ubuntu:

```sh
sudo apt-get install cmake clang libwebkit2gtk-4.1-dev libayatana-appindicator3-dev librsvg2-dev
scripts/fetch-pdfium.sh
npm --prefix ui ci && npm --prefix ui run build
cargo build --workspace --release
```

The server binary in `target/release/` prints a sign-in link at startup; open
it in a browser, or open the address and sign in with the token as the
password. The desktop and Android builds, and the exact test commands, are in
[CONTRIBUTING.md](CONTRIBUTING.md) and [ARCHITECTURE.md](ARCHITECTURE.md).

## Tests

```sh
cargo test --workspace
npm --prefix ui run check
ui/node_modules/.bin/playwright install chromium
npm --prefix ui run test:flows
```

`test:flows` runs the browser tests that need no model key against a stand-in
model server in `ui/tests/model-server.mjs`. See
[CONTRIBUTING.md](CONTRIBUTING.md) for the end-to-end and live suites.

## Continuous integration

- `.github/workflows/ci.yml` — formatting, clippy with warnings as errors, the
  workspace tests, the browser flows, the UI type check, and `cargo deny` for
  licenses and advisories.
- `.github/workflows/release.yml` — on `v*` tags and manual runs: a signed
  64-bit ARM Android APK, `SHA256SUMS`, and the GitHub release.
- `.github/workflows/android-ci.yml` — the Android build and packaging path.
- `.github/workflows/security.yml` — scheduled dependency and advisory checks.
- `.github/workflows/pages.yml` — this website.

## License

[PolyForm Strict 1.0.0](LICENSE): the source is published so you can read and
study it, but it is not open source. You may use it for noncommercial purposes
only; you may not distribute it, modify it, or build new works from it. The
software by others included in the releases, and the models the app downloads,
are listed with their licenses in
[THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

[ARCHITECTURE.md](ARCHITECTURE.md) describes how the code fits together,
[CONTRIBUTING.md](CONTRIBUTING.md) how to send a change, and
[SECURITY.md](SECURITY.md) how to report a vulnerability.

### Quick library search

Select **Search all notebooks** in the top bar. Ctrl/Command+K opens it outside
a notebook; Ctrl/Command+Shift+K opens it from a notebook without replacing its
existing search shortcut. Open any result with Enter, or Esc to close. Search
runs against the existing library API; jumping from a result stays in the
local reader and does not start an automatic model overview.
