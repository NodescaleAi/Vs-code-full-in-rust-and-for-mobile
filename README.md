# Nodescale Code — Rust Mobile IDE

A Rust-first, Android-first code editor and development environment by NodescaleAi.

> **Project status: early foundation.** This is an independent implementation inspired by Code - OSS and RSCode architecture. It is not a complete Visual Studio Code port and does not claim feature parity. The current Slint screen is a UI preview; many controls are not yet connected to working services.

## Product goals

- Build application logic and editor subsystems in Rust.
- Deliver a touch-first experience for Android phones and tablets.
- Keep editor, workspace, language, Git, and extension services modular.
- Keep Android-specific integration isolated from core Rust crates.

## Repository layout

```text
.
├── native/                 # Canonical Rust workspace
│   ├── Cargo.toml
│   └── crates/
│       ├── app/             # Future app/workbench facade
│       ├── mobile-app/      # Slint Android/desktop shell
│       ├── editor-engine/   # Text model and editing
│       ├── ide-core/        # Shared IDs, commands and types
│       ├── workspace/       # Workspace and filesystem policy
│       └── language-service/# LSP-facing models and services
├── port/                    # Upstream parity tracking and port notes
├── docs/                    # Product and engineering documentation
├── extensions/              # Built-in extension manifests and assets
├── .agents/                 # Agent roles, skills and workflows
├── .github/                 # CI and Copilot instructions
├── AGENTS.md
├── CLAUDE.md
└── README.md
```

The `app` facade is a planned boundary; it is not yet a separate crate.

## Current Rust crates

| Crate | Responsibility |
| --- | --- |
| `native/crates/ide-core` | Shared IDs, commands and app types |
| `native/crates/editor-engine` | UTF-8 text buffer, edits, snapshot undo/redo |
| `native/crates/workspace` | Workspace root and lexical relative-path guard |
| `native/crates/language-service` | Diagnostic and language-service data models |
| `native/crates/mobile-app` | Slint UI and Android/desktop app shell |

## UI and feature documentation

- [UI design system](docs/UI_DESIGN.md)
- [Screen and workflow map](docs/SCREEN_MAP.md)
- [Feature inventory](docs/FEATURES.md)
- [Architecture](docs/ARCHITECTURE.md)
- [Android architecture](docs/ANDROID_ARCHITECTURE.md)
- [Roadmap](ROADMAP.md)
- [Porting ledger](port/ledger.md)

## AI coding-agent instructions

Read [AGENTS.md](AGENTS.md) first. Tool-specific guidance: [Claude](CLAUDE.md), [Gemini](GEMINI.md), [Copilot](.github/copilot-instructions.md), [Cursor](.cursor/rules/nodescale-code.mdc), and [Windsurf](.windsurfrules).

## Development

Run Rust commands from `native/`:

```sh
cd native
cargo fmt --all -- --check
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

Android builds require the Android SDK/NDK and the `aarch64-linux-android` target. See [Android architecture](docs/ANDROID_ARCHITECTURE.md). A desktop check does not prove APK packaging or device compatibility.

## Engineering principles

1. No fake feature claims; incomplete work stays marked as planned.
2. Keep core logic independent of UI and Android APIs.
3. Use safe Rust by default and document any required unsafe boundary.
4. Add behavior-focused tests, including Unicode and invalid-input cases.
5. Preserve third-party license notices when adapting external code.
6. Verify Android builds and real-device behavior before release claims.

## Relationship to upstream projects

This project uses the uploaded Code - OSS archive as an architectural reference and studies RSCode's Rust workspace organization. It is an independent implementation, not a mechanical TypeScript-to-Rust translation. Visual Studio Code is a Microsoft trademark; this project is not affiliated with or endorsed by Microsoft. RSCode is a separate project; this repository does not claim ownership of its code.
