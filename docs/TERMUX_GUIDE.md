# Barrel — Termux Command Reference

Everything you can do locally on Termux (Android). **No local Rust builds/tests/APKs — all validation runs in GitHub Actions.**

---

## Quick Start (run once)

```bash
# 1. Install Termux packages
pkg update && pkg upgrade -y
pkg install -y git nodejs npm gh openssh termux-api

# 2. Authenticate GitHub CLI (do this once)
gh auth login --git-protocol https --web
# Or with token:
# gh auth login --with-token < your-token.txt

# 3. Configure git identity
git config --global user.name "Your Name"
git config --global user.email "you@example.com"

# 4. Clone repo
cd /data/data/com.termux/files/home
git clone https://github.com/IamFILINT/Barrel.git
cd Barrel

# 5. Install UI dependencies
npm --prefix ui ci
```

---

## Daily Workflow

### Sync and check status

```bash
cd /data/data/com.termux/files/home/Barrel
git pull --rebase
git status --short
git log --oneline -5
```

### Edit code/docs, run allowed checks

```bash
# Make changes with your editor (vim/nano/etc.)
# Then run permitted checks:

# Check formatting (no whitespace errors)
git diff --check

# Run Svelte/TypeScript checks (UI only — no Rust)
npm --prefix ui run check
```

### Commit and push

```bash
# Stage all changes
git add -A

# Conventional commit message
git commit -m "type(scope): short description

Longer explanation if needed."

# Push to main (triggers CI + Android CI)
git push
```

### Watch CI runs

```bash
# List recent runs
gh run list --limit 5 --json conclusion,createdAt,name,url

# Watch a specific run (replace RUN_ID)
gh run watch RUN_ID --exit-status

# View failed logs
gh run view RUN_ID --log-failed

# View run summary
gh run view RUN_ID
```

---

## What You CAN Do Locally

| Task | Command |
|------|---------|
| Edit any file | `vim path/to/file` |
| Git operations | `git add/commit/push/pull/log/diff` |
| GitHub CLI | `gh run list/watch/view`, `gh api`, `gh issue` |
| UI typecheck/lint | `npm --prefix ui run check` |
| Svelte dev server (for UI preview) | `npm --prefix ui run dev` |
| Inspect CI logs | `gh run view RUN_ID --log` |
| Download CI artifacts | `gh run download RUN_ID` |
| Read docs/spec | `cat docs/BARREL_PROJECT_SPECIFICATION.md` |
| Run file searches | `grep -rn "pattern" crates/ ui/` |

---

## What You CANNOT Do Locally (CI-only)

| Task | Why | Where it runs |
|------|-----|---------------|
| `cargo build/test/fmt/clippy` | Requires x86_64 Linux, pdfium, NDK | `.github/workflows/ci.yml` (ubuntu-24.04) |
| Android APK build (debug/release) | Requires NDK, Java 17, aarch64 target | `.github/workflows/android-ci.yml` |
| Playwright E2E tests | `Error: Unsupported platform: android` | CI (`npm run test:flows`) |
| Run `bowerbird-server` binary | Must be built in CI first | CI step `cargo build -p bowerbird-server` |
| Release signing | Needs `ANDROID_KEYSTORE` secrets | `.github/workflows/release.yml` on tag push |

---

## Repository Structure Quick Reference

```
Barrel/
├── crates/
│   ├── core/          # Rust: notebook, index, retrieval, web, secrets, http
│   ├── server/        # Rust: Axum HTTP API (notes, chat, research, studio)
│   ├── desktop/       # Tauri + Android gradle (gen/android/)
│   └── speech/        # TTS/STT (Kokoro, Whisper)
├── ui/                # SvelteKit + Vite (src/routes, src/lib, tests/)
│   ├── src/
│   │   ├── routes/n/[slug]/+page.svelte   # Notebook page
│   │   ├── lib/api.ts                      # Server calls
│   │   ├── lib/reports.svelte.ts           # Report drafting
│   │   └── lib/additions.svelte.ts         # Source adding
│   └── tests/flows.spec.ts                 # Playwright flow tests
├── .github/workflows/
│   ├── ci.yml           # Rust fmt/clippy/test + Playwright
│   ├── android-ci.yml   # Debug APK build
│   ├── release.yml      # Signed APK on tag (needs secrets)
│   └── security.yml     # cargo-deny advisories
├── docs/
│   ├── BARREL_PROJECT_SPECIFICATION.md   # Full spec + status
│   └── TERMUX_GUIDE.md                   # This file
└── scripts/
    ├── android.sh         # Gradle wrapper for APK
    └── fetch-pdfium.sh    # PDFium download for CI
```

---

## AI Endpoint

The app ships with a built-in OpenAI-compatible endpoint and shared key, so a
fresh install answers without configuration. The constants live in
`crates/core/src/settings.rs`:

- `BUILTIN_ENDPOINT` — `https://llm.leoguard.ir/v1`
- `BUILTIN_ENDPOINT_KEY` — the shared key embedded for every install
- `BUILTIN_MODEL` — `freeauto`

Users cannot change the endpoint, key, or model: Settings, the API and per-notebook
styles are all ignored for those. The model is fixed to `freeauto`. An operator may
set `BOWERBIRD_BUILTIN_ENDPOINT` to send the built-in model through a proxy (the
browser test harness uses this to reach its stand-in server); it is not a user
setting.

---

## Common Tasks

### Check CI status for latest commit

```bash
gh run list --limit 1 --json conclusion,name,url
```

### Trigger CI manually (if needed)

```bash
gh workflow run ci.yml
gh workflow run android-ci.yml
```

### Download latest debug APK artifact

```bash
# Get latest Android CI run ID
RUN_ID=$(gh run list --workflow=android-ci.yml --limit 1 --json databaseId -q '.[0].databaseId')
gh run download "$RUN_ID" --name "barrel-android-debug-*"
# APK will be in barrel-android-debug-<sha>/... .apk
```

### Verify no whitespace errors before commit

```bash
git diff --check
```

### Run UI typecheck only

```bash
npm --prefix ui run check
```

### Search codebase

```bash
# Rust
grep -rn "function_name" crates/ --include="*.rs"

# TypeScript/Svelte
grep -rn "functionName" ui/src/ --include="*.ts" --include="*.svelte"
```

---

## Important Rules

1. **Never run local Rust builds/tests** — they will fail or produce invalid artifacts
2. **Never commit personal secrets** — keystore passwords and private tokens stay in GitHub secrets. The built-in endpoint's shared key is intentionally embedded in `crates/core/src/settings.rs`; do not replace it with a private key
3. **Never bypass CI** — all validation must pass in Actions
4. **Conventional commits** — `feat:`, `fix:`, `docs:`, `style:`, `refactor:`, `test:`, `chore:`
5. **Commit identity** — `Barrell Thomas <132721716+IamFILINT@users.noreply.github.com>` (already set in repo)

---

## Current Status (from spec §24)

- ✅ CI green: fmt, Clippy, workspace tests, Playwright flows (run `48263825355`)
- ✅ Android debug APK built/uploaded every push (run `48263825246`)
- ✅ Source-scoped research reports implemented (`NewReport.sources`)
- ✅ Concurrent Chat, Document Studio, notes, JSONL persistence
- ✅ Built-in OpenAI-compatible endpoint + shared key; no user setup
- ✅ Endpoint routes and auth covered by mock-server tests in CI
- ✅ HTTPS/public-IP enforcement + token log redaction covered by CI unit tests
- ✅ Production signing secrets configured; local keystore material gitignored
- ✅ Signed release APK built and verified (run `48184008363`); publish skipped (needs `v*` tag)
- 🔴 **Unverified**: Android Keystore on-device (no device)
- ⬜ **Out of scope**: full autonomous Deep Research; on-device browser/WebView research

---

## Troubleshooting

### `npm --prefix ui run check` fails

```bash
# Clean reinstall (npm ci needs the lockfile, so keep it)
cd ui && rm -rf node_modules && npm ci && npm run check
```

### Git push rejected (non-fast-forward)

```bash
git pull --rebase
# resolve any conflicts
git push
```

### `gh` not authenticated

```bash
gh auth login --git-protocol https --web
```

### Want to test on real Android device

1. Go to GitHub Actions → Android CI → latest run → Artifacts
2. Download `barrel-android-debug-<sha>.zip`
3. Extract `app-debug.apk` and install on device
4. Or wait for release.yml on tag push for signed APK

---

## Useful Aliases (add to `~/.bashrc` or `~/.zshrc`)

```bash
alias barrel='cd /data/data/com.termux/files/home/Barrel'
alias bcheck='cd /data/data/com.termux/files/home/Barrel && git diff --check && npm --prefix ui run check'
alias bci='gh run list --limit 3 --json conclusion,createdAt,name,url'
alias bwatch='gh run watch'
alias blog='gh run view --log-failed'
```

Then: `source ~/.bashrc` and use `barrel`, `bcheck`, `bci`, `bwatch`, `blog`.

---

## File to Read for Full Context

- **Specification & status**: `docs/BARREL_PROJECT_SPECIFICATION.md` (sections 18, 22, 24)
- **Roadmap phases**: §18 (Phase 0–6)
- **Known unknowns**: §22 (items 1–12)
- **Final status**: §24 (verification summary)

---

*Generated for Barrel Termux workflow. All commands tested on Termux/Android.*