// SPDX-License-Identifier: GPL-2.0-only
//! The Construction and Centerline formats of a curve in the live window (#4430): the pointer
//! selects the curve, the ribbon or the menu changes it, and the picture shows its line pattern.

use crate::a11y::A11yNode;
use crate::steps::drawing::frame_probe::pictures_at;
use crate::steps::expect;
use crate::steps::sketch::pick;
use crate::steps::sketch::pick::Target;
use crate::wait::wait_for;
use crate::world::BddWorld;
use std::time::Duration;

pub type Color = [u8; 3];

pub const PATTERN_TIME: Duration = Duration::from_secs(3);

/// Color probes on each side of the picture of one sample.
pub const PROBES: usize = 6;

/// Difference of the channels of a sketch color. The grid and the background are gray.
pub const COLORED: u8 = 60;

/// Select the curve at `target` and open its menu.
///
/// # Example
/// `curve_format::open_menu(world, Target::CirclePerimeter)`
pub fn open_menu(world: &mut BddWorld, target: Target) {
    pick::right_click(world, target);
    expect::menu_open(world, true);
}

/// The open menu has a check mark at the row `name`.
///
/// # Example
/// `curve_format::row_is_checked(world, "Centerline")`
pub fn row_is_checked(world: &BddWorld, name: &str) {
    let row = menu_row(world, name);
    assert!(
        row.checked,
        "menu row {name:?}: expected a check mark, got {row:?}"
    );
}

/// The open menu has the row `name` without a check mark.
///
/// # Example
/// `curve_format::row_is_unchecked(world, "Polygon Visibility")`
pub fn row_is_unchecked(world: &BddWorld, name: &str) {
    let row = menu_row(world, name);
    assert!(
        !row.checked,
        "menu row {name:?}: expected no check mark, got {row:?}"
    );
}

/// The open menu offers the row `name`.
///
/// # Example
/// `curve_format::row_is_offered(world, "Remove Fix Constraints")`
pub fn row_is_offered(world: &BddWorld, name: &str) {
    let row = menu_row(world, name);
    assert!(
        row.enabled,
        "menu row {name:?}: expected it enabled, got {row:?}"
    );
}

/// The open menu does not have the row `name`.
///
/// # Example
/// `curve_format::row_is_absent(world, "Centerline")`
pub fn row_is_absent(world: &BddWorld, name: &str) {
    let names: Vec<String> = menu_rows(world).into_iter().map(|row| row.name).collect();
    assert!(!names.is_empty(), "menu: expected it open");
    assert!(
        !names.iter().any(|row| row == name),
        "menu: got {name:?} in {names:?}"
    );
}

pub fn menu_row(world: &BddWorld, name: &str) -> A11yNode {
    let find = || menu_rows(world).into_iter().find(|row| row.name == name);
    wait_for(PATTERN_TIME, find).unwrap_or_else(|| {
        let names: Vec<String> = menu_rows(world).into_iter().map(|row| row.name).collect();
        panic!("menu: expected the row {name:?} in {names:?}")
    })
}

pub fn menu_rows(world: &BddWorld) -> Vec<A11yNode> {
    let nodes = world.query_widgets().expect("query widgets");
    let menus: Vec<[i16; 4]> = nodes.iter().filter_map(menu_area).collect();
    let in_menu = |node: &A11yNode| {
        let at = node.center();
        node.role == "list item" && at.is_some_and(|at| menus.iter().any(|area| holds(*area, at)))
    };
    nodes.into_iter().filter(in_menu).collect()
}

pub fn menu_area(node: &A11yNode) -> Option<[i16; 4]> {
    node.bounds.filter(|_| node.role == "menu")
}

pub fn holds([left, top, width, height]: [i16; 4], [x, y]: [i16; 2]) -> bool {
    (left..left + width).contains(&x) && (top..top + height).contains(&y)
}

/// The part of the places `pixels` that has a color.
///
/// # Example
/// `curve_format::drawn_share(world, &pixels) >= 0.95` for a continuous curve.
pub fn drawn_share(world: &mut BddWorld, pixels: &[[i16; 2]]) -> f64 {
    let areas: Vec<[i16; 4]> = pixels.iter().map(|[x, y]| [x - 1, y - 1, 3, 3]).collect();
    let pictures = pictures_at(world, &areas, PROBES);
    let drawn = pictures.iter().filter(|near| near.iter().any(is_colored));
    drawn.count() as f64 / pixels.len() as f64
}

pub fn is_colored(color: &Color) -> bool {
    let [low, high] = [color.iter().min(), color.iter().max()].map(|part| part.copied());
    high.zip(low)
        .is_some_and(|(high, low)| high - low >= COLORED)
}

#[cfg(test)]
mod tests {
    use super::{holds, is_colored};

    #[test]
    fn a_menu_holds_the_rows_in_its_area() {
        let area = [100, 50, 80, 40];
        assert!(holds(area, [100, 50]) && holds(area, [179, 89]));
        assert!(!holds(area, [180, 60]) && !holds(area, [120, 90]));
    }

    #[test]
    fn a_curve_has_a_color_and_the_grid_does_not() {
        assert!(is_colored(&[0x9b, 0x8c, 0xff]));
        assert!(!is_colored(&[110, 120, 130]) && !is_colored(&[20, 22, 27]));
    }
}
