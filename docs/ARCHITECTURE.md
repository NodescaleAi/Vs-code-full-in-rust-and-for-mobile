# System architecture

## Repository organization

The repository follows a native Rust workspace layout informed by RSCode's separation of the native workbench, platform services, port tracking, and documentation, adapted for Android.

- `native/`: canonical Cargo workspace and Rust crates.
- `port/`: feature mapping, upstream notes, compatibility decisions and verification ledger.
- `docs/`: architecture, UI, Android and product documentation.
- `extensions/`: first-party extension manifests and assets; execution support is future work.

## Runtime layers

```text
egui/eframe workbench
          |
Application state + command routing
          |
Use-case services
  |          |            |             |
Editor    Workspace    Language      Source control
engine    service      service       service
          |
Platform adapters (Android SAF, lifecycle, clipboard, keyboard)
```

## Crate responsibilities

- `native/crates/ide-core`: stable IDs, commands, settings and shared types.
- `native/crates/editor-engine`: UTF-8 text model, selections, transactions and undo/redo.
- `native/crates/workspace`: workspace roots, directory listing and guarded file operations.
- `native/crates/language-service`: LSP-facing diagnostics and language data models.
- `native/crates/mobile-app`: egui/eframe workbench and Android/desktop entry points.

Core crates must not depend on `mobile-app`, egui or Android APIs. UI calls application use cases through explicit interfaces. Android APIs are wrapped behind platform adapters so editor logic remains testable on desktop.

## Key design decisions

- Text offsets are UTF-8 byte offsets internally; protocol adapters convert to/from LSP UTF-16 positions.
- File access is capability-based: the app only operates on files and directories the user has granted.
- Long-running work is asynchronous and cancellable.
- Diagnostics and errors are structured data, not UI strings.
- Extension execution requires a permission model and sandbox before third-party code is enabled.
- The current workbench's sample documents are in-memory; the workspace filesystem service exists but is not yet wired to the UI.

## Workbench layout

- Title bar with product identity, command palette and common actions.
- Activity rail for Explorer, Search, Source Control, Run & Debug, Extensions, Testing and Settings.
- Resizable Explorer/tool sidebar on wide screens; compact navigation on phones.
- Editor tabs, breadcrumbs and syntax-coloured source view.
- Problems, output, terminal and debug console in a collapsible bottom panel.
- Status bar with branch, document state and language metadata.

The visual direction takes cues from VS Code and RSCode but uses Nodescale Code branding and a touch-first layout. It is an independent implementation, not a claim of VS Code feature parity.
