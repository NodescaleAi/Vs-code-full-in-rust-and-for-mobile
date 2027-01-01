# Nodescale Code UI design system

## Product direction

A professional Rust code editor for Android phones and tablets, with desktop support. The workbench takes interaction cues from VS Code and RSCode while retaining Nodescale Code branding and a touch-first layout. Prioritize code visibility, predictable navigation, touch ergonomics, and keyboard-aware layouts.

## Information architecture

1. **Editor** — primary destination; tabs, breadcrumb, source text, cursor/selection and diagnostics.
2. **Explorer** — workspace tree, file actions and recent projects.
3. **Search** — find in current file and workspace.
4. **Source Control** — changes, diff and commit workflow.
5. **Run & Debug** — run configurations, output, breakpoints and debug controls.
6. **Terminal** — integrated shell/output panel, subject to Android process capability.
7. **Extensions** — installed extensions, details, permissions and updates.
8. **Settings** — editor, appearance, keyboard, language, privacy and storage.
9. **Command Palette** — searchable actions and recent commands.
10. **Testing** — discovered tests, run controls and results.

## Phone layout

- Top app bar: Nodescale Code identity, command search, save and overflow actions.
- Activity navigation: compact icons with a selected state; expose active tools in a touch-friendly drawer or compact view.
- File/tab strip: horizontally scrollable; active tab is visually distinct.
- Editor: maximum available height; line numbers and code gutter; horizontal scrolling for code rather than forced wrapping by default.
- Bottom panel: collapsible; defaults closed when a workspace is opened to preserve editor space.
- Keyboard mode: compact editor toolbar above IME with common actions (indent, brackets, arrows, undo/redo).
- Back behavior: dismiss popup/panel first, then keyboard, then navigate out of editor; preserve unsaved edits with a clear prompt.

## Tablet and desktop layout

- Persistent left activity rail and resizable explorer pane.
- Editor occupies the central region with optional secondary editor group.
- Bottom panel can be resized or hidden.
- Hardware keyboard shortcuts, pointer hover affordances and context menus are enabled where available.

## Visual tokens

Initial dark palette follows a restrained editor aesthetic:
- App background: `#1E1E1E`
- Sidebar surface: `#252526`
- Title bar: `#323233`
- Editor surface: `#1E1E1E`
- Border: `#3C3C3C`
- Primary text: `#D4D4D4`
- Secondary text: `#A0A0A0`
- Accent: `#007ACC`
- String: `#CE9178`
- Keyword: `#569CD6`
- Comment: `#6A9955`

Use spacing units based on 4 dp. Primary touch targets should be at least 48 dp where practical. Text must remain readable at Android display scaling settings.

## Touch and accessibility

- Aim for at least 48 dp touch targets for primary controls.
- Never rely on color alone to communicate errors, active state or selection.
- Provide accessible names for icon-only actions.
- Maintain adequate contrast and support system font scaling.
- Keep critical actions reachable without precision gestures.
- Do not make swipe gestures the only way to access a feature.

## Interaction contract

Every control must map to a named command or state transition. UI components should not directly own filesystem, Git, process or language-server logic. Those operations belong to Rust services with explicit errors and progress state. If a service is not connected, the UI must say so and must not simulate a successful operation.

## Current implementation boundary

The egui/eframe app currently provides a responsive workbench shell and an in-memory sample workspace. It includes a basic Rust-oriented syntax-colour layouter and interactive navigation/search/staging previews. Persistent file operations, full syntax grammars, LSP, shell execution, Git, debugging and extension hosting remain separate engineering tasks. See FEATURES.md for exact status.
