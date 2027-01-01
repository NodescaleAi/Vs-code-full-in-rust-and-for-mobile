use eframe::egui;

#[derive(Clone, Copy, PartialEq, Eq)]
enum SideView { Explorer, Search, Git, Run, Extensions, Testing }

#[derive(Clone, Copy, PartialEq, Eq)]
enum BottomView { Problems, Output, Terminal, Debug }

pub struct NodescaleCode {
    source: String,
    filename: String,
    side: SideView,
    bottom: BottomView,
    show_sidebar: bool,
    show_bottom: bool,
    show_palette: bool,
    palette_query: String,
    status: String,
    terminal_input: String,
    terminal_lines: Vec<String>,
    dirty: bool,
}

impl Default for NodescaleCode {
    fn default() -> Self {
        Self {
            source: "fn main() {\n    println!(\"Welcome to Nodescale Code\");\n}\n".into(),
            filename: "main.rs".into(),
            side: SideView::Explorer,
            bottom: BottomView::Terminal,
            show_sidebar: true,
            show_bottom: true,
            show_palette: false,
            palette_query: String::new(),
            status: "Rust · UTF-8 · LF".into(),
            terminal_input: String::new(),
            terminal_lines: vec![
                "Nodescale Code Rust workbench".into(),
                "Terminal backend is not connected yet.".into(),
            ],
            dirty: false,
        }
    }
}

impl NodescaleCode {
    fn top_bar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            ui.heading("Nodescale Code");
            ui.separator();
            if ui.button("⌘ Command Palette").clicked() {
                self.show_palette = true;
            }
            if ui.button("Explorer").clicked() {
                self.side = SideView::Explorer;
                self.show_sidebar = true;
            }
            if ui.button("Search").clicked() {
                self.side = SideView::Search;
                self.show_sidebar = true;
            }
            if ui.button("Git").clicked() {
                self.side = SideView::Git;
                self.show_sidebar = true;
            }
            if ui.button("Panel").clicked() {
                self.show_bottom = !self.show_bottom;
            }
            if ui.button("Sidebar").clicked() {
                self.show_sidebar = !self.show_sidebar;
            }
        });
    }

    fn sidebar(&mut self, ctx: &egui::Context) {
        if !self.show_sidebar {
            return;
        }

        egui::SidePanel::left("activity_bar")
            .exact_width(48.0)
            .show(ctx, |ui| {
                ui.vertical_centered(|ui| {
                    for (label, view) in [
                        ("▤", SideView::Explorer),
                        ("⌕", SideView::Search),
                        ("⑂", SideView::Git),
                        ("▷", SideView::Run),
                        ("▦", SideView::Extensions),
                        ("✓", SideView::Testing),
                    ] {
                        if ui.selectable_label(self.side == view, label).clicked() {
                            self.side = view;
                        }
                    }
                });
            });

        // Keep the editor usable on narrow Android screens.
        if ctx.screen_rect().width() >= 700.0 {
            egui::SidePanel::left("primary_sidebar")
                .default_width(205.0)
                .show(ctx, |ui| {
                    ui.strong(match self.side {
                        SideView::Explorer => "EXPLORER",
                        SideView::Search => "SEARCH",
                        SideView::Git => "SOURCE CONTROL",
                        SideView::Run => "RUN AND DEBUG",
                        SideView::Extensions => "EXTENSIONS",
                        SideView::Testing => "TESTING",
                    });
                    ui.separator();

                    match self.side {
                        SideView::Explorer => {
                            ui.collapsing("NODESCALE CODE", |ui| {
                                ui.collapsing("src", |ui| {
                                    if ui
                                        .selectable_label(self.filename == "main.rs", "main.rs")
                                        .clicked()
                                    {
                                        self.filename = "main.rs".into();
                                    }
                                });
                                ui.label("Cargo.toml");
                                ui.label("README.md");
                            });
                            ui.collapsing("OUTLINE", |ui| {
                                ui.label("main");
                            });
                        }
                        SideView::Search => {
                            ui.label("Find in files");
                            ui.label("Workspace search is not connected yet.");
                        }
                        SideView::Git => {
                            ui.label("Changes");
                            ui.label(if self.dirty {
                                "M  main.rs"
                            } else {
                                "No changes detected"
                            });
                        }
                        SideView::Run => {
                            ui.label("Run and Debug");
                            if ui.button("Start Debugging").clicked() {
                                self.status = "Debug adapter is not connected".into();
                            }
                        }
                        SideView::Extensions => {
                            ui.label("Extension gallery is not connected yet.");
                        }
                        SideView::Testing => {
                            ui.label("Test discovery is not connected yet.");
                        }
                    }
                });
        }
    }

    fn editor(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            let tab = format!(
                "{}{} ×",
                self.filename,
                if self.dirty { " ●" } else { "" }
            );
            let _ = ui.selectable_label(true, tab);
            if ui.button("Save").clicked() {
                self.status = "Save service is not connected yet".into();
            }
        });
        ui.separator();
        ui.horizontal(|ui| {
            ui.small("src");
            ui.small("›");
            ui.small(&self.filename);
        });
        ui.separator();

        let edit = egui::TextEdit::multiline(&mut self.source)
            .font(egui::TextStyle::Monospace)
            .desired_width(f32::INFINITY)
            .desired_rows(24)
            .lock_focus(true);
        let editor_height = (ui.available_height() - 34.0).max(100.0);
        if ui
            .add_sized([ui.available_width(), editor_height], edit)
            .changed()
        {
            self.dirty = true;
        }

        ui.horizontal_wrapped(|ui| {
            for key in ["TAB", "CTRL", "SHIFT", "ALT", "{ }", "( )", "[ ]", "=>", "::", "->", "=", ";"] {
                if ui.small_button(key).clicked() {
                    self.status = format!("Key helper: {key}");
                }
            }
        });
    }

    fn bottom_panel(&mut self, ctx: &egui::Context) {
        if !self.show_bottom {
            return;
        }

        egui::TopBottomPanel::bottom("bottom_panel")
            .resizable(true)
            .default_height(150.0)
            .show(ctx, |ui| {
                ui.horizontal_wrapped(|ui| {
                    for (label, view) in [
                        ("PROBLEMS", BottomView::Problems),
                        ("OUTPUT", BottomView::Output),
                        ("TERMINAL", BottomView::Terminal),
                        ("DEBUG CONSOLE", BottomView::Debug),
                    ] {
                        if ui.selectable_label(self.bottom == view, label).clicked() {
                            self.bottom = view;
                        }
                    }
                });
                ui.separator();

                match self.bottom {
                    BottomView::Problems => {
                        ui.label("Diagnostics appear here when language servers are connected.");
                    }
                    BottomView::Output => {
                        ui.label("Application output");
                    }
                    BottomView::Debug => {
                        ui.label("Debug adapter is not connected.");
                    }
                    BottomView::Terminal => {
                        egui::ScrollArea::vertical()
                            .max_height(75.0)
                            .show(ui, |ui| {
                                for line in &self.terminal_lines {
                                    ui.monospace(line);
                                }
                            });
                        ui.horizontal(|ui| {
                            ui.label("$");
                            let response = ui.text_edit_singleline(&mut self.terminal_input);
                            if response.lost_focus()
                                && ui.input(|input| input.key_pressed(egui::Key::Enter))
                            {
                                self.terminal_lines
                                    .push(format!("> {}", self.terminal_input));
                                self.terminal_input.clear();
                            }
                        });
                    }
                }
            });
    }

    fn palette(&mut self, ctx: &egui::Context) {
        if !self.show_palette {
            return;
        }

        egui::Window::new("Command Palette")
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_TOP, [0.0, 70.0])
            .show(ctx, |ui| {
                ui.text_edit_singleline(&mut self.palette_query);
                for command in [
                    "File: New Text File",
                    "File: Save",
                    "View: Toggle Explorer",
                    "View: Toggle Panel",
                    "Go to File",
                    "Preferences: Settings",
                ] {
                    if command
                        .to_lowercase()
                        .contains(&self.palette_query.to_lowercase())
                        && ui.button(command).clicked()
                    {
                        match command {
                            "View: Toggle Explorer" => {
                                self.show_sidebar = !self.show_sidebar;
                            }
                            "View: Toggle Panel" => {
                                self.show_bottom = !self.show_bottom;
                            }
                            "File: Save" => {
                                self.status = "Save service is not connected yet".into();
                            }
                            "File: New Text File" => {
                                self.filename = "untitled.rs".into();
                                self.source.clear();
                                self.dirty = true;
                            }
                            _ => {
                                self.status = format!("Selected {command}");
                            }
                        }
                        self.show_palette = false;
                    }
                }
                if ui.button("Close").clicked() {
                    self.show_palette = false;
                }
            });
    }
}

impl eframe::App for NodescaleCode {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if ctx.input(|input| {
            input.modifiers.command && input.key_pressed(egui::Key::P)
        }) {
            self.show_palette = true;
        }

        egui::TopBottomPanel::top("title_bar").show(ctx, |ui| {
            self.top_bar(ui);
        });
        self.sidebar(ctx);
        self.bottom_panel(ctx);
        egui::TopBottomPanel::bottom("status_bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label("main");
                ui.separator();
                ui.label(&self.status);
                ui.with_layout(
                    egui::Layout::right_to_left(egui::Align::Center),
                    |ui| {
                        ui.label(if self.dirty { "Unsaved" } else { "Ready" });
                    },
                );
            });
        });
        // CentralPanel must be added after the other docked panels.
        egui::CentralPanel::default().show(ctx, |ui| {
            self.editor(ui);
        });
        self.palette(ctx);
    }
}
