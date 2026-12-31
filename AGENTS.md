# Repository instructions for AI coding agents

These instructions apply to the entire repository unless a deeper `AGENTS.md` overrides them.

## Project identity
- Product: Nodescale Code, a mobile-first Rust code editor / IDE.
- Primary target: Android phones and tablets.
- UI toolkit: Slint with Rust application logic.
- Canonical Cargo workspace: `native/`.
- This is an independent implementation inspired by Code - OSS and RSCode architecture. It is not an official Microsoft product and must not claim full VS Code compatibility.

## Non-negotiable engineering rules
1. Read the relevant source files and tests before editing.
2. Keep editor and workspace logic independent of the UI toolkit and Android APIs.
3. Use safe Rust by default. Any unsafe block requires a narrow boundary, a safety comment, and review.
4. Do not add fake buttons or claim functionality that is not wired to application state.
5. Do not mark a feature complete until it is implemented, tested, and verified on the target platform when applicable.
6. Preserve license and copyright notices when adapting external code. Do not copy proprietary Microsoft assets or branding.
7. Prefer small, reviewable commits and add regression tests for bug fixes.
8. Avoid unnecessary dependencies; explain why a new dependency is needed.

## Rust workflow
Run Cargo commands from `native/`:
```sh
cd native
cargo fmt --all -- --check
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
``
Use stable Rust and workspace-pinned dependency versions where practical. Keep public APIs documented.

## UI workflow
- Edit Slint source under `native/crates/mobile-app/ui/`.
- Follow `docs/UI_DESIGN.md` and `docs/SCREEN_MAP.md` for responsive behavior, spacing, colors, touch targets, and navigation.
- Design for narrow portrait screens first; tablet layouts are progressive enhancements.
- All interactive controls must have an explicit state/action contract documented and tested.
- Support keyboard, touch, accessibility labels, and system insets.

## Android workflow
- Read `docs/ANDROID_ARCHITECTURE.md`.
- Do not assume desktop compilation proves Android compatibility.
- Verify Android target builds and APK installation separately.
- Storage access must use Android's supported document/workspace permission model; do not assume unrestricted filesystem access.

## Documentation
Update `docs/FEATURES.md`, `ROADMAP.md`, and relevant architecture docs when feature status or architecture changes. Distinguish implemented, partial, planned, and blocked work.
