# Nodescale Code — Rust Mobile IDE

A Rust-first, Android-first code editor and development environment by NodescaleAi, with desktop support.

> **Project status: early workbench with disk-backed workspace integration.** The egui/eframe app now loads files and folders from its current working directory through `ide-workspace`; Explorer refresh, create file/folder, open, edit, save, rename, and delete actions are connected to filesystem operations. Android Storage Access Framework integration is still pending, so the current root is the process working directory. Real terminal execution, Git operations, LSP, debugging, and extension hosting remain unfinished. This is an independent implementation, not a complete VS Code port.

## Product goals

- Build application logic and editor subsystems in Rust.
- Deliver a touch-first experience for Android phones and tablets.
- Keep editor, workspace, language, Git, and extension services modular.
- Share the Rust workbench across Android and desktop where platform APIs permit.

## Repository layout

```text
.
├── native/                 # Canonical Rust workspace
│   ├── Cargo.toml
│   └── crates/
│       ├── editor-engine/   # UTF-8 text buffer, edits, undo/redo and editor session
│       ├── ide-core/        # Shared IDs, commands and workbench types
│       ├── workspace/       # Workspace filesystem operations and path guards
│       ├── language-service/# Diagnostics and LSP-facing models
│       └── mobile-app/      # egui/eframe Android and desktop workbench
├── port/                    # Upstream parity tracking and port notes
├── docs/                    # Product and engineering documentation
├── extensions/              # Built-in extension manifests and assets
└── .github/                 # CI and contributor instructions
```

## Current workbench

- VS Code-inspired activity rail, Explorer, Search, Source Control, Run & Debug, Extensions, Testing, and Settings views.
- Editor tabs, breadcrumbs, code editing, basic syntax colours for common programming languages, line/column status, and save-state feedback.
- Search across files loaded from the current workspace directory.
- Git change/staging and commit-message interface preview.
- Problems, Output, Terminal, and Debug Console panels.
- Command Palette, dark/light appearance toggle, and responsive phone/tablet layout.

The Explorer and editor are connected to the `ide-workspace` filesystem service. File and folder operations are written to disk, and the app can refresh its workspace view. The initial root is the process working directory; a proper Android Storage Access Framework picker and permission lifecycle are still needed. Terminal, Git, build/run, test, debugger, and extension controls clearly report that their service is not connected; they do not pretend to execute those operations.

## Current Rust crates

| Crate | Responsibility |
| --- | --- |
| `ide-core` | Shared IDs, commands and app types |
| `editor-engine` | UTF-8 text buffer, edits, snapshot undo/redo and editor session |
| `ide-workspace` | Workspace filesystem operations and path-boundary checks |
| `language-service` | Diagnostic and language-service data models |
| `mobile-app` | egui/eframe workbench and Android/desktop entry points |

## UI and feature documentation

- [UI design system](docs/UI_DESIGN.md)
- [Screen and workflow map](docs/SCREEN_MAP.md)
- [Feature inventory](docs/FEATURES.md)
- [Architecture](docs/ARCHITECTURE.md)
- [Android architecture](docs/ANDROID_ARCHITECTURE.md)
- [Roadmap](ROADMAP.md)
- [Porting ledger](port/ledger.md)

## Development

Run Rust commands from `native/`:

```sh
cd native
cargo fmt --all -- --check
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

Android builds require the Android SDK/NDK and the `aarch64-linux-android` target. CI checks the Android Rust library target; this does not prove APK packaging or real-device compatibility.

An experimental arm64 APK packaging workflow is available under **GitHub Actions → Android APK → Run workflow**. It uploads an APK artifact only if packaging succeeds. This workflow has not yet been verified on a physical Android device.

## Engineering principles

1. No fake feature claims; incomplete work stays marked as planned or partial.
2. Keep core logic independent of UI and Android APIs.
3. Use safe Rust by default and document any required unsafe boundary.
4. Add behavior-focused tests, including Unicode and invalid-input cases.
5. Preserve third-party license notices when adapting external code.
6. Verify Android builds and real-device behavior before release claims.

## Relationship to upstream projects

This project studies Code - OSS and RSCode for architecture and workbench interaction patterns. It is an independent Rust implementation and does not copy proprietary Microsoft assets or branding. Visual Studio Code is a Microsoft trademark; this project is not affiliated with or endorsed by Microsoft. RSCode is a separate Rust project; preserve its Apache-2.0 license and NOTICE if any of its source code is ever adapted. This repository does not claim ownership of RSCode.
