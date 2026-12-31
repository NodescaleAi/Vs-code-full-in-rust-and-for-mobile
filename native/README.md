# Native Rust workspace

This directory is the canonical Rust workspace, following the separation used by RSCode while keeping this project Android-first.

- `crates/ide-core`: shared IDs, commands and app types.
- `crates/editor-engine`: text model and edit history.
- `crates/workspace`: workspace roots and path policy.
- `crates/language-service`: language diagnostics and LSP-facing models.
- `crates/mobile-app`: Slint UI and Android/desktop entry points.

Run Cargo commands from this directory:

```sh
cargo fmt --all -- --check
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```
