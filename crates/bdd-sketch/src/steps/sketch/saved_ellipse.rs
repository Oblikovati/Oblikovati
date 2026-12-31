// SPDX-License-Identifier: GPL-2.0-only
//! The size and the direction of the first ellipse in the open file (#4430). The contract gives
//! only the center of an ellipse.

use crate::world::BddWorld;

/// The large and the small radius, in centimeters.
///
/// # Example
/// `let [large, small] = saved_ellipse::radii(world);`
pub(super) fn radii(world: &BddWorld) -> [f64; 2] {
    saved_pair(world, "radii:")
}

/// The direction of the major axis in the sketch.
///
/// # Example
/// `let [x, y] = saved_ellipse::major_axis(world);`
pub(super) fn major_axis(world: &BddWorld) -> [f64; 2] {
    saved_pair(world, "major_axis:")
}

/// The first two numbers below `key` in the file of the open document.
///
/// # Example
/// `saved_pair(world, "radii:")`
fn saved_pair(world: &BddWorld, key: &str) -> [f64; 2] {
    let path = world.shell.active_document_path.as_ref();
    let path = path.expect("the file of the open document");
    let text = std::fs::read_to_string(path);
    let text = text.unwrap_or_else(|cause| panic!("read {path:?}: {cause}"));
    pair_in(&text, key).unwrap_or_else(|| panic!("{path:?}: expected two numbers below {key:?}"))
}

fn pair_in(text: &str, key: &str) -> Option<[f64; 2]> {
    let (_, rest) = text.split_once(key)?;
    let mut numbers = rest.lines().skip(1).map_while(|line| {
        let number = line.trim().strip_prefix("- ")?;
        number.parse::<f64>().ok()
    });
    Some([numbers.next()?, numbers.next()?])
}

#[cfg(test)]
mod tests {
    use super::pair_in;

    #[test]
    fn the_radii_come_from_the_lines_after_their_name() {
        let text = "major_axis:\n  - 1.0\nradii:\n  - 0.8\n  - 0.4\nsplines: []";
        assert_eq!(pair_in(text, "radii:"), Some([0.8, 0.4]));
        assert_eq!(pair_in("radii:\nsplines: []", "radii:"), None);
    }
}
