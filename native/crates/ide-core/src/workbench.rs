//! Stateful workbench model shared by Android and desktop frontends.
//! This is UI-independent application state; rendering and platform I/O live elsewhere.

use std::collections::BTreeMap;

/// Built-in workbench views exposed by the Activity Bar.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum ActivityView {
    Explorer,
    Search,
    SourceControl,
    RunAndDebug,
    Extensions,
    Testing,
}

/// Built-in bottom panel views.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PanelView {
    Problems,
    Output,
    DebugConsole,
    Terminal,
    Ports,
}

/// Stable identifier for an editor group.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct EditorGroupId(pub u64);

/// An open editor tab. File access and persistence are handled by the workspace service.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EditorTab {
    pub uri: String,
    pub title: String,
    pub language_id: Option<String>,
    pub dirty: bool,
    pub pinned: bool,
    pub preview: bool,
}

impl EditorTab {
    pub fn new(uri: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            uri: uri.into(),
            title: title.into(),
            language_id: None,
            dirty: false,
            pinned: false,
            preview: true,
        }
    }
}

/// A group of tabs within the editor grid.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EditorGroup {
    pub id: EditorGroupId,
    pub tabs: Vec<EditorTab>,
    pub active_tab: Option<usize>,
}

impl EditorGroup {
    fn new(id: EditorGroupId) -> Self {
        Self { id, tabs: Vec::new(), active_tab: None }
    }

    pub fn active(&self) -> Option<&EditorTab> {
        self.active_tab.and_then(|index| self.tabs.get(index))
    }

    pub fn open(&mut self, tab: EditorTab) -> usize {
        if let Some(index) = self.tabs.iter().position(|existing| existing.uri == tab.uri) {
            self.active_tab = Some(index);
            return index;
        }

        if tab.preview {
            if let Some(index) = self.tabs.iter().position(|existing| existing.preview && !existing.pinned && !existing.dirty) {
                self.tabs[index] = tab;
                self.active_tab = Some(index);
                return index;
            }
        }

        self.tabs.push(tab);
        let index = self.tabs.len() - 1;
        self.active_tab = Some(index);
        index
    }

    pub fn close(&mut self, index: usize, force: bool) -> Result<EditorTab, CloseTabError> {
        let tab = self.tabs.get(index).ok_or(CloseTabError::MissingTab)?;
        if tab.dirty && !force {
            return Err(CloseTabError::UnsavedChanges);
        }
        let removed = self.tabs.remove(index);
        self.active_tab = match (self.tabs.len(), self.active_tab) {
            (0, _) => None,
            (len, Some(active)) if active > index => Some(active - 1),
            (len, Some(active)) if active == index => Some(index.min(len - 1)),
            (_, Some(active)) => Some(active),
            (_, None) => Some(0),
        };
        Ok(removed)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CloseTabError {
    MissingTab,
    UnsavedChanges,
}

/// Top-level workbench command. UI widgets and keybindings dispatch these same commands.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WorkbenchCommand {
    ShowExplorer,
    ShowSearch,
    ShowSourceControl,
    ShowRunAndDebug,
    ShowExtensions,
    ShowTesting,
    TogglePrimarySidebar,
    ToggleSecondarySidebar,
    TogglePanel,
    ShowProblems,
    ShowOutput,
    ShowDebugConsole,
    ShowTerminal,
    ShowPorts,
    NewEditorGroup,
    CloseActiveEditor,
    ToggleZenMode,
}

/// A keybinding uses normalized key names and explicit modifiers.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct Keybinding {
    pub key: String,
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub meta: bool,
}

impl Keybinding {
    pub fn new(key: impl Into<String>, ctrl: bool, alt: bool, shift: bool, meta: bool) -> Self {
        Self { key: key.into().to_ascii_lowercase(), ctrl, alt, shift, meta }
    }
}

/// Command palette entry.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CommandEntry {
    pub id: String,
    pub label: String,
    pub category: Option<String>,
    pub keybinding: Option<Keybinding>,
}

/// Mutable workbench state, independent of any specific UI toolkit.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WorkbenchState {
    pub groups: Vec<EditorGroup>,
    pub active_group: EditorGroupId,
    pub primary_sidebar_visible: bool,
    pub secondary_sidebar_visible: bool,
    pub panel_visible: bool,
    pub active_view: ActivityView,
    pub active_panel: PanelView,
    pub zen_mode: bool,
    pub command_registry: BTreeMap<String, CommandEntry>,
    next_group_id: u64,
}

impl Default for WorkbenchState {
    fn default() -> Self {
        let first = EditorGroupId(1);
        let mut state = Self {
            groups: vec![EditorGroup::new(first)],
            active_group: first,
            primary_sidebar_visible: true,
            secondary_sidebar_visible: false,
            panel_visible: true,
            active_view: ActivityView::Explorer,
            active_panel: PanelView::Terminal,
            zen_mode: false,
            command_registry: BTreeMap::new(),
            next_group_id: 2,
        };
        state.register_builtin_commands();
        state
    }
}

impl WorkbenchState {
    pub fn active_group(&self) -> Option<&EditorGroup> {
        self.groups.iter().find(|group| group.id == self.active_group)
    }

    pub fn active_group_mut(&mut self) -> Option<&mut EditorGroup> {
        self.groups.iter_mut().find(|group| group.id == self.active_group)
    }

    pub fn open_editor(&mut self, tab: EditorTab) -> usize {
        self.active_group_mut().expect("workbench always has an active group").open(tab)
    }

    pub fn new_editor_group(&mut self) -> EditorGroupId {
        let id = EditorGroupId(self.next_group_id);
        self.next_group_id = self.next_group_id.saturating_add(1);
        self.groups.push(EditorGroup::new(id));
        self.active_group = id;
        id
    }

    pub fn activate_group(&mut self, id: EditorGroupId) -> bool {
        if self.groups.iter().any(|group| group.id == id) {
            self.active_group = id;
            true
        } else {
            false
        }
    }

    pub fn register_command(&mut self, entry: CommandEntry) {
        self.command_registry.insert(entry.id.clone(), entry);
    }

    pub fn search_commands(&self, query: &str, limit: usize) -> Vec<&CommandEntry> {
        let query = query.trim().to_lowercase();
        if query.is_empty() {
            return self.command_registry.values().take(limit).collect();
        }
        self.command_registry
            .values()
            .filter(|entry| {
                entry.label.to_lowercase().contains(&query)
                    || entry.id.to_lowercase().contains(&query)
                    || entry.category.as_deref().is_some_and(|category| category.to_lowercase().contains(&query))
            })
            .take(limit)
            .collect()
    }

    pub fn dispatch(&mut self, command: WorkbenchCommand) {
        match command {
            WorkbenchCommand::ShowExplorer => self.show_view(ActivityView::Explorer),
            WorkbenchCommand::ShowSearch => self.show_view(ActivityView::Search),
            WorkbenchCommand::ShowSourceControl => self.show_view(ActivityView::SourceControl),
            WorkbenchCommand::ShowRunAndDebug => self.show_view(ActivityView::RunAndDebug),
            WorkbenchCommand::ShowExtensions => self.show_view(ActivityView::Extensions),
            WorkbenchCommand::ShowTesting => self.show_view(ActivityView::Testing),
            WorkbenchCommand::TogglePrimarySidebar => self.primary_sidebar_visible = !self.primary_sidebar_visible,
            WorkbenchCommand::ToggleSecondarySidebar => self.secondary_sidebar_visible = !self.secondary_sidebar_visible,
            WorkbenchCommand::TogglePanel => self.panel_visible = !self.panel_visible,
            WorkbenchCommand::ShowProblems => self.show_panel(PanelView::Problems),
            WorkbenchCommand::ShowOutput => self.show_panel(PanelView::Output),
            WorkbenchCommand::ShowDebugConsole => self.show_panel(PanelView::DebugConsole),
            WorkbenchCommand::ShowTerminal => self.show_panel(PanelView::Terminal),
            WorkbenchCommand::ShowPorts => self.show_panel(PanelView::Ports),
            WorkbenchCommand::NewEditorGroup => { self.new_editor_group(); }
            WorkbenchCommand::CloseActiveEditor => {
                if let Some(group) = self.active_group_mut() {
                    if let Some(index) = group.active_tab {
                        let _ = group.close(index, false);
                    }
                }
            }
            WorkbenchCommand::ToggleZenMode => {
                self.zen_mode = !self.zen_mode;
                if self.zen_mode {
                    self.primary_sidebar_visible = false;
                    self.secondary_sidebar_visible = false;
                    self.panel_visible = false;
                }
            }
        }
    }

    fn show_view(&mut self, view: ActivityView) {
        self.active_view = view;
        self.primary_sidebar_visible = true;
    }

    fn show_panel(&mut self, panel: PanelView) {
        self.active_panel = panel;
        self.panel_visible = true;
    }

    fn register_builtin_commands(&mut self) {
        let entries = [
            ("workbench.view.explorer", "View: Show Explorer", "View"),
            ("workbench.view.search", "View: Show Search", "View"),
            ("workbench.view.scm", "View: Show Source Control", "View"),
            ("workbench.view.debug", "View: Show Run and Debug", "View"),
            ("workbench.view.extensions", "View: Show Extensions", "View"),
            ("workbench.action.terminal.toggle", "Terminal: Toggle Panel", "Terminal"),
            ("workbench.action.showCommands", "View: Show Command Palette", "General"),
            ("workbench.action.quickOpen", "Go to File", "Navigation"),
            ("workbench.action.findInFiles", "Search: Find in Files", "Search"),
            ("workbench.action.files.save", "File: Save", "File"),
            ("workbench.action.files.newFile", "File: New Text File", "File"),
            ("workbench.action.togglePanel", "View: Toggle Panel", "View"),
        ];
        for (id, label, category) in entries {
            self.register_command(CommandEntry {
                id: id.into(),
                label: label.into(),
                category: Some(category.into()),
                keybinding: None,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preview_tab_is_replaced_but_pinned_tab_is_kept() {
        let mut group = EditorGroup::new(EditorGroupId(1));
        group.open(EditorTab::new("file:///a.rs", "a.rs"));
        group.open(EditorTab::new("file:///b.rs", "b.rs"));
        assert_eq!(group.tabs.len(), 1);
        assert_eq!(group.active().map(|tab| tab.uri.as_str()), Some("file:///b.rs"));
        group.tabs[0].pinned = true;
        group.open(EditorTab::new("file:///c.rs", "c.rs"));
        assert_eq!(group.tabs.len(), 2);
    }

    #[test]
    fn dirty_tab_requires_explicit_force_to_close() {
        let mut group = EditorGroup::new(EditorGroupId(1));
        let mut tab = EditorTab::new("file:///a.rs", "a.rs");
        tab.dirty = true;
        group.open(tab);
        assert_eq!(group.close(0, false), Err(CloseTabError::UnsavedChanges));
        assert!(group.close(0, true).is_ok());
    }

    #[test]
    fn command_dispatch_opens_expected_views_and_panels() {
        let mut state = WorkbenchState::default();
        state.dispatch(WorkbenchCommand::ShowSearch);
        assert_eq!(state.active_view, ActivityView::Search);
        assert!(state.primary_sidebar_visible);
        state.dispatch(WorkbenchCommand::ShowProblems);
        assert_eq!(state.active_panel, PanelView::Problems);
        assert!(state.panel_visible);
    }

    #[test]
    fn command_palette_search_matches_labels_and_categories() {
        let state = WorkbenchState::default();
        assert!(state.search_commands("terminal", 10).iter().any(|entry| entry.id == "workbench.action.terminal.toggle"));
        assert!(state.search_commands("navigation", 10).iter().any(|entry| entry.label == "Go to File"));
    }

    #[test]
    fn editor_groups_can_be_created_and_activated() {
        let mut state = WorkbenchState::default();
        let second = state.new_editor_group();
        assert_eq!(state.groups.len(), 2);
        assert!(state.activate_group(EditorGroupId(1)));
        assert_eq!(state.active_group, EditorGroupId(1));
        assert!(!state.activate_group(EditorGroupId(99)));
        assert_eq!(second, EditorGroupId(2));
    }

    #[test]
    fn zen_mode_hides_chrome() {
        let mut state = WorkbenchState::default();
        state.dispatch(WorkbenchCommand::ToggleZenMode);
        assert!(state.zen_mode);
        assert!(!state.primary_sidebar_visible);
        assert!(!state.panel_visible);
    }
}
