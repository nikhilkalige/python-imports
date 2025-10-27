use super::format_micros;
use crate::import_tree::{ImportNode, ImportTree};

pub fn show_hierarchy(ui: &mut egui::Ui, tree: &ImportTree) {
    egui::ScrollArea::vertical()
        .id_salt("import_tree_hierarchy")
        .max_height(360.0)
        .show(ui, |ui| {
            for node in &tree.roots {
                render_node(ui, node);
            }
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
