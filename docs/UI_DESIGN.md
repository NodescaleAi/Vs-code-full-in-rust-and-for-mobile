# Nodescale Code UI design system

## Product direction

A professional code editor for Android phones and tablets. The interface should feel like a compact developer workstation, not a scaled-down desktop screenshot. Prioritize code visibility, predictable navigation, touch ergonomics, and keyboard-aware layouts.

## Information architecture

1. **Editor** — primary destination; tabs, breadcrumb, source text, cursor/selection, diagnostics.
2. **Explorer** — workspace tree, file actions, recent projects.
3. **Search** — find in current file and workspace.
4. **Source Control** — changes, diff, commit workflow.
5. **Run & Debug** — run configurations, output, breakpoints, debug controls.
6. **Terminal** — integrated shell/output panel, subject to Android process capability.
7. **Extensions** — installed extensions, details, permissions, and updates.
8. **Settings** — editor, appearance, keyboard, language, privacy, and storage.
9. **Command Palette** — searchable actions and recent commands.

## Phone layout

- Top app bar: navigation/menu, workspace or file title, save/action affordances.
- File/tab strip: horizontally scrollable; active tab is visually distinct.
- Editor: maximum available height; line numbers and code gutter; horizontal scrolling for code rather than forced word wrapping by default.
- Bottom tool rail: Explorer, Search, Source Control, Run, Terminal.
- Bottom panel: collapsible; defaults closed to preserve editor space.
- Keyboard mode: compact editor toolbar above IME with common actions (indent, brackets, arrows, undo/redo).
- Back behavior: dismiss popup/panel first, then keyboard, then navigate out of editor; preserve unsaved edits with a clear prompt.

## Tablet and landscape layout

- Persistent left activity rail and resizable explorer pane.
- Editor occupies the central region with optional secondary editor group.
- Bottom panel can be resized or hidden.
- Hardware keyboard shortcuts and pointer hover affordances are enabled where available.

## Visual tokens

Initial dark palette:
- App background: `#111318`
- Surface: `#1B1F27`
- Editor surface: `#171A21`
- Border: `#292F3B`
- Primary text: `#F2F4F8`
- Secondary text: `#AEB7C5`
- Accent: `#8DA9FF`
- Success: `#8CDAA8`
- Warning: `#E7BE78`
- Error: `#F08A8A`

Use spacing units based on 4 px. Use rounded corners consistently (8–12 px). Text must remain readable at Android display scaling settings.

## Touch and accessibility

- Aim for at least 48 dp touch targets for primary controls.
- Never rely on color alone to communicate errors, active state, or selection.
- Provide accessible names for icon-only actions.
- Maintain adequate contrast and support system font scaling.
- Keep critical actions reachable without precision gestures.
- Do not make swipe gestures the only way to access a feature.

## Interaction contract

Every control must map to a named command or state transition. UI components should not directly own filesystem, Git, process, or language-server logic. Those operations belong to Rust services with explicit errors and progress state.

## Initial screen scope

The current Slint screen is a visual shell. Explorer, tabs, editor buffer binding, terminal, and status actions become functional only when connected to the corresponding Rust state/services. See FEATURES.md for exact status.
