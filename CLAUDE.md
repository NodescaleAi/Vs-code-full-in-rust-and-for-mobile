# Claude Code Instructions

Read `AGENTS.md` first. It contains the repository-wide rules and takes precedence for project conventions.

## Working context
This repository builds **Nodescale Code**, an independent Rust-first, Android-first code editor. The uploaded Code - OSS source is an architectural reference; RSCode is a reference for native Rust workbench organization. Neither source should be mechanically copied or translated.

## Before changing code
1. Inspect the current branch, working tree, relevant modules, and tests.
2. Read the nearest `AGENTS.md` and relevant files under `docs/`.
3. Identify the user-visible behavior and its acceptance criteria.
4. Prefer a minimal implementation that fits the crate boundaries under `native/crates/`.

## Rust standards
- Run Cargo commands from `native/`.
- Keep core logic UI-agnostic and platform-agnostic.
- Prefer ownership and borrowing over cloning; use `Arc` only when shared ownership is required.
- Return typed errors for recoverable failures; do not silently discard errors.
- Avoid `unwrap()` and `expect()` in production paths. Tests may use them with clear messages.
- Keep unsafe code isolated and documented.
- Add unit tests for edge cases, Unicode, invalid paths, and state transitions.
- Run formatting, tests, and Clippy.

## Slint standards
- Edit UI source under `native/crates/mobile-app/ui/`.
- Keep UI declarative and move business logic into Rust modules.
- Avoid controls that only look interactive. Wire them to real callbacks/state or label them as visual placeholders in the feature documentation.
- Validate the Slint compiler output on every UI change.
- Design for touch-first Android screens and account for software keyboard and system insets.

## Git standards
- Do not force-push, rewrite shared history, or change repository visibility.
- Use descriptive conventional commit messages.
- Never commit secrets, signing keys, local machine paths, or generated build output.
- Summarize changes and tests honestly. Never claim a build passed unless its result is visible.
