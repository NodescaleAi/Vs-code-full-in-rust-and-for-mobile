# Roadmap

This roadmap tracks implementation, not promises. A feature is complete only after implementation, tests, and device/build verification.

## Phase 0 — Repository foundation
- [x] Establish project identity and Rust-first architecture.
- [x] Add the Cargo workspace and core crate boundaries.
- [x] Add CI for formatting, linting and tests.

## Phase 1 — Editor foundation
- [x] UTF-8-safe text buffer and edit operations.
- [x] Cursor movement, selection model and undo/redo primitives.
- [x] Workspace filesystem service with guarded paths and CRUD tests.
- [ ] Multi-cursor UI, selection rendering and editor commands.
- [ ] File-backed documents and persistent save/open (multi-document in-memory tabs now exist).
- [ ] Line index, minimap and large-file strategy.
- [ ] Full syntax grammar and language-aware editor configuration.

## Phase 2 — Android and desktop workbench
- [x] Select and document egui/eframe as the Rust-native UI backend.
- [x] Add shared Android NativeActivity and desktop application entry points.
- [x] Add a VS Code-inspired workbench shell with activity navigation and bottom panels.
- [ ] Complete phone drawer navigation, IME behavior and system insets.
- [ ] Android Storage Access Framework integration.
- [ ] Build and install a debug APK on a real Android device.

## Phase 3 — Developer tools
- [x] Add initial Explorer, workspace search and Source Control UI previews.
- [ ] Connect Explorer to the workspace filesystem service.
- [ ] Add result navigation and persistent workspace search/replace (in-memory search/replace-all exists).
- [ ] LSP client, diagnostics, completion, hover and formatting.
- [ ] Integrated terminal with an Android-compatible process strategy.
- [ ] Real Git status, diff, stage, commit and history integration.
- [ ] Build/run task system and Debug Adapter Protocol.

## Phase 4 — Extensibility and parity
- [ ] Extension manifests, registry client and capability model.
- [ ] Sandboxed extension host and API compatibility layer.
- [ ] Settings persistence, themes, keybindings and accessibility.
- [ ] Localization, performance, reliability and security hardening.
- [ ] Verify the experimental arm64 APK workflow, then add signing, update strategy and device matrix.

## Acceptance gates
- Every subsystem has behavior-focused unit tests.
- `cargo fmt --all -- --check` passes.
- `cargo clippy --workspace --all-targets -- -D warnings` passes.
- `cargo test --workspace` passes.
- Android builds are verified on actual supported devices before release claims.
