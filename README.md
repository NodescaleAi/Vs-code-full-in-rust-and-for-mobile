# Nodescale Code — Rust Mobile IDE

A Rust-first, Android-first code editor and development environment by NodescaleAi.

> **Project status: early foundation.** This is an independent implementation inspired by the architecture and workflows of Code - OSS. It is not a complete Visual Studio Code port and does not claim feature parity. The current Slint screen is a UI preview; many controls are not yet connected to working services.

## Product goals

- Build application logic and editor subsystems in Rust.
- Deliver a touch-first experience for Android phones and tablets.
- Provide desktop preview builds where practical.
- Keep editor, workspace, language, Git, and extension services modular.
- Make features real, tested, and documented rather than shipping visual-only promises.

## Current architecture

| Crate | Responsibility |
| --- | --- |
| `crates/ide-core` | Shared IDs, commands, settings and application types |
| `crates/editor-engine` | UTF-8 text buffer, edits, snapshot undo/redo |
| `crates/workspace` | Workspace root and lexical relative-path guard |
| `crates/language-service` | Diagnostic and language-service data models |
| `crates/mobile-app` | Slint UI and Rust Android/desktop application shell |

## UI and feature documentation

- [UI design system](docs/UI_DESIGN.md) — colors, spacing, touch targets, phone/tablet layout.
- [Screen and workflow map](docs/SCREEN_MAP.md) — editor, explorer, search, Git, run/debug, terminal, extensions, settings and command palette.
- [Feature inventory](docs/FEATURES.md) — implemented, partial, planned and unverified status.
- [Architecture](docs/ARCHITECTURE.md) — crate boundaries, dependency direction and design decisions.
- [Android architecture](docs/ANDROID_ARCHITECTURE.md) — Slint backend, Android integration and build prerequisites.
- [Roadmap](ROADMAP.md) — staged milestones and acceptance gates.

## AI coding-agent instructions

Repository-wide rules are in [AGENTS.md](AGENTS.md). Tool-specific guidance is also included:

- [Claude Code](CLAUDE.md)
- [Gemini CLI](GEMINI.md)
- [GitHub Copilot](.github/copilot-instructions.md)
- [Cursor](.cursor/rules/nodescale-code.mdc)
- [Windsurf](.windsurfrules)

All agents should read `AGENTS.md` first and keep feature-status documentation accurate.

## Development

Install stable Rust and the Android SDK/NDK for Android builds.

```sh
rustup update stable
rustup target add aarch64-linux-android
cargo fmt --all -- --check
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

See [Android architecture](docs/ANDROID_ARCHITECTURE.md) for NDK and packaging notes. A desktop check does not prove Android packaging or device compatibility.

## Engineering principles

1. No fake feature claims; incomplete work stays marked as planned.
2. Keep core logic independent of UI and Android platform APIs.
3. Use safe Rust by default and document any required unsafe boundary.
4. Add behavior-focused tests, including Unicode and invalid-input cases.
5. Preserve third-party license notices when adapting external code.
6. Verify Android builds and real-device behavior before release claims.

## Relationship to Visual Studio Code

This project uses the uploaded Code - OSS source as an architectural and feature reference. It is an independent Rust implementation, not a mechanical TypeScript-to-Rust translation. Visual Studio Code and its logos/branding are trademarks of Microsoft; this project is not affiliated with or endorsed by Microsoft.

## Status

See [FEATURES.md](docs/FEATURES.md) and [ROADMAP.md](ROADMAP.md) for the current implementation status and next milestones.
