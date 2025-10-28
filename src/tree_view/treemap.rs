use egui::{Color32, Pos2, Response, Sense, Stroke, Ui, Vec2};

use super::{format_micros, percentage};
use crate::import_tree::{ImportNode, ImportTree};
use treemap::{Mappable, Rect, TreemapLayout};

struct Item<'a> {
    rect: Rect,
    kind: &'a ImportNode,
}

pub fn show_treemap(ui: &mut Ui, tree: &ImportTree) {
    let available = ui.available_size();

    let layout = TreemapLayout::new();
    let treemap_rect = Rect::from_points(0.0, 0.0, available.x.into(), available.y.into());
    let mut items: Vec<_> = tree
        .roots
        .iter()
        .map(|item| Item {
            rect: Rect::new(),
            kind: item,
        })
        .collect();

    // Compute the item areas
    layout.layout_items(&mut items, treemap_rect);
    for item in &items {
        println!("{}: {:?}", item.kind, item.rect);
    }
    println!("--");
}

impl<'a> Mappable for Item<'a> {
    fn size(&self) -> f64 {
        self.kind.cumulative_time_us as f64
    }

    fn bounds(&self) -> &Rect {
        &self.rect
    }

    fn set_bounds(&mut self, bounds: Rect) {
        self.rect = bounds;
    }
}
