# AksharFlow Architecture

AksharFlow follows a **Core-First Multi-Host Monorepo** layout: all domain logic lives in a single UI-agnostic Rust crate (`crates/aksharflow-core`), and every UI frontend is a thin, swappable host on top of it.

```text
AksharFlow/
├── crates/
│   ├── aksharflow-core/     # Shared pure-Rust engine (single source of truth)
│   │   ├── adaptive/        # Weakness weighting, Markov pseudo-words, bigrams & progressive key unlocks
│   │   ├── corpus/          # Embedded English/Hindi corpora & exam passages
│   │   ├── curriculum/      # 32-unit / 800-lesson Jungle Journey blueprint & strict star grading
│   │   ├── grapheme/        # Devanagari grapheme cluster splitting & matching
│   │   ├── keymap/          # Zero-OS-dependency QWERTY, InScript & Remington GAIL IME
│   │   ├── metrics/         # Gross/Net WPM, KPH, accuracy & consistency tracking
│   │   ├── session/         # SessionEngine state machine (all modes + mini-game resolver)
│   │   └── storage/         # StorageBackend trait (SqliteStorage + MemoryStorage + backup JSON)
│   └── aksharflow-wasm/     # Thin wasm-bindgen bridge exposing aksharflow-core to the browser
├── src-tauri/               # Primary Host: Tauri v2 desktop bridge (IPC via tauri-specta)
├── src/                     # Primary UI: React 19 + TypeScript + Tailwind v4 + Zustand
│   └── lib/backend.ts       # Dual-runtime adapter (Tauri IPC on desktop, WASM + localStorage on web)
├── apps/
│   └── craftui/             # Alternate Host: Pure-Rust CraftUI desktop & WASM UI
│                            #   Standalone Cargo workspace; excluded from root Cargo.toml
└── docs/
    └── ARCHITECTURE.md      # This document
```

## Design Contract: "Write Only UI"

1. **All business logic stays in `crates/aksharflow-core`.**
   - Physical keycode → layout mapping (`KeyInputEvent` → `MappedKeyAction`), Devanagari IME composition, grapheme matching, adaptive unlocking, curriculum generation, star calculation, and backup serialization must never be duplicated in TypeScript or `.cui`/widget code.
2. **Hosts only forward events and render snapshots/deltas.**
   - **Tauri + React (`src-tauri/` + `src/`)**: `src-tauri/src/commands.rs` wraps `SessionEngine` with `tauri-specta` IPC commands, generating `src/lib/bindings.ts`. React renders views and calls `commands.*`.
   - **CraftUI (`apps/craftui/`)**: Owns a `SessionEngine` directly in-process (`SqliteStorage` on desktop, `MemoryStorage` + `localStorage` backup on WASM), binds state deltas to `.cui` panels and custom widgets.
3. **Why `apps/craftui` is excluded from the root Cargo workspace.**
   - `apps/craftui` defines its own `[workspace]` and is listed under `exclude` in root [Cargo.toml](../Cargo.toml) because it currently references a sibling local checkout (`../../../Craftui/crates/*`).
   - This keeps `cargo test --workspace`, `pnpm tauri dev`, and CI builds completely unaffected even when `Craftui` is not present locally.

## Running Either Host

| Goal | Command |
| :--- | :--- |
| Run Tauri desktop app (primary) | `pnpm tauri:dev` |
| Build Tauri desktop app | `pnpm tauri:build` |
| Build React + WASM web app (`dist/`) | `pnpm build:web` |
| Rebuild browser WASM package only (`src/wasm-pkg/`) | `pnpm wasm:build` |
| Build CraftUI WASM web app (`apps/craftui/dist/web/`) | `pnpm craftui:web` |
| Run CraftUI desktop app (requires sibling `../Craftui`) | `pnpm craftui:dev` |
| Run core tests only | `pnpm core:test` |
| Run root Cargo workspace tests (core + Tauri bindings) | `cargo test --workspace` |
| Run CraftUI tests | `pnpm craftui:test` |
| Run frontend unit tests | `pnpm test` |
| Typecheck & build web frontend | `pnpm build` |
| Run all checks (core + Tauri + CraftUI + web) | `pnpm test:all` |

## Adding Another UI Host Later

To add a new frontend (e.g., mobile, another Rust GUI toolkit, or CLI trainer):

1. Create a directory under `apps/<host-name>/`.
2. Depend on `aksharflow-core = { path = "../../crates/aksharflow-core" }` (disable default features if SQLite is not needed on the target platform, e.g., WASM).
3. Provide a `StorageBackend` implementation (built-in `SqliteStorage` for native or `MemoryStorage` + backup JSON for web/embedded).
4. Forward physical key events as `KeyInputEvent` to `SessionEngine::process_key` / `resolve_game_keystroke` and render the returned `SessionSnapshot` / `KeyEventDelta`.
