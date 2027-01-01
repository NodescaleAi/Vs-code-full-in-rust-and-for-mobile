# Repository instructions for AI coding agents

These instructions apply to the entire repository unless a deeper `AGENTS.md` overrides them.

## Project identity
- Product: Nodescale Code, a mobile-first Rust code editor / IDE.
- Primary target: Android phones and tablets; desktop is also supported.
- UI toolkit: egui/eframe with Rust application logic.
- Canonical Cargo workspace: `native/`.
- This is an independent implementation inspired by Code - OSS and RSCode architecture. It is not an official Microsoft product and must not claim full VS Code compatibility.

## Non-negotiable engineering rules
1. Read the relevant source files and tests before editing.
2. Keep editor and workspace logic independent of egui/eframe and Android APIs.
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
```
Use stable Rust and workspace-pinned dependency versions where practical. Keep public APIs documented.

## UI workflow
- Implement the native workbench under `native/crates/mobile-app/src/` using egui/eframe.
- Keep UI state and rendering separate from filesystem, Git, process, and language-server services.
- Design narrow portrait screens first; tablet and desktop layouts are progressive enhancements.
- All interactive controls must have an explicit state/action contract documented and tested.
- Support touch, hardware keyboard, accessibility labels, and system insets.

## Android workflow
- The app uses eframe's Android NativeActivity integration.
- Do not assume desktop compilation proves Android compatibility.
- Verify Android target builds and APK installation separately.
- Storage access must use Android's supported document/workspace permission model; do not assume unrestricted filesystem access.

## Documentation
Update `docs/FEATURES.md`, `ROADMAP.md`, and relevant architecture docs when feature status or architecture changes. Distinguish implemented, partial, planned, and blocked work.
