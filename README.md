# AksharFlow (अक्षर-फ्लो)

Free, open-source, offline-first typing studio for **English (QWERTY)** and **Hindi (InScript & Remington GAIL)** built with **Tauri v2**, a **Rust (2024 Edition)** core workspace, and **React 19 + TypeScript + Tailwind CSS v4**.

## Key Features

- **Jungle Journey (800 Structured Lessons per Layout)**: Deterministic 32-unit curriculum (`KeyIntro`, `Drill`, `Words`, `Sentences`, `ReviewChallenge`, and `MiniGame` every 10th lesson) — including EdClub-inspired Common Patterns, Tricky Words & Confusable Pairs, Row-Travel & Single-Hand balance, and an Advanced Speed Ladder up to 75 WPM — with 1-to-5 star progression and soft-lock free jumping (friendly warning before skipping ahead).
- **Canvas Balloon Pop Mini-Game**: Falling-word waves routed through the exact Rust layout/IME keystroke pipeline (`resolve_game_keystroke`), so English QWERTY, Hindi InScript, and Remington GAIL `ि` composition all work natively inside the game.
- **Zero OS Layout Dependency**: Intercepts physical `KeyboardEvent.code` events internally so Hindi InScript and CPCT/SSC Remington GAIL work regardless of your operating system's active keyboard layout, with `CapsLock` ignored on Hindi layers.
- **Authentic Remington GAIL IME & Devanagari Graphemes**: Supports visual-order `ि` reordering across consonant clusters (`f + D + r` to `क्ति`), half-consonant virama stripping (`+ k`), Reph (`Shift+Z`), `Space` IME flush, and `unicode-segmentation` cluster highlighting.
- **Smart Adaptive Engine (Keybr-Style)**: Tracks per-key error rate and EMA latency (capped at 2500 ms), progressively unlocks keys starting from Home Row, and dynamically weights lines 60% toward your top 3 weakest keys.
- **CPCT / SSC Timed Exam Mode**: 1, 2, 5, 10, and 15-minute timed tests with bundled Hindi/English passages, custom saved passages, strict no-Backspace mode, and Net/Gross WPM + KPH scorecards.
- **Analytics & Local Portability**: Chart.js WPM & Accuracy trend graphs, Jungle Star progress summary, Top 5 Weakest Keys drill launcher, Red-to-Green keycap heatmap, SVG 10-finger posture guide, mechanical switch Web Audio synth, bilingual `EN | हिं` UI, Zen Focus mode, and `.json` backup export/import backed by WAL SQLite (`v1` backup compatible).

## Architecture

AksharFlow uses a **Core-First Multi-Host Monorepo**: all typing, IME, curriculum, adaptive, and storage logic lives in `crates/aksharflow-core`, so each UI host only implements presentation.

- `crates/aksharflow-core`: Pure UI-agnostic Rust crate (`keymap`, `grapheme`, `curriculum`, `adaptive`, `corpus`, `metrics`, `session`, `storage`).
- `crates/aksharflow-wasm`: Thin `wasm-bindgen` bridge compiling `aksharflow-core` to WebAssembly for direct static web hosting.
- `src-tauri` + `src/`: **Primary host** — Tauri v2 desktop app (SQLite + `tauri-specta` IPC) **and** standalone web app (WASM + `localStorage` via `src/lib/backend.ts`) sharing the exact same React 19 + Vite + Tailwind CSS v4 + Zustand UI (`Noto Sans Devanagari`, `JetBrains Mono`, `Inter`).
- `apps/craftui`: **Alternate / experimental host** — standalone pure-Rust CraftUI desktop & WASM app over the same `aksharflow-core` engine (excluded from the root Cargo workspace so Tauri builds stay independent of the local `../Craftui` checkout).

See [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) for the multi-host contract and guide for adding new UI hosts.

## Prerequisites

- **Rust** (`1.90+`, Edition 2024) & Cargo
- **Node.js** (`20+`) & **pnpm** (`10+`)
- **Tauri v2 Linux system libraries** (on Linux: `webkit2gtk-4.1`, `gtk+-3.0`)
- *(Optional, CraftUI only)* Sibling `../Craftui` checkout for `apps/craftui`

## Development & Verification

```bash
# Install frontend dependencies
pnpm install

# Primary: Launch Tauri desktop app (hot-reloads Vite + Rust backend)
pnpm tauri:dev

# Build standalone web app (compiles aksharflow-core to WASM + bundles React into dist/)
pnpm build:web

# Alternate: Launch CraftUI desktop app
pnpm craftui:dev
# (or: cargo run --manifest-path apps/craftui/Cargo.toml --features desktop)

# Run Rust core + Tauri workspace tests & export Specta TypeScript bindings
cargo test --workspace

# Run CraftUI tests (requires sibling ../Craftui)
pnpm craftui:test

# Run frontend unit tests
pnpm test

# Typecheck & bundle frontend
pnpm build

# Run every test suite (core + Tauri + CraftUI + web)
pnpm test:all

# Build Tauri desktop application
pnpm tauri:build
```

## Shortcuts

- `Tab` then `Enter`: Load a new practice line or restart the current lesson
- `Ctrl + Backspace`: Clear the preceding grapheme cluster
- `Esc` (Mini-Game): Unlock the currently targeted falling balloon word

## License

Licensed under the **GNU Affero General Public License v3.0 (AGPLv3)**. See [LICENSE](LICENSE).
