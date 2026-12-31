# VS Code Full in Rust — Mobile

A Rust-first, mobile-focused code editor and development environment by NodescaleAi.

> **Project status:** foundation / early development. This repository is currently an independent Rust implementation project. It is not yet a complete port of Visual Studio Code and does not claim feature parity.

## Goals

- Build the application core and editor engine in Rust.
- Design a touch-first interface for Android phones and tablets.
- Keep filesystem, workspace, text-buffer, language-service, terminal, and extension-host boundaries modular.
- Prefer native Rust implementations; use platform integration only where Android requires it.
- Support desktop development builds where practical, without compromising the mobile-first architecture.

## Architecture

| Crate | Responsibility |
| --- | --- |
| `crates/ide-core` | Shared application types, settings, commands, and events |
| `crates/editor-engine` | Text buffers, selections, edits, undo/redo, and editor state |
| `crates/workspace` | Workspace roots, file operations, and project discovery |
| `crates/language-service` | Language-server protocol boundary and diagnostics model |
| `crates/mobile-app` | Rust application entry point and mobile UI integration |

The workspace will grow as each subsystem is implemented and tested.

## Development

Install a stable Rust toolchain and Android targets appropriate for your build host.

```sh
rustup update stable
cargo test --workspace
cargo check --workspace
```

Android packaging instructions will be added after the mobile UI backend and Android build pipeline are established.

## Development principles

1. No fake feature claims: unfinished features are marked as planned.
2. Keep core logic independent of UI and Android platform APIs.
3. Use safe Rust by default and document any required unsafe boundary.
4. Add unit and integration tests for behavior, not just compilation.
5. Preserve upstream license notices when adapting third-party code.

## Relationship to Visual Studio Code

This project uses the uploaded Code - OSS source as an architectural and feature reference. It is a clean Rust implementation effort, not a mechanical TypeScript-to-Rust translation. Visual Studio Code and its logos/branding are trademarks of Microsoft; this project is not affiliated with or endorsed by Microsoft.

## Status

See [ROADMAP.md](ROADMAP.md) for the staged implementation plan.