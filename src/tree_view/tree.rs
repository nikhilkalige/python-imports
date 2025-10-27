use super::{format_micros, percentage};
use crate::import_tree::{ImportNode, ImportTree};
use egui::{self, Align2, Color32, Stroke, StrokeKind, Tooltip};
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use treemap::{Mappable, Rect as TreemapRect, TreemapLayout};

pub fn show_treemap(ui: &mut egui::Ui, tree: &ImportTree) {
    let total_weight: f64 = tree
        .roots
        .iter()
        .map(|node| node.cumulative_time_us as f64)
        .filter(|weight| *weight > 0.0)
        .sum();

    if total_weight <= 0.0 {
        ui.label("Treemap unavailable: all cumulative timings were zero.");
        return;
    }

    let available_width = ui.available_width().max(200.0);
    let height = (available_width * 0.6).clamp(200.0, 420.0);
    let desired_size = egui::vec2(available_width, height);

    let (response, painter) = ui.allocate_painter(desired_size, egui::Sense::hover());
    let rect = response.rect;
    let layout = TreemapLayout::new();
    let mut tiles = Vec::new();

    let root_items = build_treemap_items(
        tree.roots
            .iter()
            .map(|node| (TreemapTileKind::Node(node), node.cumulative_time_us as f64))
            .collect(),
    );

    layout_and_paint_items(
        &layout,
        &painter,
        rect,
        root_items,
        0,
        total_weight,
        &mut tiles,
    );

    if response.hovered() {
        if let Some(pos) = response.hover_pos() {
            if let Some(tile) = tiles.iter().rev().find(|tile| tile.rect.contains(pos)) {
                Tooltip::for_widget(&response)
                    .at_pointer()
                    .show(|ui| match tile.kind {
                        TreemapTileKind::Node(node) => {
                            ui.heading(&node.name);
                            ui.label(format!(
                                "Total time: {}",
                                format_micros(node.cumulative_time_us)
                            ));
                            ui.label(format!("Self time: {}", format_micros(node.self_time_us)));
                            ui.label(format!(
                                "Share of total: {:.2}%",
                                percentage(tile.value, total_weight)
                            ));
                            ui.label(format!("Children: {}", node.children.len()));
                        }
                        TreemapTileKind::SelfTime(node) => {
                            ui.heading(format!("{} (self)", node.name));
                            ui.label(format!("Self time: {}", format_micros(node.self_time_us)));
                            ui.label(format!(
                                "Share of total: {:.2}%",
                                percentage(tile.value, total_weight)
                            ));
                        }
                    });
            }
        }
    }
}

fn layout_and_paint_items<'a>(
    layout: &TreemapLayout,
    painter: &egui::Painter,
    rect: egui::Rect,
    mut items: Vec<TreemapItem<'a>>,
    depth: usize,
    total_weight: f64,
    tiles: &mut Vec<PaintedTile<'a>>,
) {
    if items.is_empty() || rect.width() <= 0.0 || rect.height() <= 0.0 {
        return;
    }

    let bounds = TreemapRect::from_points(
        0.0,
        0.0,
        rect.width().max(1.0) as f64,
        rect.height().max(1.0) as f64,
    );

    layout.layout_items(&mut items, bounds);

    for item in items {
        let tile_rect = convert_rect(rect, item.bounds());
        if !tile_rect.is_finite() || tile_rect.width() <= 0.5 || tile_rect.height() <= 0.5 {
            continue;
        }

        let kind = item.kind;
        let value = item.weight;

        paint_tile(painter, tile_rect, kind, depth);
        tiles.push(PaintedTile {
            rect: tile_rect,
            kind,
            value,
        });

        if let TreemapTileKind::Node(node) = kind {
            if !node.children.is_empty() || node.self_time_us > 0 {
                let child_rect = tile_rect.shrink(4.0);
                if child_rect.width() > 6.0 && child_rect.height() > 6.0 {
                    let child_items = build_child_items(node);
                    layout_and_paint_items(
                        layout,
                        painter,
                        child_rect,
                        child_items,
                        depth + 1,
                        total_weight,
                        tiles,
                    );
                }
            }
        }
    }
}

fn build_child_items<'a>(node: &'a ImportNode) -> Vec<TreemapItem<'a>> {
    let mut entries: Vec<(TreemapTileKind<'a>, f64)> = node
        .children
        .iter()
        .map(|child| {
            (
                TreemapTileKind::Node(child),
                child.cumulative_time_us as f64,
            )
        })
        .collect();

    if node.self_time_us > 0 {
        entries.push((TreemapTileKind::SelfTime(node), node.self_time_us as f64));
    }

    build_treemap_items(entries)
}

fn build_treemap_items<'a>(mut entries: Vec<(TreemapTileKind<'a>, f64)>) -> Vec<TreemapItem<'a>> {
    entries.retain(|(_, weight)| *weight > 0.0);
    if entries.is_empty() {
        return Vec::new();
    }

    let mut items: Vec<TreemapItem<'a>> = entries
        .into_iter()
        .map(|(kind, weight)| TreemapItem::new(kind, weight))
        .collect();

    let total: f64 = items.iter().map(|item| item.weight).sum();
    if total <= f64::EPSILON {
        for entry in &mut items {
            entry.weight = 1.0;
        }
    }

    items
}

fn paint_tile(painter: &egui::Painter, rect: egui::Rect, kind: TreemapTileKind<'_>, depth: usize) {
    let fill = tile_fill_color(kind, depth);
    painter.rect_filled(rect, 4.0, fill);
    painter.rect_stroke(
        rect,
        4.0,
        Stroke::new(1.0, fill.gamma_multiply(0.5)),
        StrokeKind::Outside,
    );

    let text_color = text_color_for(fill);

    match kind {
        TreemapTileKind::Node(node) => {
            let text = format!("{} ({})", node.name, format_micros(node.cumulative_time_us));
            if rect.width() > 80.0 && rect.height() > 26.0 {
                painter.text(
                    rect.center(),
                    Align2::CENTER_CENTER,
                    text,
                    egui::FontId::proportional(12.0),
                    text_color,
                );
            }
        }
        TreemapTileKind::SelfTime(node) => {
            if rect.width() > 60.0 && rect.height() > 20.0 {
                painter.text(
                    rect.center(),
                    Align2::CENTER_CENTER,
                    format!("self {}", format_micros(node.self_time_us)),
                    egui::FontId::proportional(12.0),
                    text_color,
                );
            }
        }
    }
}

fn convert_rect(container: egui::Rect, rect: &TreemapRect) -> egui::Rect {
    let min = egui::pos2(
        container.min.x + rect.x as f32,
        container.min.y + rect.y as f32,
    );
    let max = egui::pos2(min.x + rect.w as f32, min.y + rect.h as f32);
    egui::Rect::from_min_max(min, max)
}

fn tile_fill_color(kind: TreemapTileKind<'_>, depth: usize) -> Color32 {
    let mut hasher = DefaultHasher::new();
    match kind {
        TreemapTileKind::Node(node) => node.name.hash(&mut hasher),
        TreemapTileKind::SelfTime(node) => {
            node.name.hash(&mut hasher);
            "self".hash(&mut hasher);
        }
    }
    let hash = hasher.finish();
    let mut color = Color32::from_rgb(
        80 + ((hash >> 32) & 0x5F) as u8,
        80 + ((hash >> 16) & 0x5F) as u8,
        80 + ((hash >> 8) & 0x5F) as u8,
    );
    let depth_factor = 1.0 - (depth as f32 * 0.08);
    color = color.gamma_multiply(depth_factor.clamp(0.35, 1.0));
    if matches!(kind, TreemapTileKind::SelfTime(_)) {
        color = color.gamma_multiply(0.75);
    }
    color
}

fn text_color_for(bg: Color32) -> Color32 {
    let [r, g, b, _] = bg.to_array();
    let luminance = 0.299 * r as f32 + 0.587 * g as f32 + 0.114 * b as f32;
    if luminance > 150.0 {
        Color32::BLACK
    } else {
        Color32::WHITE
    }
}

#[derive(Copy, Clone)]
enum TreemapTileKind<'a> {
    Node(&'a ImportNode),
    SelfTime(&'a ImportNode),
}

struct TreemapItem<'a> {
    weight: f64,
    rect: TreemapRect,
    kind: TreemapTileKind<'a>,
}

impl<'a> TreemapItem<'a> {
    fn new(kind: TreemapTileKind<'a>, weight: f64) -> Self {
        Self {
            weight,
            rect: TreemapRect::new(),
            kind,
        }
    }
}

impl<'a> Mappable for TreemapItem<'a> {
    fn size(&self) -> f64 {
        self.weight
    }

    fn bounds(&self) -> &TreemapRect {
        &self.rect
    }

    fn set_bounds(&mut self, bounds: TreemapRect) {
        self.rect = bounds;
    }
}

struct PaintedTile<'a> {
    rect: egui::Rect,
    kind: TreemapTileKind<'a>,
    value: f64,
}
