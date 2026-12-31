# System architecture

## Layers

```text
Slint UI / input adapters
        |
Application state + command dispatcher
        |
Use-case services
  |        |          |           |
Editor  Workspace  Language    Source Control
engine  service    service     service
        |
Platform adapters (Android SAF, lifecycle, clipboard, terminal)
```

## Crate responsibilities

- `ide-core`: stable IDs, commands, events, settings types, shared errors.
- `editor-engine`: text model, selections, transactions, undo/redo, line index.
- `ide-workspace`: workspace roots, document tree, safe file operations, persistence boundary.
- `language-service`: LSP protocol types, diagnostics, completion and semantic data models.
- `mobile-app`: Slint UI, app state, command routing, platform integration.

## Dependency direction

Core crates must not depend on `mobile-app` or Slint. UI calls application use cases through explicit interfaces. Android APIs are wrapped behind platform adapters to keep the editor testable on desktop.

## Key design decisions

- Text offsets are UTF-8 byte offsets internally; protocol adapters convert to/from LSP UTF-16 positions.
- File access is capability-based: the app only operates on files and directories the user has granted.
- Long-running work is asynchronous and cancellable.
- Diagnostics and errors are structured data, not UI strings.
- Extension execution requires a permission model and sandbox before third-party code is enabled.

## Non-goals for the first mobile milestone

- Full binary compatibility with VS Code extensions.
- Running arbitrary desktop extensions without adaptation.
- Unrestricted filesystem access on Android.
- Claiming all Code - OSS features are available at launch.
