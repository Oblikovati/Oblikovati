// SPDX-License-Identifier: GPL-2.0-only
//! Real clicks on an ellipse, its center, and the mark of its axis relation, and the colors that
//! the view shows for them (#4430).

use crate::a11y::A11yNode;
use crate::world::BddWorld;

/// The space around the buttons of the cue, in pixels.
pub const BORDER: i16 = 14;

/// The areas of an open menu and of the cue of the last click. The picture does not show the curves
/// there.
pub fn covered_areas(world: &BddWorld) -> Vec<[i16; 4]> {
    let nodes = world.query_widgets().expect("query widgets");
    let covers = nodes.iter().filter(|node| covers_curves(node));
    covers.filter_map(|node| node.bounds).collect()
}

/// True when one of `areas`, with its border, holds the pixel.
pub fn is_covered(areas: &[[i16; 4]], [x, y]: [i16; 2]) -> bool {
    let inside = |at: i16, from: i16, size: i16| {
        at >= from.saturating_sub(BORDER) && at <= from.saturating_add(size + BORDER)
    };
    let mut areas = areas.iter();
    areas.any(|[left, top, width, height]| inside(x, *left, *width) && inside(y, *top, *height))
}

/// The menu, and the cue of the last click, which gives a number to the item.
pub fn covers_curves(node: &A11yNode) -> bool {
    let number = node.name.split_once(". ").map(|(number, _)| number);
    let is_cue = number.is_some_and(|number| number.parse::<u8>().is_ok());
    node.role.starts_with("menu") || is_cue || node.name == "Show candidates"
}

#[cfg(test)]
mod tests {
    use super::{BORDER, is_covered};

    #[test]
    fn a_menu_covers_its_area_and_its_border() {
        let areas = [[100, 50, 80, 40]];
        assert!(is_covered(&areas, [100 - BORDER, 50]) && is_covered(&areas, [150, 70]));
        assert!(!is_covered(&areas, [100 - BORDER - 1, 50]) && !is_covered(&areas, [150, 200]));
    }
}
