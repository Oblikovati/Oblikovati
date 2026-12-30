// SPDX-License-Identifier: GPL-2.0-only
//! The Construction and Centerline formats of a curve in the live window (#4430): the pointer
//! selects the curve, the ribbon or the menu changes it, and the picture shows its line pattern.

use super::super::{
    dimensions_group::{line_tool, round_tool},
    pick::{self, Target},
    shared::{open_folded_tool, tap_key},
    shared_asserts::active_sketch_entities,
};
use crate::{
    a11y::A11yNode,
    steps::{drawing::frame_probe::pictures_at, expect},
    wait::wait_for,
    world::BddWorld,
};
use std::time::Duration;

type Place = [f64; 2];
type Color = [u8; 3];

const PATTERN_TIME: Duration = Duration::from_secs(3);
/// Samples along a curve: more than one for each gap of the pattern.
const SAMPLES: usize = 400;
/// Parts of a line that the end points and their marks do not cover.
const LINE_PARTS: [f64; 2] = [0.1, 0.9];
/// The part of a continuous curve that marks and the origin axes can hide.
const CONTINUOUS_SHARE: f64 = 0.95;
/// A broken curve has at least this part of gaps, and it is not fully hidden.
const BROKEN_SHARE: [f64; 2] = [0.3, 0.93];
/// Color probes on each side of the picture of one sample.
const PROBES: usize = 6;
/// Difference of the channels of a sketch color. The grid and the background are gray.
const COLORED: u8 = 60;

/// Select the curve at `target` with the pointer and click `format` in the ribbon.
///
/// # Example
/// `curve_format::apply(world, line_tool::curve(world, 0), "Centerline")`
pub(super) fn apply(world: &mut BddWorld, target: Target, format: &str) {
    round_tool::leave(world);
    pick::click(world, target);
    expect::selected(world, 1);
    open_folded_tool(world, "Format", format);
    expect::status(world, &["Ready"]);
}

/// Change the format of the curve and clear the selection, which has a color of its own.
///
/// # Example
/// `curve_format::apply_and_clear(world, Target::CirclePerimeter, "Construction")`
pub(super) fn apply_and_clear(world: &mut BddWorld, target: Target, format: &str) {
    apply(world, target, format);
    clear_selection(world);
}

/// Close Measure or the active tool, and clear the selection.
///
/// # Example
/// `curve_format::clear_selection(world)`
pub(super) fn clear_selection(world: &mut BddWorld) {
    round_tool::leave(world);
    tap_key(world, "Escape");
    expect::selected(world, 0);
}

/// Select the curve at `target` and open its menu.
///
/// # Example
/// `curve_format::open_menu(world, Target::CirclePerimeter)`
pub(in crate::steps::sketch) fn open_menu(world: &mut BddWorld, target: Target) {
    pick::right_click(world, target);
    expect::menu_open(world, true);
}

/// Choose `name` in the open menu. A button of the ribbon can have the same name.
///
/// # Example
/// `curve_format::choose_row(world, "Construction")`
pub(in crate::steps::sketch) fn choose_row(world: &mut BddWorld, name: &str) {
    let at = menu_row(world, name).center();
    world
        .click_at(at.expect("bounds of the row"))
        .expect("click the row");
    expect::menu_open(world, false);
}

/// The open menu has a check mark at the row `name`.
///
/// # Example
/// `curve_format::row_is_checked(world, "Centerline")`
pub(crate) fn row_is_checked(world: &BddWorld, name: &str) {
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
pub(in crate::steps::sketch) fn row_is_unchecked(world: &BddWorld, name: &str) {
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
pub(crate) fn row_is_offered(world: &BddWorld, name: &str) {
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
pub(crate) fn row_is_absent(world: &BddWorld, name: &str) {
    let names: Vec<String> = menu_rows(world).into_iter().map(|row| row.name).collect();
    assert!(!names.is_empty(), "menu: expected it open");
    assert!(
        !names.iter().any(|row| row == name),
        "menu: got {name:?} in {names:?}"
    );
}

pub(super) fn menu_row(world: &BddWorld, name: &str) -> A11yNode {
    let find = || menu_rows(world).into_iter().find(|row| row.name == name);
    wait_for(PATTERN_TIME, find).unwrap_or_else(|| {
        let names: Vec<String> = menu_rows(world).into_iter().map(|row| row.name).collect();
        panic!("menu: expected the row {name:?} in {names:?}")
    })
}

fn menu_rows(world: &BddWorld) -> Vec<A11yNode> {
    let nodes = world.query_widgets().expect("query widgets");
    let menus: Vec<[i16; 4]> = nodes.iter().filter_map(menu_area).collect();
    let in_menu = |node: &A11yNode| {
        let at = node.center();
        node.role == "list item" && at.is_some_and(|at| menus.iter().any(|area| holds(*area, at)))
    };
    nodes.into_iter().filter(in_menu).collect()
}

fn menu_area(node: &A11yNode) -> Option<[i16; 4]> {
    node.bounds.filter(|_| node.role == "menu")
}

fn holds([left, top, width, height]: [i16; 4], [x, y]: [i16; 2]) -> bool {
    (left..left + width).contains(&x) && (top..top + height).contains(&y)
}

/// The line `number` is drawn as a broken line, or as a continuous one.
///
/// # Example
/// `curve_format::line_is_broken(world, 0, true)`
pub(in crate::steps::sketch) fn line_is_broken(world: &mut BddWorld, number: usize, broken: bool) {
    let [from, to] = line_tool::ends(world, number);
    let [first, last] = LINE_PARTS;
    let at = |part: f64| {
        let part = first + (last - first) * part;
        [0, 1].map(|axis| from[axis] + (to[axis] - from[axis]) * part)
    };
    is_broken(world, &samples(at), broken);
}

/// The first circle is drawn as a broken line, or as a continuous one.
///
/// # Example
/// `curve_format::circle_is_broken(world, false)`
pub(super) fn circle_is_broken(world: &mut BddWorld, broken: bool) {
    let rows = active_sketch_entities(world);
    let circle = rows.iter().find(|row| row.kind == "circle");
    let circle = circle.expect("a circle in the sketch");
    let center = circle.points.iter().flatten().flatten().next();
    let center = center.expect("the center of the circle").clone();
    let at = |part: f64| {
        let (sin, cos) = (part * std::f64::consts::TAU).sin_cos();
        [
            center[0] + circle.radius * cos,
            center[1] + circle.radius * sin,
        ]
    };
    is_broken(world, &samples(at), broken);
}

fn samples(at: impl Fn(f64) -> Place) -> Vec<Place> {
    let parts = (0..SAMPLES).map(|index| index as f64 / SAMPLES as f64);
    parts.map(at).collect()
}

fn is_broken(world: &mut BddWorld, places: &[Place], broken: bool) {
    clear_selection(world);
    pick::look_at_sketch(world);
    let pixels = pick::pixels_at(world, places);
    let fits = |share: f64| match broken {
        true => (BROKEN_SHARE[0]..BROKEN_SHARE[1]).contains(&share),
        false => share >= CONTINUOUS_SHARE,
    };
    let mut share = 0.0;
    let settled = wait_for(PATTERN_TIME, || {
        share = drawn_share(world, &pixels);
        fits(share).then_some(())
    });
    assert!(
        settled.is_some(),
        "line pattern: expected broken = {broken}, but {share:.2} of the curve is drawn"
    );
}

/// The part of the places `pixels` that has a color.
///
/// # Example
/// `curve_format::drawn_share(world, &pixels) >= 0.95` for a continuous curve.
pub(in crate::steps::sketch) fn drawn_share(world: &mut BddWorld, pixels: &[[i16; 2]]) -> f64 {
    let areas: Vec<[i16; 4]> = pixels.iter().map(|[x, y]| [x - 1, y - 1, 3, 3]).collect();
    let pictures = pictures_at(world, &areas, PROBES);
    let drawn = pictures.iter().filter(|near| near.iter().any(is_colored));
    drawn.count() as f64 / pixels.len() as f64
}

pub(in crate::steps::sketch) fn is_colored(color: &Color) -> bool {
    let [low, high] = [color.iter().min(), color.iter().max()].map(|part| part.copied());
    high.zip(low)
        .is_some_and(|(high, low)| high - low >= COLORED)
}

#[cfg(test)]
mod tests {
    use super::{holds, is_colored, samples};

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

    #[test]
    fn the_samples_start_at_the_start_and_stop_before_the_end() {
        let places = samples(|part| [part, 0.0]);
        assert_eq!(places[0], [0.0, 0.0]);
        assert!(places.iter().all(|place| place[0] < 1.0));
    }
}
