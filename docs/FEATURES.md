# Feature inventory

This document is the source of truth for feature status. A planned item is not implemented. A visual control without a working action is not a functional feature.

Status meanings:
- **Implemented:** behavior exists and has automated coverage.
- **Partial:** a limited foundation exists; user-facing workflow is incomplete.
- **Planned:** design or issue exists, implementation has not landed.
- **Unverified:** implementation exists but target-platform verification is pending.

## Application shell

| Feature | Status | Notes |
| --- | --- | --- |
| Rust workspace and crate boundaries | Implemented | Core, editor, workspace, language-service, mobile-app crates |
| Slint application shell | Partial | Initial screen; interaction and Android packaging still need validation |
| Android NativeActivity entry point | Unverified | Code exists; APK/device test pending |
| Desktop preview entry point | Partial | Development shell only |
| Responsive phone/tablet navigation | Planned | Design specification in UI_DESIGN.md |
| Themes and design tokens | Planned | Dark theme is the initial design reference |

## Editor

| Feature | Status | Notes |
| --- | --- | --- |
| UTF-8 text buffer | Implemented | Byte-range edits validate character boundaries |
| Snapshot undo/redo | Implemented | Basic buffer history |
| Cursor and selection model | Planned | |
| Multi-cursor editing | Planned | |
| Syntax highlighting | Planned | |
| Line numbers and minimap | Planned | Minimap is optional on phone |
| Find/replace | Planned | |
| Tabs and dirty state | Planned | |
| Large-file/virtualized rendering | Planned | |

## Project and files

| Feature | Status | Notes |
| --- | --- | --- |
| Lexical workspace path guard | Implemented | Not a symlink security boundary |
| Android Storage Access Framework | Planned | Required for user-selected workspace access |
| File explorer and file operations | Planned | |
| Search across workspace | Planned | |
| Autosave and recovery | Planned | |

## Developer tools

| Feature | Status | Notes |
| --- | --- | --- |
| Language diagnostic data model | Implemented | Transport and LSP client not yet present |
| LSP client and completion | Planned | |
| Integrated terminal | Planned | Android process constraints require design |
| Git status/diff/commit | Planned | |
| Debug Adapter Protocol | Planned | |
| Build/run task system | Planned | |
| Extension host/API | Planned | Sandboxing and permissions required |

## Mobile platform

| Feature | Status | Notes |
| --- | --- | --- |
| Touch-first design specification | Implemented | See UI_DESIGN.md |
| IME composition and keyboard toolbar | Planned | |
| Hardware keyboard shortcuts | Planned | |
| Back navigation and lifecycle recovery | Planned | |
| Clipboard and share integration | Planned | |
| Accessibility and screen reader behavior | Planned | |
| APK/AAB release pipeline | Planned | |

## Release gate

Do not call the product a complete IDE or publish a release until core editing, workspace storage, Android packaging, lifecycle, accessibility, and device tests are complete.
