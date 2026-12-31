# Gemini CLI Project Guide

Start by reading `AGENTS.md`. Then review the relevant documentation in `docs/`.

This project is Nodescale Code: a Rust-first, mobile-first editor for Android. Keep platform-specific code at the edge, preserve modular crate boundaries, and do not claim feature parity with VS Code.

Before editing:
- Inspect relevant implementation and tests.
- Check whether the feature is implemented, partial, planned, or blocked in `docs/FEATURES.md`.
- Define acceptance criteria.

Before finishing:
- Run `cargo fmt --all -- --check`, `cargo test --workspace`, and `cargo clippy --workspace --all-targets -- -D warnings` where the environment supports them.
- Validate Slint UI compilation for UI changes.
- Report exactly which checks ran and their results.
- Update docs and tests alongside behavior changes.
