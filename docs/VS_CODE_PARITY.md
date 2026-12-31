# VS Code Feature-Parity Plan (Rust)

This document defines the target scope for Nodescale Code. It is a compatibility and implementation plan, **not a claim that these features already exist**.

## Product rules

1. The application shell, editor engine, workspace model, command system, extension host, and platform adapters are implemented in Rust.
2. The Android and desktop frontends must use the same Rust application services and document model.
3. A visible control is not a feature until it invokes a real command and has an integration test.
4. No feature is marked complete until its tests pass and the relevant platform workflow is verified.
5. VS Code's extension ecosystem includes extensions written in languages other than Rust. Nodescale Code's host/runtime and native core remain Rust; compatible extension packages may contain their own language/runtime assets. A requirement that every third-party extension itself be written in Rust would not be VS Code extension compatibility.

## Workbench and navigation

- [ ] Title bar, command center, window controls, menu bar, layout controls
- [ ] Activity Bar: Explorer, Search, Source Control, Run and Debug, Extensions, Testing, remote/account views
- [ ] Primary Side Bar with resizable/collapsible views and view containers
- [ ] Secondary Side Bar and movable views
- [ ] Editor area, editor groups, split editors, grid layouts, drag/drop tabs
- [ ] Tabs: preview/pinned, dirty indicator, close/reopen, tab sizing and wrapping
- [ ] Breadcrumb navigation and symbol path
- [ ] Bottom Panel: Problems, Output, Debug Console, Terminal, Ports
- [ ] Status Bar: branch, sync, diagnostics, encoding, EOL, language mode, indentation, selection
- [ ] Outline, Timeline, Open Editors, Explorer filtering, context menus
- [ ] Persisted layout, panel sizes, view visibility, workspace state and session restore
- [ ] Phone/tablet adaptation: collapsible sidebars, touch targets, split-view limits, landscape mode

## Text editor

- [ ] Real editable text surface backed by the Rust editor engine
- [ ] Cursor movement, selection, word/line/document navigation
- [ ] Multiple cursors and selections
- [ ] Undo/redo, edit transactions, save points and dirty state
- [ ] Find/replace, regex, match case, whole word, selection scope
- [ ] Bracket pair matching, auto-closing pairs, surrounding pairs
- [ ] Indentation, auto-indent, tabs/spaces, whitespace rendering
- [ ] Line numbers, glyph margin, folding, sticky scroll, minimap
- [ ] Word wrap, rulers, render whitespace, rulers and guides
- [ ] Snippets, code actions, rename symbol, go to definition/references/implementation/type definition
- [ ] Hover, signature help, parameter hints, completion and inline suggestions
- [ ] Syntax highlighting, semantic tokens, language-specific configuration
- [ ] Diff editor, merge/conflict editor, read-only and binary previews
- [ ] Large-file mode, incremental parsing, viewport virtualization and memory limits
- [ ] Accessibility: screen reader, high contrast, keyboard-only operation

## Files and workspaces

- [ ] Open folder/workspace, multi-root workspaces and workspace files
- [ ] Create, rename, move, copy, delete, reveal and open files/folders
- [ ] Exclude patterns, hidden files, file nesting and compact folders
- [ ] Workspace trust and restricted mode
- [ ] Search across files, replace across files, include/exclude globs
- [ ] File watchers, external-change detection and conflict handling
- [ ] Autosave, hot exit, backup/recovery and session restoration
- [ ] Android Storage Access Framework (SAF), scoped storage and persisted URI permissions
- [ ] Symlink-aware path validation and workspace boundary enforcement

## Language intelligence and tooling

- [ ] Language Server Protocol (LSP) client: initialize, capabilities, document sync, diagnostics
- [ ] Completion, hover, signature help, symbols, references, rename, formatting and code actions
- [ ] Semantic tokens, folding ranges, document links, inlay hints and workspace symbols
- [ ] Multiple language servers, restart/status/logging and capability negotiation
- [ ] Task provider and task runner, problem matchers and task output
- [ ] Debug Adapter Protocol (DAP): launch/attach, breakpoints, stepping, variables, watches, call stack
- [ ] Run configurations, launch configuration editor and debug console
- [ ] Integrated terminal: PTY, profiles, tabs, split terminals, environment, scrollback, links
- [ ] Ports forwarding/viewing where platform permits
- [ ] Testing API: discovery, run/debug, test explorer, coverage and results
- [ ] Source Control: Git status, staging, commit, amend, branches, remotes, diffs, merge and conflict resolution

## Extensions and customization

- [ ] Extension gallery/catalog client, search, details, install, update, disable and uninstall
- [ ] Versioned extension manifest, dependencies, activation events and contribution points
- [ ] Extension host isolated from the core process with explicit permissions
- [ ] Commands, menus, keybindings, views, tree views, webviews and status bar contributions
- [ ] Language, debugger, task, terminal, theme, icon-theme and snippet contributions
- [ ] Compatibility API layer and extension compatibility tests
- [ ] Extension signing, provenance, sandboxing, resource limits and safe updates
- [ ] User/workspace settings, profiles, settings scopes and JSON settings editor
- [ ] Keyboard shortcuts editor, chord support, keymap import/export
- [ ] Color themes, file icon themes, product icon themes and token customization
- [ ] Localization, RTL layout and locale-aware input

## Remote, collaboration and productivity

- [ ] Remote workspace transport abstraction (SSH/container/WSL-like providers where supported)
- [ ] Remote extension host and remote terminal
- [ ] Live collaboration primitives and conflict-safe document synchronization
- [ ] Command Palette, Quick Open, Go to Symbol and recent workspaces
- [ ] Multi-root workspace, workspace recommendations and workspace tasks
- [ ] Notifications, progress, quick picks, input prompts and contextual actions
- [ ] Import/export settings and profiles; cloud sync only with explicit opt-in
- [ ] Markdown preview, notebooks, image/media preview and built-in diff viewers

## Security, reliability and performance

- [ ] Permission model for filesystem, terminal, network, extensions and workspace trust
- [ ] Secret storage backed by platform secure storage where available
- [ ] No extension or language-server execution without explicit policy and user consent
- [ ] Crash recovery, telemetry opt-in controls, privacy documentation and audit logs
- [ ] Fuzzing for parsers/protocol boundaries, dependency auditing and supply-chain checks
- [ ] Benchmarks for startup, typing latency, large files, search and memory use
- [ ] Android lifecycle/process-death recovery and low-memory handling
- [ ] Desktop and Android release signing, reproducible builds and upgrade/rollback tests

## Delivery gates

### Gate A — Stable foundation
Rust workspace, CI, command registry, event model, document model, filesystem abstraction and persistent settings.

### Gate B — Real editor
Editable text surface, selections, cursor, undo/redo, tabs, save/open, search/replace and editor tests.

### Gate C — Workbench parity
Activity Bar, primary/secondary sidebars, editor groups, panel, status bar, command palette and layout persistence.

### Gate D — Developer workflow
LSP, terminal, tasks, Git, diagnostics, formatting, completion and DAP.

### Gate E — Extensibility
Extension manifest, gallery integration, isolated extension host, API compatibility and security controls.

### Gate F — Mobile and desktop release
Android SAF, keyboard/IME, lifecycle, accessibility, desktop packaging, device tests, performance and signed release artifacts.

## Current verified baseline

The repository currently contains a small Rust workspace with basic document ID/theme/command types, a UTF-8-safe string buffer with snapshot undo/redo, a workspace path guard, a diagnostic data model, and a Slint application shell. The current Slint screen is a static preview: its toolbar keys are not wired to editor commands, the editor is not connected to the Rust text buffer, and there is no complete LSP, terminal, Git, debugger or extension host yet.

The CI workflow must pass formatting, workspace tests, Clippy and Android target checks before a feature is considered verified. A green CI run alone does not replace installing and testing the Android app on real devices.
