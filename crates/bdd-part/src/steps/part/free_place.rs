// SPDX-License-Identifier: GPL-2.0-only
//! The places of the view that no widget covers (#4432).

use crate::{a11y::A11yNode, steps::camera_view::Pixel, world::BddWorld};

/// The toolbar beside a picked item takes a click on its border too. The list of widgets has only
/// its button, thus a step clicked on the border and the model got no click.
const PICK_TOOLBAR_BUTTON: &str = "Zoom Selected";
const PICK_TOOLBAR_BORDER_PIXELS: f64 = 12.0;
/// A panel changes its size when the user drags it a little outside its edge, thus the model gets no
/// click there (#4405).
const PANEL_EDGE_PIXELS: f64 = 6.0;

/// Left, top, width, and height of a widget.
type Area = [f64; 4];

/// The place of each widget on the screen.
///
/// # Example
/// `let covered = free_place::covered_areas(world);`
pub(super) fn covered_areas(world: &BddWorld) -> Vec<Area> {
    let nodes = world.query_widgets().expect("query AccessKit widgets");
    let nodes = nodes.iter().filter(|node| node.role != "frame");
    nodes.filter_map(covered_area).collect()
}

fn covered_area(node: &A11yNode) -> Option<Area> {
    let [left, top, width, height] = node.bounds?.map(f64::from);
    let border = border_pixels(node);
    let (width, height) = (width + 2.0 * border, height + 2.0 * border);
    Some([left - border, top - border, width, height])
}

/// How far outside its place a widget takes a click.
fn border_pixels(node: &A11yNode) -> f64 {
    match (node.name.as_str(), node.role.as_str()) {
        (PICK_TOOLBAR_BUTTON, _) => PICK_TOOLBAR_BORDER_PIXELS,
        (_, "dialog") => PANEL_EDGE_PIXELS,
        _ => 0.0,
    }
}

/// True when no widget covers the pixel.
///
/// # Example
/// `free_place::is_free([200.0, 100.0], &covered)`
pub(super) fn is_free([x, y]: Pixel, covered: &[Area]) -> bool {
    let inside = |[left, top, width, height]: &Area| {
        (*left..=left + width).contains(&x) && (*top..=top + height).contains(&y)
    };
    !covered.iter().any(inside)
}

#[cfg(test)]
mod tests {
    use super::{A11yNode, PICK_TOOLBAR_BUTTON, covered_area, is_free};
    use serde_json::json;

    fn widget(name: &str, role: &str) -> A11yNode {
        let node = json!({"name": name, "role": role, "bounds": [100, 100, 50, 20]});
        serde_json::from_value(node).expect("a widget")
    }

    fn is_free_beside([name, role]: [&str; 2], pixels: f64) -> bool {
        let beside = [100.0 - pixels; 2];
        is_free(beside, &[covered_area(&widget(name, role)).unwrap()])
    }

    #[test]
    fn only_the_toolbar_of_a_pick_covers_its_border() {
        assert!(!is_free_beside([PICK_TOOLBAR_BUTTON, "button"], 5.0));
        assert!(is_free_beside(["OK", "button"], 5.0));
    }

    /// Thicken / Offset hid all but the last pixels of a rounded cylinder, and the click on them
    /// went to the edge of the panel (#4405).
    #[test]
    fn the_edge_of_a_panel_takes_the_click_beside_it() {
        assert!(!is_free_beside(["Thicken / Offset", "dialog"], 5.0));
        assert!(is_free_beside(["Thicken / Offset", "dialog"], 7.0));
    }
}
