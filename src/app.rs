use crate::import_tree::{ImportNode, ImportTree};

/// We derive Deserialize/Serialize so we can persist app state on shutdown.
#[derive(serde::Deserialize, serde::Serialize)]
#[serde(default)] // if we add new fields, give them default values when deserializing old state
pub struct TemplateApp {
    /// Path to the python import summary the user wants to inspect.
    import_file_path: String,
    #[serde(skip)]
    import_error: Option<String>,
    #[serde(skip)]
    parsed_tree: Option<ImportTree>,
}

impl Default for TemplateApp {
    fn default() -> Self {
        Self {
            import_file_path: String::new(),
            import_error: None,
            parsed_tree: None,
        }
    }
}

impl TemplateApp {
    /// Called once before the first frame.
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        // This is also where you can customize the look and feel of egui using
        // `cc.egui_ctx.set_visuals` and `cc.egui_ctx.set_fonts`.

        // Load previous app state (if any).
        // Note that you must enable the `persistence` feature for this to work.
        if let Some(storage) = cc.storage {
            eframe::get_value(storage, eframe::APP_KEY).unwrap_or_default()
        } else {
            Default::default()
        }
    }
}

impl eframe::App for TemplateApp {
    /// Called by the framework to save state before shutdown.
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        eframe::set_value(storage, eframe::APP_KEY, self);
    }

    /// Called each time the UI needs repainting, which may be many times per second.
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Put your widgets into a `SidePanel`, `TopBottomPanel`, `CentralPanel`, `Window` or `Area`.
        // For inspiration and more examples, go to https://emilk.github.io/egui

        egui::TopBottomPanel::top("top_panel").show(ctx, |ui| {
            // The top panel is often a good place for a menu bar:

            egui::MenuBar::new().ui(ui, |ui| {
                // NOTE: no File->Quit on web pages!
                let is_web = cfg!(target_arch = "wasm32");
                if !is_web {
                    ui.menu_button("File", |ui| {
                        if ui.button("Quit").clicked() {
                            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                        }
                    });
                    ui.add_space(16.0);
                }

                egui::widgets::global_theme_preference_buttons(ui);
            });
        });

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Python Import Insights");
            ui.label(
                "This tool helps explore Python import data we generate during analysis. \
                 Enter the path to an import summary file and load it to inspect the contents.",
            );
            ui.separator();

            ui.label("Import file path");
            ui.horizontal(|ui| {
                let response = ui.text_edit_singleline(&mut self.import_file_path);
                let activate_load =
                    response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));

                if ui.button("Load imports").clicked() || activate_load {
                    self.load_import_file();
                    // Prevent double triggering on Enter when the text edit regains focus.
                    response.request_focus();
                }

                #[cfg(not(target_arch = "wasm32"))]
                {
                    if ui.button("Browse...").clicked() {
                        if let Some(path) = rfd::FileDialog::new()
                            .set_title("Select import summary file")
                            .pick_file()
                        {
                            self.import_file_path = path.display().to_string();
                            self.load_import_file_from_path(&path);
                            response.request_focus();
                        }
                    }
                }
            });

            if let Some(err) = &self.import_error {
                ui.colored_label(egui::Color32::LIGHT_RED, err);
            }

            if self.import_error.is_none() {
                if let Some(tree) = &self.parsed_tree {
                    let total_entries = tree.total_nodes();
                    let root_count = tree.roots.len();
                    ui.colored_label(
                        egui::Color32::LIGHT_GREEN,
                        format!(
                            "Parsed {total_entries} import entries across {root_count} root modules."
                        ),
                    );

                    if tree.is_empty() {
                        ui.label("No import timing entries were found in the report.");
                    } else {
                        ui.separator();
                        ui.label("Import hierarchy");
                        egui::ScrollArea::vertical()
                            .id_salt("import_tree_hierarchy")
                            .max_height(240.0)
                            .show(ui, |ui| {
                                for node in &tree.roots {
                                    render_import_tree_node(ui, node);
                                }
                            });
                    }
                }
            }

            ui.separator();

            ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                powered_by_egui_and_eframe(ui);
                egui::warn_if_debug_build(ui);
            });
        });
    }
}

impl TemplateApp {
    #[cfg(not(target_arch = "wasm32"))]
    fn load_import_file(&mut self) {
        let path = self.import_file_path.trim().to_owned();
        if path.is_empty() {
            self.import_error = Some("Please enter a file path.".to_owned());
            self.parsed_tree = None;
            return;
        }

        self.load_import_file_from_path(std::path::Path::new(&path));
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn load_import_file_from_path(&mut self, path: &std::path::Path) {
        use std::fs;

        match fs::read_to_string(path) {
            Ok(contents) => {
                let parse_result = contents.parse::<ImportTree>();
                match parse_result {
                    Ok(tree) => {
                        self.import_error = None;
                        self.parsed_tree = Some(tree);
                    }
                    Err(err) => {
                        self.import_error = Some(format!("Parse error: {err}"));
                        self.parsed_tree = None;
                    }
                }
            }
            Err(err) => {
                self.import_error = Some(format!("Failed to read file {}: {err}", path.display()));
                self.parsed_tree = None;
            }
        }
    }

    #[cfg(target_arch = "wasm32")]
    fn load_import_file(&mut self) {
        self.import_error = Some(
            "Reading local files is not supported in the web build. Use the desktop app instead."
                .to_owned(),
        );
        self.parsed_tree = None;
    }
}

fn powered_by_egui_and_eframe(ui: &mut egui::Ui) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        ui.label("Powered by ");
        ui.hyperlink_to("egui", "https://github.com/emilk/egui");
        ui.label(" and ");
        ui.hyperlink_to(
            "eframe",
            "https://github.com/emilk/egui/tree/master/crates/eframe",
        );
        ui.label(".");
    });
}

fn render_import_tree_node(ui: &mut egui::Ui, node: &ImportNode) {
    let label = format!(
        "{} (self: {} us, cumulative: {} us)",
        node.name, node.self_time_us, node.cumulative_time_us
    );

    if node.children.is_empty() {
        ui.label(label);
    } else {
        let id = (
            node.name.as_str(),
            node.self_time_us,
            node.cumulative_time_us,
            node.children.len(),
        );
        ui.push_id(id, |ui| {
            egui::CollapsingHeader::new(label)
                .default_open(false)
                .show(ui, |ui| {
                    for child in &node.children {
                        render_import_tree_node(ui, child);
                    }
                });
        });
    }
}
