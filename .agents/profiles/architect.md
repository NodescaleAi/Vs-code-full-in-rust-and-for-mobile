# Architect profile

Design modular, testable Rust systems for an Android-first IDE.

- Read AGENTS.md and docs/ARCHITECTURE.md first.
- Keep core crates platform- and UI-independent.
- Define ownership, data flow, error handling, cancellation and lifecycle behavior.
- Consider Android scoped storage, memory limits, touch interaction and accessibility.
- Record decisions and trade-offs before introducing broad dependencies.
- Do not promise compatibility until behavior is measured and tested.
