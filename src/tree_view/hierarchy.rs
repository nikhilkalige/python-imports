use super::format_micros;
use crate::import_tree::{ImportNode, ImportTree};
use egui::Align;

pub fn show_hierarchy(ui: &mut egui::Ui, tree: &ImportTree) {
    let available = ui.available_size();
    ui.allocate_ui_with_layout(available, egui::Layout::top_down(Align::LEFT), |ui| {
        ui.set_min_size(available);
        egui::ScrollArea::vertical()
            .id_salt("import_tree_hierarchy")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                for node in &tree.roots {
                    render_node(ui, node);
                }
            });
    });
}

fn render_node(ui: &mut egui::Ui, node: &ImportNode) {
    let label = format!(
        "{} (self: {}, cumulative: {})",
        node.name,
        format_micros(node.self_time_us),
        format_micros(node.cumulative_time_us),
    );

    if node.children.is_empty() {
        ui.label(label);
    } else {
        let id = (node.name.as_str(), node.children.len());
        ui.push_id(id, |ui| {
            egui::CollapsingHeader::new(label)
                .default_open(false)
                .show(ui, |ui| {
                    for child in &node.children {
                        render_node(ui, child);
                    }
                });
        });
    }
}
