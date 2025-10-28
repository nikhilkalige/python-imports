use crate::import_tree::ImportTree;
use egui::Ui;

pub mod hierarchy;
pub mod treemap;

#[derive(Copy, Clone, PartialEq, Eq)]
pub enum ViewMode {
    Treemap,
    Hierarchy,
}

impl Default for ViewMode {
    fn default() -> Self {
        ViewMode::Treemap
    }
}

pub fn view_selector(ui: &mut Ui, view_mode: &mut ViewMode) {
    ui.horizontal(|ui| {
        ui.label("View:");
        ui.selectable_value(view_mode, ViewMode::Treemap, "Treemap");
        ui.selectable_value(view_mode, ViewMode::Hierarchy, "Hierarchy");
    });
}

pub fn show(ui: &mut Ui, tree: &ImportTree, view_mode: ViewMode) {
    match view_mode {
        ViewMode::Treemap => treemap::show_treemap(ui, tree),
        ViewMode::Hierarchy => hierarchy::show_hierarchy(ui, tree),
    }
}

pub(crate) fn format_micros(us: u64) -> String {
    if us >= 1_000_000 {
        format!("{:.2}s", us as f64 / 1_000_000.0)
    } else if us >= 1_000 {
        format!("{:.2}ms", us as f64 / 1_000.0)
    } else {
        format!("{us}us")
    }
}

pub(crate) fn percentage(value: f64, total: f64) -> f64 {
    if total <= f64::EPSILON {
        0.0
    } else {
        (value / total) * 100.0
    }
}
