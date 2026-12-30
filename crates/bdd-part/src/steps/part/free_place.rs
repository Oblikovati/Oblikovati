// SPDX-License-Identifier: GPL-2.0-only
//! The places of the view that no widget covers (#4432).

use crate::{a11y::A11yNode, steps::camera_view::Pixel, world::BddWorld};

/// The toolbar beside a picked item takes a click on its border too. The list of widgets has only
/// its button, thus a step clicked on the border and the model got no click.
const PICK_TOOLBAR_BUTTON: &str = "Zoom Selected";
const PICK_TOOLBAR_BORDER_PIXELS: f64 = 12.0;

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
    let is_toolbar = node.name == PICK_TOOLBAR_BUTTON;
    let border = if is_toolbar {
        PICK_TOOLBAR_BORDER_PIXELS
    } else {
        0.0
    };
    let (width, height) = (width + 2.0 * border, height + 2.0 * border);
    Some([left - border, top - border, width, height])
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

    fn button(name: &str) -> A11yNode {
        let node = json!({"name": name, "role": "button", "bounds": [100, 100, 50, 20]});
        serde_json::from_value(node).expect("a widget")
    }

    #[test]
    fn only_the_toolbar_of_a_pick_covers_its_border() {
        let beside = [95.0, 95.0];
        let is_free_at = |name| is_free(beside, &[covered_area(&button(name)).unwrap()]);
        assert!(!is_free_at(PICK_TOOLBAR_BUTTON));
        assert!(is_free_at("OK"));
    }
}
