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
| Rust workspace and crate boundaries | Implemented | Core, editor, workspace, language-service and mobile-app crates |
| egui/eframe application shell | Partial | Shared desktop/Android entry points and workbench navigation |
| Android NativeActivity entry point | Unverified | Android Rust target check passes; APK/device test pending |
| Desktop application entry point | Partial | Development workbench shell |
| Responsive phone/tablet navigation | Partial | Compact activity navigation on narrow screens; further drawer and IME work required |
| Dark/light appearance toggle | Partial | Runtime toggle; persistent preferences not yet implemented |
| Command Palette | Partial | Basic command filtering and dispatch; not a full fuzzy command registry |

## Editor

| Feature | Status | Notes |
| --- | --- | --- |
| UTF-8 text buffer | Implemented | Byte-range edits validate character boundaries |
| Snapshot undo/redo | Implemented | Core buffer history; not yet fully wired to UI |
| Cursor and selection model | Implemented | Editor session model with UTF-8 boundary handling |
| Multi-cursor editing | Partial | Core operations and tests exist; UI integration incomplete |
| Syntax highlighting | Partial | Basic token colours for Rust, Python, JavaScript/TypeScript, Java/C/C++, HTML, JSON and Markdown; no full TextMate grammar engine |
| Editor text input | Partial | egui multiline editor edits active in-memory document |
| Tabs and dirty state | Partial | Multiple in-memory documents can be opened, switched and closed; persistent documents pending |
| Line numbers and minimap | Planned | |
| Find/replace | Partial | Workspace search and replace-all across in-memory documents; persistent workspace search pending |
| Large-file/virtualized rendering | Planned | |

## Project and files

| Feature | Status | Notes |
| --- | --- | --- |
| Workspace filesystem service | Implemented | Safe relative-path checks, file CRUD and directory listing with tests |
| Workspace Explorer | Partial | Loads disk-backed files and directories; refresh, create, rename and delete are wired through `ide-workspace`; build/device verification pending |
| Persistent file open/save UI | Partial | Current-working-directory loading, open, edit and save are wired; Android SAF picker and permission lifecycle remain planned |
| Workspace search preview | Partial | Searches files loaded from the current workspace; replacement edits remain in memory until each file is saved |
| Autosave and recovery | Planned | |

## Developer tools

| Feature | Status | Notes |
| --- | --- | --- |
| Language diagnostic data model | Implemented | Transport and LSP client not yet present |
| LSP client and completion | Planned | |
| Terminal panel | Partial | Interactive transcript only; does not execute shell commands |
| Git UI preview | Partial | Dirty/stage/commit-message state only; no Git repository operations |
| Debug Adapter Protocol | Planned | |
| Build/run task system | Planned | |
| Extension catalog/host | Planned | Static preview only; no install or execution |

## Mobile platform

| Feature | Status | Notes |
| --- | --- | --- |
| Touch-first design specification | Implemented | See UI_DESIGN.md |
| Hardware keyboard shortcuts | Partial | Command Palette and save shortcuts |
| IME composition and keyboard toolbar | Planned | |
| Back navigation and lifecycle recovery | Planned | |
| Android Storage Access Framework | Planned | |
| Clipboard and share integration | Planned | |
| Accessibility and screen reader behavior | Planned | |
| Arm64 APK packaging workflow | Unverified | Manual cargo-apk workflow added; no packaged APK or device verification yet |

## Release gate

Do not call the product a complete IDE or publish a release until persistent workspace editing, core editor interactions, Android packaging, lifecycle, accessibility, real developer tools and device tests are complete.
