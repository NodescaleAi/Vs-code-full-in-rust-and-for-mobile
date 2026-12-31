# Roadmap

This roadmap tracks implementation, not promises. A feature is complete only after implementation, tests, and device/build verification.

## Phase 0 — Repository foundation
- [x] Establish the project identity and Rust-first architecture.
- [ ] Add the Cargo workspace and core crate boundaries.
- [ ] Add CI for formatting, linting, and tests.

## Phase 1 — Editor foundation
- [ ] UTF-8-safe text buffer and edit operations.
- [ ] Selection, cursor movement, undo/redo, and multi-cursor model.
- [ ] Line index, viewport model, and large-file strategy.
- [ ] File open/save and dirty-state tracking.

## Phase 2 — Android application
- [ ] Select and document a Rust-native UI backend.
- [ ] Touch-first layout: editor, tabs, file explorer, command palette, and bottom panel.
- [ ] Android lifecycle, keyboard, back navigation, storage permissions, and SAF integration.
- [ ] Build and install a debug APK on a real Android device.

## Phase 3 — Developer tools
- [ ] Workspace explorer, search, and replace.
- [ ] Syntax highlighting and language configuration.
- [ ] LSP client, diagnostics, completion, hover, and formatting.
- [ ] Integrated terminal using an Android-compatible process strategy.
- [ ] Git integration.

## Phase 4 — Extensibility and parity
- [ ] Extension manifest and capability model.
- [ ] Sandboxed extension host and API compatibility layer.
- [ ] Debug adapter protocol.
- [ ] Settings sync, themes, keybindings, accessibility, and localization.
- [ ] Performance, reliability, and security hardening.

## Acceptance gates
- Every subsystem has unit tests.
- `cargo fmt --all -- --check` passes.
- `cargo clippy --workspace --all-targets -- -D warnings` passes.
- `cargo test --workspace` passes.
- Android builds are verified on actual supported devices before release claims.
