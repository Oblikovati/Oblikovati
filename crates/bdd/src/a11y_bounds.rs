// SPDX-License-Identifier: GPL-2.0-only
//! The place of a widget in the coordinates of the X protocol, which have 16 bits.

use serde::{Deserialize, Deserializer};

/// No screen is so large, and the difference of two such edges still has 16 bits.
const FARTHEST_EDGE: i64 = i16::MAX as i64 / 2;

/// Read `[x, y, width, height]` and cut the part that is far outside the screen.
///
/// The view gives a place to each widget, also to one that is far outside after a zoom. One value
/// of 86844 made the complete tree unreadable (sketch/snap-to-grid-04).
pub(crate) fn read<'de, D: Deserializer<'de>>(source: D) -> Result<Option<[i16; 4]>, D::Error> {
    let bounds = Option::<[i64; 4]>::deserialize(source)?;
    Ok(bounds.map(|[x, y, width, height]| {
        let ([x, width], [y, height]) = (cut(x, width), cut(y, height));
        [x, y, width, height]
    }))
}

/// A widget that is fully outside keeps one pixel, because a size of zero means no place.
fn cut(start: i64, size: i64) -> [i16; 2] {
    let edge = |at: i64| at.clamp(-FARTHEST_EDGE, FARTHEST_EDGE);
    let (first, last) = (edge(start), edge(start.saturating_add(size)));
    let size = if size > 0 { (last - first).max(1) } else { 0 };
    [first, size].map(|value| i16::try_from(value).unwrap_or(i16::MAX))
}

#[cfg(test)]
mod tests {
    use crate::parse_a11y_tree_json;

    fn read(bounds: &str) -> Option<[i16; 4]> {
        let tree = format!(r#"[{{"name": "Line", "role": "label", "bounds": {bounds}}}]"#);
        parse_a11y_tree_json(&tree).unwrap()[0].bounds
    }

    #[test]
    fn a_widget_far_outside_the_view_does_not_stop_the_tree() {
        assert_eq!(read("[10, 20, 40, 30]"), Some([10, 20, 40, 30]));
        assert_eq!(read("null"), None);
        assert_eq!(read("[86844, 20, 40, 30]"), Some([16383, 20, 1, 30]));
        assert_eq!(read("[5, -90000, 0, 30]"), Some([5, -16383, 0, 1]));
    }

    #[test]
    fn a_widget_larger_than_the_view_keeps_the_part_near_the_screen() {
        let wide = read("[-40000, 0, 86844, 900]");
        assert_eq!(wide, Some([-16383, 0, 32766, 900]));
    }
}
