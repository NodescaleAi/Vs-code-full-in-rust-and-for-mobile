# Native Rust workspace

This directory is the canonical Rust workspace, following a modular Rust workbench structure while keeping this project Android-first.

- `crates/ide-core`: shared IDs, commands and app types.
- `crates/editor-engine`: UTF-8 text model, editing session and edit history.
- `crates/workspace`: workspace roots and guarded filesystem operations.
- `crates/language-service`: language diagnostics and LSP-facing models.
- `crates/mobile-app`: egui/eframe workbench and Android/desktop entry points.

Run Cargo commands from this directory:

```sh
cargo fmt --all -- --check
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```
