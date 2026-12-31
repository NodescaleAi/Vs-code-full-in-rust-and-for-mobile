# Screen and workflow map

This is the intended product UI inventory. Screen designs are specifications until implemented and connected to real Rust services.

## 1. Welcome / project picker
- Open folder or project using Android's document picker.
- Recent workspaces, pinned workspaces, remove-from-recents action.
- Clone repository workflow and trust confirmation.
- Create project from supported templates.
- Storage permission explanation and recovery when access expires.

## 2. Main editor
- App bar with workspace title, command search, save, overflow menu.
- Scrollable document tabs with dirty indicator and close action.
- Breadcrumb navigation and symbol path.
- Code viewport with line numbers, syntax colors, selection, caret, diagnostics and optional minimap on large screens.
- Long-press context actions: select, select all, copy, cut, paste, rename symbol when supported.
- Keyboard accessory row for indentation, brackets, arrows, undo and redo.

## 3. Explorer
- Expand/collapse folders and files.
- New file/folder, rename, delete, copy path, reveal, refresh.
- Drag/reorder only where meaningful on touch devices.
- Hidden files and ignore rules.
- Confirmation and undo for destructive operations.

## 4. Search
- Current-file find/replace.
- Workspace search with include/exclude globs, case sensitivity and regex mode.
- Grouped results by file with preview context.
- Replace one/all with preview and undo support.

## 5. Source control
- Repository status, branch and sync state.
- Changed/untracked/staged groups.
- Side-by-side or unified diff adapted to phone width.
- Stage/unstage, discard with confirmation, commit message editor.
- History and branch switch/create after Git service exists.

## 6. Run and debug
- Run/build task picker and recent configurations.
- Build output, exit status and problem links.
- Debug controls, call stack, variables, breakpoints and debug console.
- Debug Adapter Protocol integration is required for real debugging.

## 7. Terminal and output
- Terminal sessions, shell selection where platform permits, split sessions on tablets.
- Output, problems, debug console and task logs.
- Keyboard-aware terminal resizing and copy/select support.
- Android process restrictions and app sandbox must be respected.

## 8. Extensions
- Browse installed and available extensions from configured registries.
- Extension details, version, publisher, permissions and compatibility.
- Enable/disable, update, uninstall.
- Extension host must be sandboxed; do not execute arbitrary extension code without a capability and permission model.

## 9. Settings
- Search settings.
- Editor: font, size, line height, tab width, wrapping, minimap, rulers.
- Appearance: themes, accent, icons, density.
- Keyboard: shortcuts and keymap.
- Files: autosave, encoding, line endings, exclusions.
- Language: formatter, diagnostics, LSP configuration.
- Privacy, telemetry opt-in/out, storage and about.

## 10. Command palette
- Fuzzy command search, recent commands, keyboard navigation.
- Commands are registered centrally and dispatch through application services.
- Every command has a stable ID, title, category, enablement condition and test.

## 11. Tablet / desktop layout
- Activity rail, resizable explorer, editor groups, bottom panel.
- Secondary editor group and preview.
- Pointer, hardware keyboard, context menu and accessible focus behavior.

## Navigation rules
- The editor is the default destination when a workspace is open.
- On phones, side panels are modal/drawer-like to protect editor width.
- Back closes the topmost popup, then panel/drawer, then keyboard, then returns to project picker.
- Unsaved document changes must never be silently discarded.
