use eframe::egui;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use ide_workspace::{EntryKind, Workspace};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SideView { Explorer, Search, Git, Run, Extensions, Testing, Settings }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BottomView { Problems, Output, Terminal, Debug }

pub struct NodescaleCode {
    files: BTreeMap<String, String>,
    saved: BTreeMap<String, String>,
    directories: BTreeSet<String>,
    filename: String,
    open_tabs: Vec<String>,
    source: String,
    side: SideView,
    bottom: BottomView,
    show_sidebar: bool,
    show_bottom: bool,
    show_palette: bool,
    palette_query: String,
    search_query: String,
    replace_with: String,
    new_file_name: String,
    save_as_name: String,
    commit_message: String,
    terminal_input: String,
    terminal_lines: Vec<String>,
    staged: BTreeSet<String>,
    status: String,
    light_theme: bool,
    workspace: Option<Workspace>,
    workspace_root: String,
    selected_path: String,
    rename_to: String,
    new_folder_name: String,
    confirm_delete: bool,
}

#[cfg(not(test))]
fn default_workspace_root() -> PathBuf {
    std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
}

#[cfg(test)]
fn default_workspace_root() -> PathBuf {
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(1);
    let root = std::env::temp_dir().join(format!("nodescale-app-test-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
    std::fs::create_dir_all(root.join("src")).expect("create isolated test workspace");
    std::fs::write(root.join("src/main.rs"), "fn main() { println!(\"Welcome to Nodescale Code\"); }\n").expect("seed main file");
    std::fs::write(root.join("src/lib.rs"), "pub fn welcome() -> &'static str {\n    \"Hello from Nodescale Code\"\n}\n").expect("seed lib file");
    root
}

impl Default for NodescaleCode {
    fn default() -> Self {
        let root = default_workspace_root();
        let workspace = Workspace::new(root.clone());
        let mut files = BTreeMap::new();
        let mut saved = BTreeMap::new();
        let mut directories = BTreeSet::new();
        let _ = collect_workspace_files(&workspace, Path::new(""), &mut files, &mut saved, &mut directories, 0);
        let filename = if files.contains_key("src/main.rs") { "src/main.rs".to_owned() } else { files.keys().next().cloned().unwrap_or_default() };
        let source = files.get(&filename).cloned().unwrap_or_default();
        Self {
            files, saved, directories,
            filename: filename.clone(),
            open_tabs: if filename.is_empty() { Vec::new() } else { vec![filename] },
            source,
            side: SideView::Explorer,
            bottom: BottomView::Terminal,
            show_sidebar: true,
            show_bottom: true,
            show_palette: false,
            palette_query: String::new(),
            search_query: String::new(),
            replace_with: String::new(),
            new_file_name: String::new(),
            save_as_name: String::new(),
            commit_message: String::new(),
            terminal_input: String::new(),
            terminal_lines: vec!["Nodescale Code terminal panel".into(), "Workspace files are loaded from disk.".into()],
            staged: BTreeSet::new(),
            status: format!("Workspace: {}", root.display()),
            light_theme: false,
            workspace: Some(workspace),
            workspace_root: root.display().to_string(),
            selected_path: String::new(),
            rename_to: String::new(),
            new_folder_name: String::new(),
            confirm_delete: false,
        }
    }
}

fn collect_workspace_files(
    workspace: &Workspace,
    relative: &Path,
    files: &mut BTreeMap<String, String>,
    saved: &mut BTreeMap<String, String>,
    directories: &mut BTreeSet<String>,
    depth: usize,
) -> std::io::Result<()> {
    if depth > 32 { return Ok(()); }
    for entry in workspace.list_directory(relative)? {
        if matches!(entry.name.as_str(), ".git" | "target" | ".idea" | ".gradle") { continue; }
        let key = entry.relative_path.to_string_lossy().replace('\\', "/");
        match entry.kind {
            EntryKind::Directory => { directories.insert(key); collect_workspace_files(workspace, &entry.relative_path, files, saved, directories, depth + 1)?; },
            EntryKind::File => {
                if let Ok(contents) = workspace.read_file(&entry.relative_path) {
                    saved.insert(key.clone(), contents.clone());
                    files.insert(key, contents);
                }
            }
            EntryKind::Symlink => {}
        }
    }
    Ok(())
}

fn path_parent_key(path: &str) -> String {
    Path::new(path).parent()
        .filter(|parent| *parent != Path::new("."))
        .map(|parent| parent.to_string_lossy().replace('\\\\', "/"))
        .unwrap_or_default()
}

fn draw_workspace_tree(
    ui: &mut egui::Ui,
    parent: &str,
    directories: &BTreeSet<String>,
    files: &BTreeMap<String, bool>,
) -> Option<String> {
    let child_directories: Vec<String> = directories.iter()
        .filter(|path| path_parent_key(path) == parent)
        .cloned().collect();
    for path in child_directories {
        let name = Path::new(&path).file_name().unwrap_or_default().to_string_lossy().into_owned();
        let mut selected_child = None;
        let response = ui.collapsing(format!("📁 {name}"), |ui| {
            selected_child = draw_workspace_tree(ui, &path, directories, files);
        });
        if response.header_response.clicked() { return Some(path); }
        if selected_child.is_some() { return selected_child; }
    }

    let child_files: Vec<String> = files.keys()
        .filter(|path| path_parent_key(path) == parent)
        .cloned().collect();
    for path in child_files {
        let name = Path::new(&path).file_name().unwrap_or_default().to_string_lossy().into_owned();
        let dirty = files.get(&path).copied().unwrap_or(false);
        let label = if dirty { format!("📄 {name}  ●") } else { format!("📄 {name}") };
        if ui.selectable_label(false, label).clicked() { return Some(path); }
    }
    None
}

impl NodescaleCode {
    fn is_dirty(&self, path: &str) -> bool {
        self.files.get(path) != self.saved.get(path)
    }

    fn sync_active_file(&mut self) {
        self.files.insert(self.filename.clone(), self.source.clone());
    }

    fn open_file(&mut self, path: &str) {
        if let Some(contents) = self.files.get(path).cloned() {
            self.filename = path.to_owned();
            if !self.open_tabs.iter().any(|tab| tab == path) {
                self.open_tabs.push(path.to_owned());
            }
            self.source = contents;
            self.status = format!("Opened {path}");
        }
    }

    fn save_file(&mut self) {
        if self.filename.is_empty() { self.status = "No file is open".into(); return; }
        self.sync_active_file();
        let result = self.workspace.as_ref()
            .ok_or_else(|| std::io::Error::other("workspace is unavailable"))
            .and_then(|workspace| workspace.write_file(Path::new(&self.filename), &self.source));
        match result {
            Ok(()) => {
                self.saved.insert(self.filename.clone(), self.source.clone());
                self.staged.remove(&self.filename);
                self.status = format!("Saved {} to disk", self.filename);
            }
            Err(error) => self.status = format!("Save failed: {error}"),
        }
    }

    fn save_as_file(&mut self) {
        let path = self.save_as_name.trim().to_owned();
        if path.is_empty() { self.status = "Enter a relative path for Save As".into(); return; }
        if path == self.filename { self.save_file(); return; }
        let Some(workspace) = self.workspace.as_ref() else { self.status = "Workspace unavailable".into(); return; };
        let parent = Path::new(&path).parent().unwrap_or_else(|| Path::new(""));
        let result = workspace.create_directories(parent)
            .and_then(|()| workspace.create_file(Path::new(&path), &self.source));
        match result {
            Ok(()) => {
                self.sync_active_file();
                self.files.insert(path.clone(), self.source.clone());
                self.saved.insert(path.clone(), self.source.clone());
                self.filename = path.clone();
                if !self.open_tabs.contains(&path) { self.open_tabs.push(path.clone()); }
                self.selected_path = path.clone();
                self.save_as_name.clear();
                self.refresh_workspace();
                self.status = format!("Saved a copy as {path}");
            }
            Err(error) => self.status = format!("Save As failed: {error}"),
        }
    }

    fn refresh_workspace(&mut self) {
        let active_path = self.filename.clone();
        let active_was_dirty = !active_path.is_empty() && self.is_dirty(&active_path);
        let Some(workspace) = self.workspace.as_ref() else { self.status = "Workspace unavailable".into(); return; };
        let mut disk_files = BTreeMap::new();
        let mut disk_saved = BTreeMap::new();
        let mut disk_directories = BTreeSet::new();
        match collect_workspace_files(workspace, Path::new(""), &mut disk_files, &mut disk_saved, &mut disk_directories, 0) {
            Ok(()) => {
                for (path, contents) in &self.files {
                    if self.is_dirty(path) { disk_files.insert(path.clone(), contents.clone()); }
                }
                self.files = disk_files;
                self.saved = disk_saved;
                self.directories = disk_directories;
                self.open_tabs.retain(|tab| self.files.contains_key(tab));
                if !active_path.is_empty() && !active_was_dirty {
                    if let Some(contents) = self.files.get(&active_path) { self.source = contents.clone(); }
                    else { self.filename.clear(); self.source.clear(); }
                } else if !self.filename.is_empty() && !self.files.contains_key(&self.filename) {
                    self.filename.clear(); self.source.clear();
                }
                self.status = "Explorer refreshed from disk".into();
            }
            Err(error) => self.status = format!("Refresh failed: {error}"),
        }
    }

    fn rename_selected(&mut self) {
        let from = self.selected_path.clone();
        let to = self.rename_to.trim().to_owned();
        if from.is_empty() || to.is_empty() { self.status = "Select an item and enter its new relative path".into(); return; }
        let result = self.workspace.as_ref().ok_or_else(|| std::io::Error::other("workspace unavailable"))
            .and_then(|workspace| workspace.rename(Path::new(&from), Path::new(&to)));
        match result {
            Ok(()) => {
                let old_prefix = format!("{from}/");
                let file_moves: Vec<(String, String)> = self.files.keys()
                    .filter(|key| *key == &from || key.starts_with(&old_prefix))
                    .map(|key| (key.clone(), format!("{to}{}", &key[from.len()..])))
                    .collect();
                for (old, new) in file_moves { if let Some(value) = self.files.remove(&old) { self.files.insert(new, value); } }
                let saved_moves: Vec<(String, String)> = self.saved.keys()
                    .filter(|key| *key == &from || key.starts_with(&old_prefix))
                    .map(|key| (key.clone(), format!("{to}{}", &key[from.len()..])))
                    .collect();
                for (old, new) in saved_moves { if let Some(value) = self.saved.remove(&old) { self.saved.insert(new, value); } }
                for tab in &mut self.open_tabs {
                    if tab == &from || tab.starts_with(&old_prefix) { *tab = format!("{to}{}", &tab[from.len()..]); }
                }
                if self.filename == from || self.filename.starts_with(&old_prefix) { self.filename = format!("{to}{}", &self.filename[from.len()..]); }
                self.selected_path = to.clone(); self.rename_to.clear(); self.refresh_workspace();
                self.status = format!("Renamed {from} to {to}");
            }
            Err(error) => self.status = format!("Rename failed: {error}"),
        }
    }

    fn delete_selected(&mut self) {
        let path = self.selected_path.clone();
        if path.is_empty() { self.status = "Select a file or folder first".into(); return; }
        let result = self.workspace.as_ref().ok_or_else(|| std::io::Error::other("workspace unavailable"))
            .and_then(|workspace| workspace.delete(Path::new(&path)));
        match result {
            Ok(()) => {
                self.files.retain(|key, _| key != &path && !key.starts_with(&(path.clone() + "/")));
                self.saved.retain(|key, _| key != &path && !key.starts_with(&(path.clone() + "/")));
                self.directories.retain(|key| key != &path && !key.starts_with(&(path.clone() + "/")));
                self.open_tabs.retain(|tab| tab != &path && !tab.starts_with(&(path.clone() + "/")));
                if self.filename == path || self.filename.starts_with(&(path.clone() + "/")) {
                    self.filename.clear(); self.source.clear();
                }
                self.selected_path.clear(); self.confirm_delete = false; self.refresh_workspace();
                self.status = format!("Deleted {path} from disk");
            }
            Err(error) => self.status = format!("Delete failed: {error}"),
        }
    }

    fn close_tab(&mut self, path: &str) {
        if self.is_dirty(path) {
            self.status = format!("Save {path} before closing it");
            return;
        }
        self.open_tabs.retain(|tab| tab != path);
        if self.filename == path {
            if let Some(next) = self.open_tabs.last().cloned() {
                self.open_file(&next);
            } else {
                self.filename.clear();
                self.source.clear();
                self.status = "No editor tab open".into();
            }
        }
    }

    fn create_file(&mut self) {
        let path = self.new_file_name.trim().to_owned();
        if path.is_empty() || self.files.contains_key(&path) { self.status = "Enter a new relative file path".into(); return; }
        let Some(workspace) = self.workspace.as_ref() else { self.status = "Workspace unavailable".into(); return; };
        let parent = Path::new(&path).parent().unwrap_or_else(|| Path::new(""));
        let result = workspace.create_directories(parent).and_then(|()| workspace.create_file(Path::new(&path), ""));
        match result {
            Ok(()) => {
                self.files.insert(path.clone(), String::new()); self.saved.insert(path.clone(), String::new());
                self.filename = path.clone(); self.open_tabs.push(path.clone()); self.source.clear();
                self.selected_path = path.clone(); self.new_file_name.clear(); self.side = SideView::Explorer;
                self.status = format!("Created {path} on disk");
            }
            Err(error) => self.status = format!("Create failed: {error}"),
        }
    }

    fn create_folder(&mut self) {
        let path = self.new_folder_name.trim().to_owned();
        if path.is_empty() { self.status = "Enter a relative folder path".into(); return; }
        let result = self.workspace.as_ref().ok_or_else(|| std::io::Error::other("workspace unavailable"))
            .and_then(|workspace| workspace.create_directories(Path::new(&path)));
        match result {
            Ok(()) => { self.new_folder_name.clear(); self.selected_path = path.clone(); self.refresh_workspace(); self.status = format!("Created folder {path}"); }
            Err(error) => self.status = format!("Folder creation failed: {error}"),
        }
    }

    fn replace_all(&mut self) {
        let needle = self.search_query.clone();
        if needle.is_empty() {
            self.status = "Enter text to replace".into();
            return;
        }
        let replacement = self.replace_with.clone();
        let mut count = 0usize;
        for contents in self.files.values_mut() {
            count += contents.matches(&needle).count();
            *contents = contents.replace(&needle, &replacement);
        }
        if let Some(contents) = self.files.get(&self.filename) {
            self.source = contents.clone();
        }
        self.status = format!("Replaced {count} occurrence(s) in memory; save changed files to persist them");
    }

    fn top_bar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            ui.heading("Nodescale Code");
            ui.separator();
            if ui.button("⌘ Commands").clicked() {
                self.show_palette = true;
                self.palette_query.clear();
            }
            if ui.button("Explorer").clicked() { self.side = SideView::Explorer; self.show_sidebar = true; }
            if ui.button("Search").clicked() { self.side = SideView::Search; self.show_sidebar = true; }
            if ui.button("Git").clicked() { self.side = SideView::Git; self.show_sidebar = true; }
            if ui.button("Save").clicked() { self.save_file(); }
            if ui.button("Panel").clicked() { self.show_bottom = !self.show_bottom; }
            if ui.button(if self.light_theme { "Dark" } else { "Light" }).clicked() {
                self.light_theme = !self.light_theme;
                self.status = if self.light_theme { "Light theme".into() } else { "Dark theme".into() };
            }
        });
    }

    fn activity_bar(&mut self, ctx: &egui::Context) {
        if !self.show_sidebar { return; }
        egui::SidePanel::left("activity_bar").exact_width(46.0).show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                for (label, view, hint) in [
                    ("▤", SideView::Explorer, "Explorer"),
                    ("⌕", SideView::Search, "Search"),
                    ("⑂", SideView::Git, "Source Control"),
                    ("▷", SideView::Run, "Run and Debug"),
                    ("▦", SideView::Extensions, "Extensions"),
                    ("✓", SideView::Testing, "Testing"),
                    ("⚙", SideView::Settings, "Settings"),
                ] {
                    if ui.add(egui::Button::new(label).selected(self.side == view).min_size(egui::vec2(36.0, 42.0))).on_hover_text(hint).clicked() {
                        self.side = view;
                    }
                }
            });
        });
    }

    fn side_contents(&mut self, ui: &mut egui::Ui) {
        match self.side {
            SideView::Explorer => {
                ui.strong("EXPLORER");
                ui.small(self.workspace_root.clone());
                ui.horizontal(|ui| {
                    if ui.small_button("↻ Refresh").clicked() { self.refresh_workspace(); }
                    if ui.small_button("＋ File").clicked() { self.new_file_name = "untitled.rs".into(); }
                });
                ui.separator();
                let dirty_files: BTreeMap<String, bool> = self.files.keys()
                    .map(|path| (path.clone(), self.is_dirty(path))).collect();
                let directories = self.directories.clone();
                let files = dirty_files;
                let selected = draw_workspace_tree(ui, "", &directories, &files);
                if let Some(path) = selected {
                    self.selected_path = path.clone();
                    self.rename_to = path.clone();
                    if self.files.contains_key(&path) {
                        self.sync_active_file();
                        self.open_file(&path);
                    }
                }
                ui.separator();
                ui.label("NEW FILE");
                ui.horizontal(|ui| {
                    ui.add(egui::TextEdit::singleline(&mut self.new_file_name).hint_text("src/new_file.rs").desired_width(130.0));
                    if ui.small_button("Create").clicked() { self.create_file(); }
                });
                ui.label("NEW FOLDER");
                ui.horizontal(|ui| {
                    ui.add(egui::TextEdit::singleline(&mut self.new_folder_name).hint_text("src/modules").desired_width(130.0));
                    if ui.small_button("Create").clicked() { self.create_folder(); }
                });
                ui.separator();
                ui.label("RENAME SELECTED");
                ui.add(egui::TextEdit::singleline(&mut self.rename_to).hint_text("new/relative/path").desired_width(f32::INFINITY));
                ui.horizontal(|ui| {
                    if ui.small_button("Rename").clicked() { self.rename_selected(); }
                    if ui.small_button("Delete…").clicked() { self.confirm_delete = true; }
                });
                if self.confirm_delete {
                    ui.group(|ui| {
                        ui.colored_label(egui::Color32::LIGHT_RED, format!("Delete {}?", self.selected_path));
                        ui.horizontal(|ui| {
                            if ui.button("Confirm delete").clicked() { self.delete_selected(); }
                            if ui.button("Cancel").clicked() { self.confirm_delete = false; }
                        });
                    });
                }
            }
            SideView::Search => {
                ui.strong("SEARCH");
                ui.separator();
                ui.add(egui::TextEdit::singleline(&mut self.search_query).hint_text("Search in workspace").desired_width(f32::INFINITY));
                ui.add(egui::TextEdit::singleline(&mut self.replace_with).hint_text("Replace with").desired_width(f32::INFINITY));
                if ui.button("Replace All").clicked() {
                    self.replace_all();
                }
                if !self.search_query.is_empty() {
                    let q = self.search_query.to_lowercase();
                    let results: Vec<(String, usize, String)> = self.files.iter().flat_map(|(path, body)| {
                        body.lines().enumerate().filter_map({
                            let q = q.clone();
                            move |(line, text)| text.to_lowercase().contains(&q).then(|| (path.clone(), line + 1, text.trim().to_owned()))
                        })
                    }).collect();
                    ui.label(format!("{} results", results.len()));
                    for (path, line, text) in results {
                        if ui.selectable_label(false, format!("{path}:{line}  {text}")).clicked() {
                            self.sync_active_file();
                            self.open_file(&path);
                        }
                    }
                } else {
                    ui.small("Type to search files loaded from the workspace.");
                }
            }
            SideView::Git => {
                ui.strong("SOURCE CONTROL");
                ui.separator();
                let changed: Vec<String> = self.files.keys().filter(|p| self.is_dirty(p)).cloned().collect();
                ui.label(format!("CHANGES ({})", changed.len()));
                for path in changed {
                    let mut checked = self.staged.contains(&path);
                    if ui.checkbox(&mut checked, format!("M {path}")).changed() {
                        if checked { self.staged.insert(path.clone()); } else { self.staged.remove(&path); }
                    }
                }
                ui.add(egui::TextEdit::singleline(&mut self.commit_message).hint_text("Commit message").desired_width(f32::INFINITY));
                if ui.button("Commit staged (preview)").clicked() {
                    if self.staged.is_empty() || self.commit_message.trim().is_empty() {
                        self.status = "Stage a file and enter a commit message first".into();
                    } else {
                        self.status = "Git is not connected; no commit was created".into();
                    }
                }
                ui.small("Git operations are not connected to a repository.");
            }
            SideView::Run => {
                ui.strong("RUN AND DEBUG");
                ui.separator();
                if ui.button("▶ Run Without Debugging").clicked() {
                    self.show_bottom = true; self.bottom = BottomView::Output;
                    self.status = "No build runner is connected".into();
                }
                if ui.button("🐞 Start Debugging").clicked() {
                    self.show_bottom = true; self.bottom = BottomView::Debug;
                    self.status = "No debug adapter is connected".into();
                }
                ui.label("BREAKPOINTS");
                ui.small("No breakpoints set.");
                ui.label("CALL STACK");
                ui.small("Debugger not connected.");
            }
            SideView::Extensions => {
                ui.strong("EXTENSIONS");
                ui.separator();
                ui.label("Built-in extension catalog preview");
                for (name, description) in [
                    ("Rust Analyzer", "Rust language support"),
                    ("Python", "Python language support"),
                    ("Prettier", "Code formatting"),
                    ("Markdown", "Markdown editing and preview"),
                ] {
                    ui.group(|ui| {
                        ui.strong(name);
                        ui.small(description);
                        ui.small("Extension host is not connected.");
                    });
                }
            }
            SideView::Testing => {
                ui.strong("TESTING");
                ui.separator();
                if ui.button("▶ Run Tests").clicked() {
                    self.show_bottom = true; self.bottom = BottomView::Output;
                    self.status = "Test discovery is not connected".into();
                }
                ui.small("No test adapter is configured.");
            }
            SideView::Settings => {
                ui.strong("SETTINGS");
                ui.separator();
                ui.checkbox(&mut self.light_theme, "Use light theme");
                ui.label("Editor font size");
                ui.small("More editor settings will be added with persistent preferences.");
            }
        }
    }

    fn sidebar(&mut self, ctx: &egui::Context) {
        if !self.show_sidebar { return; }
        let wide = ctx.screen_rect().width() >= 680.0;
        if wide {
            egui::SidePanel::left("primary_sidebar").default_width(225.0).resizable(true).show(ctx, |ui| {
                self.side_contents(ui);
            });
        }
    }

    fn editor(&mut self, ui: &mut egui::Ui) {
        if ui.available_width() < 680.0 && self.show_sidebar {
            ui.horizontal_wrapped(|ui| {
                for (label, view) in [
                    ("Files", SideView::Explorer), ("Search", SideView::Search), ("Git", SideView::Git),
                    ("Run", SideView::Run), ("Extensions", SideView::Extensions), ("Settings", SideView::Settings),
                ] {
                    if ui.selectable_label(self.side == view, label).clicked() { self.side = view; }
                }
            });
        }
        ui.horizontal_wrapped(|ui| {
            for path in self.open_tabs.clone() {
                let name = path.rsplit('/').next().unwrap_or(&path);
                let label = if self.is_dirty(&path) { format!("{name} ●") } else { name.to_owned() };
                if ui.selectable_label(path == self.filename, label).clicked() {
                    self.sync_active_file();
                    self.open_file(&path);
                }
                if ui.small_button("×").on_hover_text(format!("Close {name}")).clicked() {
                    self.close_tab(&path);
                }
            }
            if ui.small_button("＋").on_hover_text("New file").clicked() {
                self.side = SideView::Explorer;
                self.show_sidebar = true;
            }
        });
        ui.horizontal(|ui| {
            ui.add(egui::TextEdit::singleline(&mut self.save_as_name)
                .hint_text("Save As: relative/path.ext").desired_width(210.0));
            if ui.small_button("Save As").clicked() { self.save_as_file(); }
        });
        ui.separator();
        ui.horizontal(|ui| {
            for part in self.filename.split('/') {
                ui.small(part);
                ui.small("›");
            }
        });
        ui.separator();

        let language = self.filename.rsplit('.').next().unwrap_or("txt").to_ascii_lowercase();
        let mut layouter = move |ui: &egui::Ui, text: &str, wrap_width: f32| {
            let mut job = syntax_job(text, &language);
            job.wrap.max_width = wrap_width;
            ui.fonts(|fonts| fonts.layout_job(job))
        };
        let edit = egui::TextEdit::multiline(&mut self.source)
            .font(egui::TextStyle::Monospace)
            .desired_width(f32::INFINITY)
            .desired_rows(24)
            .code_editor()
            .layouter(&mut layouter);
        let editor_height = (ui.available_height() - 26.0).max(100.0);
        let line_count = self.source.lines().count().max(1);
        let mut editor_changed = false;
        egui::ScrollArea::vertical().max_height(editor_height).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    for line in 1..=line_count {
                        ui.add_sized(
                            [34.0, 18.0],
                            egui::Label::new(
                                egui::RichText::new(format!("{line:>4}"))
                                    .monospace()
                                    .color(egui::Color32::from_gray(120)),
                            ),
                        );
                    }
                });
                let content_height = (line_count as f32 * 18.0).max(editor_height);
                editor_changed = ui.add_sized(
                    [ui.available_width().max(200.0), content_height],
                    edit.desired_rows(line_count),
                ).changed();
            });
        });
        if editor_changed {
            self.files.insert(self.filename.clone(), self.source.clone());
            self.status = "Modified".into();
        }
        let line_count = self.source.lines().count().max(1);
        ui.horizontal(|ui| {
            ui.small(format!("{line_count} lines"));
            ui.separator();
            ui.small("UTF-8");
            ui.separator();
            ui.small("LF");
            ui.separator();
            ui.small("Spaces: 4");
        });
    }

    fn bottom_panel(&mut self, ctx: &egui::Context) {
        if !self.show_bottom { return; }
        egui::TopBottomPanel::bottom("bottom_panel").resizable(true).default_height(145.0).show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                for (label, view) in [
                    ("PROBLEMS", BottomView::Problems), ("OUTPUT", BottomView::Output),
                    ("TERMINAL", BottomView::Terminal), ("DEBUG CONSOLE", BottomView::Debug),
                ] {
                    if ui.selectable_label(self.bottom == view, label).clicked() { self.bottom = view; }
                }
                if ui.button("×").on_hover_text("Hide panel").clicked() { self.show_bottom = false; }
            });
            ui.separator();
            match self.bottom {
                BottomView::Problems => { ui.label("No diagnostics. Connect a language server to report compiler errors."); }
                BottomView::Output => { ui.label(&self.status); ui.small("Build and test output will appear here when task runners are connected."); }
                BottomView::Debug => { ui.label("Debug adapter is not connected."); }
                BottomView::Terminal => {
                    egui::ScrollArea::vertical().max_height(76.0).show(ui, |ui| {
                        for line in &self.terminal_lines { ui.monospace(line); }
                    });
                    ui.horizontal(|ui| {
                        ui.label("$");
                        let response = ui.add(egui::TextEdit::singleline(&mut self.terminal_input).hint_text("Terminal backend is not connected").desired_width(f32::INFINITY));
                        if response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                            let command = self.terminal_input.trim().to_owned();
                            if !command.is_empty() {
                                self.terminal_lines.push(format!("$ {command}"));
                                self.terminal_lines.push("Shell backend is not connected; command was not executed.".into());
                            }
                            self.terminal_input.clear();
                        }
                    });
                }
            }
        });
    }

    fn palette(&mut self, ctx: &egui::Context) {
        if !self.show_palette { return; }
        egui::Window::new("Command Palette").collapsible(false).resizable(false)
            .anchor(egui::Align2::CENTER_TOP, [0.0, 56.0]).show(ctx, |ui| {
                ui.add(egui::TextEdit::singleline(&mut self.palette_query).hint_text("Type a command...").desired_width(420.0));
                let q = self.palette_query.to_lowercase();
                let commands = [
                    ("File: Save", 0), ("File: New Text File", 1), ("View: Explorer", 2),
                    ("View: Search", 3), ("View: Source Control", 4), ("View: Toggle Panel", 5),
                    ("View: Run and Debug", 6), ("Preferences: Settings", 7),
                ];
                for (label, action) in commands {
                    if label.to_lowercase().contains(&q) && ui.button(label).clicked() {
                        match action {
                            0 => self.save_file(),
                            1 => { self.new_file_name = "untitled.rs".into(); self.create_file(); },
                            2 => self.side = SideView::Explorer,
                            3 => self.side = SideView::Search,
                            4 => self.side = SideView::Git,
                            5 => self.show_bottom = !self.show_bottom,
                            6 => self.side = SideView::Run,
                            _ => self.side = SideView::Settings,
                        }
                        self.show_sidebar = true;
                        self.show_palette = false;
                    }
                }
                if ui.button("Close").clicked() { self.show_palette = false; }
            });
    }
}


fn syntax_job(source: &str, language: &str) -> egui::text::LayoutJob {
    use egui::{Color32, FontId, TextFormat};
    let mut job = egui::text::LayoutJob::default();
    let base = Color32::from_rgb(212, 212, 212);
    let keyword = Color32::from_rgb(86, 156, 214);
    let string = Color32::from_rgb(206, 145, 120);
    let comment = Color32::from_rgb(106, 153, 85);
    let function = Color32::from_rgb(220, 220, 170);
    let number = Color32::from_rgb(181, 206, 168);
    let ty = Color32::from_rgb(78, 201, 176);
    let fmt = |color| TextFormat { font_id: FontId::monospace(14.0), color, ..Default::default() };
    let keywords: &[&str] = match language {
        "rs" => &["fn","let","mut","pub","use","mod","impl","struct","enum","trait","return","if","else","match","for","while","loop","in","as","const","static","async","await","move","where","crate","self","super","true","false"],
        "py" => &["def","class","import","from","as","return","if","elif","else","for","while","in","try","except","finally","with","lambda","pass","break","continue","async","await","yield","self","True","False","None","and","or","not","is"],
        "js" | "jsx" | "ts" | "tsx" => &["const","let","var","function","return","if","else","for","while","do","switch","case","break","continue","import","from","export","default","async","await","new","class","extends","this","try","catch","throw","typeof","interface","type","enum","implements","public","private","static","true","false","null","undefined"],
        "java" | "c" | "h" | "cpp" | "hpp" => &["public","private","protected","class","static","void","int","long","float","double","char","bool","return","if","else","for","while","do","switch","case","break","continue","include","define","namespace","using","new","this","const","true","false","null"],
        "json" => &["true","false","null"],
        _ => &["if","else","for","while","return","function","class","const","let","var","true","false","null"],
    };
    let mut i = 0;
    while i < source.len() {
        let rest = &source[i..];
        let hash_comments = matches!(language, "py" | "toml" | "yaml" | "yml" | "sh" | "bash");
        if rest.starts_with("//") || (hash_comments && rest.starts_with('#')) {
            let end = rest.find('\n').map_or(rest.len(), |index| index + 1);
            job.append(&rest[..end], 0.0, fmt(comment));
            i += end;
            continue;
        }
        let ch = rest.chars().next().expect("non-empty source tail");
        if matches!(language, "html" | "htm" | "xml") && ch == '<' {
            let end = rest.find('>').map_or(rest.len(), |index| index + 1);
            job.append(&rest[..end], 0.0, fmt(keyword));
            i += end;
            continue;
        }
        if language == "md" && (i == 0 || source[..i].ends_with('\n')) && rest.starts_with('#') {
            let end = rest.find('\n').unwrap_or(rest.len());
            job.append(&rest[..end], 0.0, fmt(keyword));
            i += end;
            continue;
        }
        if ch == '"' || ch == '\'' {
            let quote = ch;
            let mut end = ch.len_utf8();
            let mut escaped = false;
            let mut closed = false;
            for c in rest[ch.len_utf8()..].chars() {
                end += c.len_utf8();
                if c == quote && !escaped { closed = true; break; }
                escaped = c == '\\' && !escaped;
            }
            // A Rust lifetime such as 'static is not a character literal.
            if quote == '\'' && !closed {
                job.append(&rest[..ch.len_utf8()], 0.0, fmt(base));
                i += ch.len_utf8();
            } else {
                job.append(&rest[..end], 0.0, fmt(string));
                i += end;
            }
        } else if ch.is_ascii_alphabetic() || ch == '_' {
            let end = rest.char_indices().take_while(|(_, c)| c.is_ascii_alphanumeric() || *c == '_').map(|(n,c)| n+c.len_utf8()).last().unwrap_or(ch.len_utf8());
            let token = &rest[..end];
            let color = if keywords.contains(&token) { keyword } else if token.chars().next().is_some_and(char::is_uppercase) { ty } else if rest[end..].trim_start().starts_with('(') { function } else { base };
            job.append(token, 0.0, fmt(color));
            i += end;
        } else if ch.is_ascii_digit() {
            let end = rest.char_indices().take_while(|(_, c)| c.is_ascii_alphanumeric() || *c == '_' || *c == '.').map(|(n,c)| n+c.len_utf8()).last().unwrap_or(ch.len_utf8());
            job.append(&rest[..end], 0.0, fmt(number));
            i += end;
        } else {
            let end = ch.len_utf8();
            job.append(&rest[..end], 0.0, fmt(base));
            i += end;
        }
    }
    job
}

impl eframe::App for NodescaleCode {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let mut visuals = if self.light_theme { egui::Visuals::light() } else { egui::Visuals::dark() };
        if !self.light_theme {
            visuals.panel_fill = egui::Color32::from_rgb(37, 37, 38);
            visuals.window_fill = egui::Color32::from_rgb(37, 37, 38);
            visuals.extreme_bg_color = egui::Color32::from_rgb(30, 30, 30);
            visuals.faint_bg_color = egui::Color32::from_rgb(45, 45, 48);
            visuals.code_bg_color = egui::Color32::from_rgb(30, 30, 30);
            visuals.override_text_color = Some(egui::Color32::from_rgb(212, 212, 212));
            visuals.selection.bg_fill = egui::Color32::from_rgb(38, 79, 120);
            visuals.widgets.inactive.bg_fill = egui::Color32::from_rgb(55, 55, 60);
            visuals.widgets.hovered.bg_fill = egui::Color32::from_rgb(70, 70, 76);
            visuals.widgets.active.bg_fill = egui::Color32::from_rgb(0, 122, 204);
        }
        ctx.set_visuals(visuals);
        if ctx.input(|input| input.modifiers.command && input.key_pressed(egui::Key::P)) {
            self.show_palette = true;
            self.palette_query.clear();
        }
        if ctx.input(|input| input.modifiers.command && input.key_pressed(egui::Key::S)) {
            self.save_file();
        }
        if ctx.input(|input| input.modifiers.command && input.key_pressed(egui::Key::F)) {
            self.side = SideView::Search;
            self.show_sidebar = true;
        }
        if ctx.input(|input| input.modifiers.command && input.key_pressed(egui::Key::N)) {
            self.new_file_name = "untitled.rs".into();
            self.create_file();
        }
        if ctx.input(|input| input.modifiers.command && input.key_pressed(egui::Key::W)) {
            let active = self.filename.clone();
            self.close_tab(&active);
        }
        if ctx.input(|input| input.key_pressed(egui::Key::Escape)) {
            self.show_palette = false;
        }
        egui::TopBottomPanel::top("title_bar").show(ctx, |ui| self.top_bar(ui));
        self.activity_bar(ctx);
        self.sidebar(ctx);
        self.bottom_panel(ctx);
        egui::TopBottomPanel::bottom("status_bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label("⎇ main");
                ui.separator();
                ui.label(&self.status);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(if self.is_dirty(&self.filename) { "● Unsaved" } else { "Ready" });
                    ui.separator();
                    ui.label("Rust · UTF-8 · LF");
                });
            });
        });
        egui::CentralPanel::default().show(ctx, |ui| self.editor(ui));
        self.palette(ctx);
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn syntax_layout_preserves_source_text_and_unicode() {
        let source = "fn नमस्ते() { // comment\n    println!(\"hello 🙂\");\n}\n";
        let job = syntax_job(source, "rs");
        assert_eq!(job.text, source);
    }

    #[test]
    fn python_syntax_layout_preserves_source_text() {
        let source = "def greet(name):\n    # comment\n    print('hello')\n";
        let job = syntax_job(source, "py");
        assert_eq!(job.text, source);
        assert!(job.sections.iter().any(|section| section.format.color == egui::Color32::from_rgb(86, 156, 214)));
    }

    #[test]
    fn save_marks_active_document_clean() {
        let mut app = NodescaleCode::default();
        app.source.push_str("// changed\n");
        app.sync_active_file();
        assert!(app.is_dirty("src/main.rs"));
        app.save_file();
        assert!(!app.is_dirty("src/main.rs"));
        assert_eq!(app.workspace.as_ref().unwrap().read_file(Path::new("src/main.rs")).unwrap(), app.source);
    }

    #[test]
    fn creating_a_document_adds_it_to_the_explorer_model() {
        let mut app = NodescaleCode {
            new_file_name: "src/new_module.rs".into(),
            ..NodescaleCode::default()
        };
        app.create_file();
        assert!(app.files.contains_key("src/new_module.rs"));
        assert_eq!(app.filename, "src/new_module.rs");
        assert!(!app.is_dirty("src/new_module.rs"));
        assert_eq!(app.workspace.as_ref().unwrap().read_file(Path::new("src/new_module.rs")).unwrap(), "");
    }
    
    #[test]
    fn save_as_creates_a_second_persistent_file_and_opens_it() {
        let mut app = NodescaleCode {
            save_as_name: "src/copy.rs".into(),
            ..NodescaleCode::default()
        };
        app.source.push_str("// saved copy\n");
        app.save_as_file();
        assert_eq!(app.filename, "src/copy.rs");
        assert_eq!(app.workspace.as_ref().unwrap().read_file(Path::new("src/copy.rs")).unwrap(), app.source);
        assert!(!app.is_dirty("src/copy.rs"));
    }

    #[test]
    fn explorer_tree_groups_nested_entries_by_parent() {
        assert_eq!(path_parent_key("src/main.rs"), "src");
        assert_eq!(path_parent_key("src/nested/lib.rs"), "src/nested");
        assert_eq!(path_parent_key("Cargo.toml"), "");
    }

    #[test]
    fn creating_a_folder_persists_it_and_refresh_lists_it() {
        let mut app = NodescaleCode { new_folder_name: "src/new/nested".into(), ..NodescaleCode::default() };
        app.create_folder();
        assert!(app.directories.contains("src/new"));
        assert!(app.directories.contains("src/new/nested"));
        assert!(app.workspace.as_ref().unwrap().root().join("src/new/nested").is_dir());
    }

    #[test]
    fn rename_and_delete_selected_files_change_the_filesystem() {
        let mut app = NodescaleCode {
            selected_path: "src/main.rs".into(),
            rename_to: "src/renamed.rs".into(),
            ..NodescaleCode::default()
        };
        app.rename_selected();
        assert!(app.workspace.as_ref().unwrap().read_file(Path::new("src/renamed.rs")).is_ok());
        app.selected_path = "src/renamed.rs".into();
        app.delete_selected();
        assert!(app.workspace.as_ref().unwrap().read_file(Path::new("src/renamed.rs")).is_err());
    }

    #[test]
    fn switching_tabs_preserves_each_open_document() {
        let mut app = NodescaleCode::default();
        app.source.push_str("// local edit\n");
        app.sync_active_file();
        app.open_file("src/lib.rs");
        assert!(app.source.contains("Hello from Nodescale Code"));
        app.open_file("src/main.rs");
        assert!(app.source.contains("// local edit"));
        assert_eq!(app.open_tabs.len(), 2);
    }

    #[test]
    fn replace_all_updates_open_workspace_documents() {
        let mut app = NodescaleCode {
            search_query: "Nodescale Code".into(),
            replace_with: "Nodescale Editor".into(),
            ..NodescaleCode::default()
        };
        app.replace_all();
        assert!(app.source.contains("Nodescale Editor"));
        assert!(!app.source.contains("Nodescale Code"));
    }

    #[test]
    fn dirty_tab_is_not_closed_until_saved() {
        let mut app = NodescaleCode::default();
        app.source.push_str("// unsaved\n");
        app.sync_active_file();
        app.close_tab("src/main.rs");
        assert_eq!(app.open_tabs.len(), 1);
        assert!(app.is_dirty("src/main.rs"));
        app.save_file();
        app.close_tab("src/main.rs");
        assert!(app.open_tabs.is_empty());
    }
}
