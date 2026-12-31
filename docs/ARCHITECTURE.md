# System architecture

## Repository organization

The repository follows a native Rust workspace layout inspired by RSCode's separation of native code, port tracking, docs, and extensions, adapted for Android.

- `native/`: canonical Cargo workspace and Rust crates.
- `port/`: feature mapping, upstream notes, compatibility decisions and verification ledger.
- `docs/`: architecture, UI, Android and product documentation.
- `extensions/`: first-party extension manifests and assets (execution support is future work).
- `.agents/`: project-specific agent profiles and workflows.

## Runtime layers

```text
Slint UI / Android input
          |
App shell + command routing
          |
Use-case services
  |        |          |            |
Editor  Workspace  Language     Source control
engine  service    service      service
          |
Android platform adapters (SAF, lifecycle, clipboard, keyboard)
```

## Crate responsibilities

- `native/crates/ide-core`: stable IDs, commands, settings and shared types.
- `native/crates/editor-engine`: text model, selections, transactions and undo/redo.
- `native/crates/workspace`: workspace roots, document tree and file access policy.
- `native/crates/language-service`: LSP-facing diagnostics and language data models.
- `native/crates/mobile-app`: Slint UI, app state, command routing and platform integration.

A future `native/crates/app` facade may own the full workbench and service registry. It is intentionally not created until there is real functionality to place there.

## Dependency direction

Core crates must not depend on `mobile-app` or Slint. UI calls application use cases through explicit interfaces. Android APIs are wrapped behind platform adapters so editor logic remains testable on desktop.

## Key design decisions

- Text offsets are UTF-8 byte offsets internally; protocol adapters convert to/from LSP UTF-16 positions.
- File access is capability-based: the app only operates on files and directories the user has granted.
- Long-running work is asynchronous and cancellable.
- Diagnostics and errors are structured data, not UI strings.
- Extension execution requires a permission model and sandbox before third-party code is enabled.

## Android-first workbench layout

- Compact app/title bar and workspace switcher.
- Editor tabs and breadcrumbs.
- Editor canvas receives the majority of phone width.
- Explorer, search, source control, run/debug and extensions are navigated through a mobile activity rail / bottom navigation.
- Problems, output, debug console and terminal share a collapsible bottom panel.
- On tablets, the same views can expand into persistent sidebars and resizable panes.

This keeps the familiar workbench concepts while adapting their presentation to touch devices.
