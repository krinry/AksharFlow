# AksharFlow (अक्षर-फ्लो)

[![Version](https://img.shields.io/badge/version-1.0.0-d97706?style=flat-square)](https://github.com/krinry/AksharFlow/releases/tag/v1.0.0)
[![License: AGPL v3](https://img.shields.io/badge/license-AGPL--3.0--or--later-blue.svg?style=flat-square)](LICENSE)
[![Live Demo](https://img.shields.io/badge/live%20demo-aksharflow.krinry.workers.dev-emerald?style=flat-square)](https://aksharflow.krinry.workers.dev/)
[![Rust](https://img.shields.io/badge/core-Rust%202024%20%2B%20WASM-orange?style=flat-square)](crates/aksharflow-core)
[![Tauri v2](https://img.shields.io/badge/desktop-Tauri%20v2-24C8DB?style=flat-square)](src-tauri)

Free, open-source, offline-first adaptive typing studio for **English (QWERTY)** and **Hindi (InScript & Remington GAIL)**. Powered by a shared **Rust (2024 Edition)** engine compiled to both **native desktop (Tauri v2)** and **WebAssembly (React 19 + TypeScript + Tailwind CSS v4)** — zero account required, zero cloud tracking, zero OS keyboard layout setup.

### 🌐 Live Web App: [aksharflow.krinry.workers.dev](https://aksharflow.krinry.workers.dev/)

---

## Key Features (v1.0.0)

- **Smart Adaptive v2 Engine**
  - **4 Practice Sub-Modes**:
    - **Flow Words** — `3,854` English & `3,799` Hindi NFC-normalized words weighted toward your weakest keys.
    - **Reflex Pseudo-Words** — Pronounceable Markov pseudo-words built strictly from unlocked keys (including valid Devanagari syllable clusters) to train pure finger reflex.
    - **Bigram Sniper** — Tracks and drills your slowest or most error-prone 2-key transitions (e.g., `th`, `qu`, `क→ि`).
    - **Exam Rhythm** — Mixes capitals, punctuation, and numbers once 15+ keys are unlocked.
  - **Rolling Window Confidence + Inactivity Decay**: Uses a rolling EMA error rate and latency (capped at 2500 ms) so early mistakes do not permanently penalize a key, with gentle 7-day decay to resurface neglected keys.
  - **Starting Level Picker**: Jump in at **Beginner** (Home Row), **Intermediate** (Core Alpha), or **Exam Speed** (All Keys).
  - **Cross-Mode Weak-Key Radar**: Toggleable tracking feeds Jungle & Exam errors into your weak-key radar without prematurely unlocking Adaptive keys.
- **Jungle Journey (800 Structured Multi-Stage Lessons per Layout)**
  - Deterministic **32-unit × 25-lesson** roadmap (`KeyIntro`, `Drill`, `Words`, `Sentences`, `ReviewChallenge`, and a `MiniGame` every 10th lesson).
  - Real teaching-length multi-stage drills (`Warm-up → Core Pattern → Speed Check → Endurance`) with selectable length presets: **Quick (`0.6×`)**, **Standard (`1.0×`)**, and **Intensive (`1.5×`)**.
  - **Strict Passing Gates & 0–5 Star Rubric**: Per-kind minimum **Real Accuracy** (`90–95%`), target WPM, Boss error cap (`≤ 6%`), focus-key accuracy (`≥ 88%`), and consistency requirements for 4–5 stars.
  - **Progression Mode Toggle**: Choose **Recommended** (soft-unlock with jump warning) or **Strict Mastery** (hard lock until the previous lesson earns 3+ stars).
  - **Actionable Feedback**: Lesson complete modal breaks down **Real Accuracy vs Final Accuracy**, **Error Rate %**, **Consistency**, exact failure reason chips, and a one-click **Retry Focused Drill** button.
- **Authentic Hindi IME & Zero OS Layout Dependency**
  - Intercepts physical `KeyboardEvent.code` events so Hindi **InScript** and **Remington GAIL** work identically regardless of your system keyboard layout (`CapsLock` ignored on Hindi layers).
  - Visual-order `ि` reordering across consonant clusters (`f + D + r` → `क्ति`), Reph (`Shift+Z`), `Space` IME flush, and `unicode-segmentation` Devanagari cluster matching.
  - Multi-key telemetry credits **every** physical key in composed clusters (e.g., both `ि` and `क` for `कि`).
- **Timed Exam Mode (CPCT / SSC Practice)**
  - 1, 2, 5, 10, and 15-minute timed tests with bundled Hindi/English passages, custom saved passages, strict no-Backspace mode, and Net/Gross WPM + KPH scorecards.
- **Canvas Balloon Pop Mini-Game**
  - Falling-word waves routed through the exact Rust layout/IME keystroke pipeline (`resolve_game_keystroke`).
- **Analytics, Audio & Local Portability**
  - WPM & Accuracy trend charts, Top 5 Weakest Keys & Slowest 2-Key Transitions launcher, Red-to-Green keycap heatmap, SVG 10-finger posture guide.
  - Synthesized Web Audio mechanical sound profiles (`Muted`, `Clicky Blue`, `Tactile Brown`, `Linear Red`, `Deep Thock`).
  - Bilingual **English | हिंदी** interface, light/dark themes, Zen Focus mode, and `.json` backup export/import backed by WAL SQLite (desktop) or `localStorage` (web).

---

## Architecture

AksharFlow uses a **Core-First Multi-Host Monorepo** where all domain logic lives in `crates/aksharflow-core`:

```text
AksharFlow/
├── crates/
│   ├── aksharflow-core/    # Shared pure-Rust engine (adaptive, corpus, curriculum, keymap, metrics, session, storage)
│   └── aksharflow-wasm/    # Thin wasm-bindgen bridge compiling aksharflow-core to WebAssembly
├── src-tauri/              # Desktop host (Tauri v2 + SQLite + tauri-specta IPC)
├── src/                    # Primary UI (React 19 + TypeScript + Tailwind v4 + Zustand)
├── public/                 # SEO assets (robots.txt, sitemap.xml, webmanifest, icons)
└── apps/craftui/           # Alternate experimental pure-Rust UI host (standalone workspace)
```

See [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) for the multi-host contract.

---

## Quick Start & Development

```bash
# Install frontend dependencies
pnpm install

# Build standalone Web app (Rust WASM + React dist/)
pnpm build:web

# Launch Tauri v2 desktop dev mode
pnpm tauri:dev

# Run Rust core unit tests (25 tests incl. full 2,400-lesson verification)
pnpm core:test

# Run frontend unit tests & production build
pnpm test && pnpm build

# Build Tauri desktop release bundles
pnpm tauri:build
```

## Keyboard Shortcuts

- `Tab` then `Enter` — Load a new practice line or restart the current lesson
- `Ctrl + Backspace` — Clear the preceding grapheme cluster
- `Esc` (Mini-Game) — Unlock the currently targeted falling balloon word

## License & Notice

Copyright (C) 2026 AksharFlow Contributors.

Licensed under the **GNU Affero General Public License v3.0 or later (`AGPL-3.0-or-later`)**. See [LICENSE](LICENSE) for full terms.

AksharFlow is an independent open-source project and is not affiliated with, endorsed by, or sponsored by any government exam board or third-party typing platform.
