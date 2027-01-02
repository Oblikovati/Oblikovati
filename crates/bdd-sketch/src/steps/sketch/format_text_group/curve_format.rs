// SPDX-License-Identifier: GPL-2.0-only
//! The Construction and Centerline formats of a curve in the live window (#4430): the pointer
//! selects the curve, the ribbon or the menu changes it, and the picture shows its line pattern.

use super::super::{
    dimensions_group::{line_tool, round_tool},
    pick::{self, Side, Target},
    shared::{open_folded_tool, tap_key},
    shared_asserts::active_sketch_entities,
    trace::{self, Shape},
};
use crate::{steps::expect, wait::wait_for, world::BddWorld};
pub(crate) use oblikovati_bdd_core::steps::sketch::format_text_group::curve_format::{
    PATTERN_TIME, drawn_share, is_colored, menu_row, open_menu, row_is_absent, row_is_checked,
    row_is_offered, row_is_unchecked,
};

type Place = [f64; 2];

/// Samples along a curve: more than one for each gap of the pattern.
const SAMPLES: usize = 400;
/// Parts of a line that the end points and their marks do not cover.
const LINE_PARTS: [f64; 2] = [0.1, 0.9];
/// The part of a continuous curve that marks and the origin axes can hide.
const CONTINUOUS_SHARE: f64 = 0.95;
/// A broken curve has at least this part of gaps, and it is not fully hidden.
const BROKEN_SHARE: [f64; 2] = [0.3, 0.93];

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
pub(in crate::steps::sketch) fn apply_and_clear(
    world: &mut BddWorld,
    target: Target,
    format: &str,
) {
    apply(world, target, format);
    clear_selection(world);
}

/// Click `format` in the ribbon for the selected curve, which stays selected. Only the format of the
/// curve changes: a centerline is construction geometry too. The next checks compare the sketch with
/// this state.
///
/// # Example
/// `curve_format::convert_selected(world, "Construction")`
pub(super) fn convert_selected(world: &mut BddWorld, format: &str) {
    open_folded_tool(world, "Format", format);
    let is_converted = || trace::shapes(world).iter().any(|shape| shape.construction);
    let converted = wait_for(PATTERN_TIME, || is_converted().then_some(()));
    assert!(
        converted.is_some(),
        "{format}: expected a construction curve"
    );
    let now = trace::shapes(world);
    let same_place = |(old, new): (&Shape, &Shape)| {
        let construction = new.construction;
        let expected = Shape {
            construction,
            ..old.clone()
        };
        expected.is_same(new)
    };
    let start = trace::start(world);
    assert!(
        start.len() == now.len() && start.iter().zip(&now).all(same_place),
        "geometry after the change of the format: expected {start:?}, got {now:?}"
    );
    trace::note_start(world);
}

/// Select the top edge of the rectangle with the pointer and give it `format`. It stays selected.
///
/// # Example
/// `curve_format::convert_top_edge(world, "Centerline")`
pub(super) fn convert_top_edge(world: &mut BddWorld, format: &str) {
    pick::click(world, Target::Edge(Side::Top));
    expect::selected(world, 1);
    convert_selected(world, format);
}

/// The line that is at the top of the screen is drawn as a broken line. A sketch can be turned in
/// its view, thus the coordinates do not tell which line is at the top.
///
/// # Example
/// `curve_format::top_line_is_broken(world)`
pub(super) fn top_line_is_broken(world: &mut BddWorld) {
    let rows = active_sketch_entities(world);
    let count = rows.iter().filter(|row| row.kind == "line").count();
    let middles: Vec<Place> = (0..count)
        .map(|number| {
            let [from, to] = line_tool::ends(world, number);
            [0, 1].map(|axis| (from[axis] + to[axis]) / 2.0)
        })
        .collect();
    let pixels = pick::pixels_at(world, &middles).into_iter().enumerate();
    let top = pixels.min_by_key(|(_, at)| at[1]).map(|(number, _)| number);
    line_is_broken(world, top.expect("a line in the sketch"), true);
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

#[cfg(test)]
mod tests {
    use super::samples;

    #[test]
    fn the_samples_start_at_the_start_and_stop_before_the_end() {
        let places = samples(|part| [part, 0.0]);
        assert_eq!(places[0], [0.0, 0.0]);
        assert!(places.iter().all(|place| place[0] < 1.0));
    }
}
