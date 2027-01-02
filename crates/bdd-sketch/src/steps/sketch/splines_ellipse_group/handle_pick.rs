// SPDX-License-Identifier: GPL-2.0-only
//! Real clicks on the handle of the first fit point of a planar spline, and on the objects near it (#4430).

use super::{
    super::{
        assertions,
        format_text_group::curve_format::drawn_share,
        pick::{self, Target},
        primitives_group::rect_tool,
        relation_checks,
        shared::active_sketch_index,
        shared_asserts::active_sketch_entities,
    },
    ellipse_pick, spline_draw,
};
use crate::{steps::expect, world::BddWorld};
use oblikovati_bdd_core::steps::sketch::pick::area_has_selection_color;

type Place = [f64; 2];

/// The direction of the handle. An axis of the sketch must not cover its line.
pub(super) const DIRECTION: Place = [0.8, -0.6];
/// The direction of the handle with a Horizontal relation.
const HORIZONTAL: Place = [1.0, 0.0];
/// The relation of one line, and the relation of the two ends of a handle.
const HORIZONTAL_KINDS: [&str; 2] = ["horizontal", "horizontalAlign"];
/// Places on the handle line, in centimeters from its fit point. The curve is on the other side
/// of the point.
const ALONG: [f64; 3] = [-0.35, -0.5, -0.65];
/// Places on the two sides of the fit point that show the color of the handle beside a menu.
/// A handle becomes shorter when a relation turns it.
const HANDLE_LOOKS: [f64; 4] = [-0.75, -0.65, -0.5, 0.7];
/// Places on the curve that show its color beside a menu: 1 is the second fit point, 2 the third.
const CURVE_LOOKS: [f64; 3] = [1.5, 1.1, 1.75];
/// The place on the curve for a right click. The menu then opens below the top of the curve.
const CURVE_MENU: f64 = 1.75;
/// The size of the view, in centimeters, that shows more of an object than its menu covers.
const MENU_VIEW: f64 = 1.1;
/// Half of the side of the area for the color of the curve, in pixels.
const CURVE_AREA: i16 = 8;
/// The part of the places that a visible handle line covers.
const DRAWN: f64 = 0.6;
const MARKS: [(&str, &str); 3] = [
    ("Parallel constraint", "Parallel constraint"),
    ("Horizontal constraint", "Horizontal constraint"),
    ("handle constraint", "Horizontal constraint"),
];

fn on_line<const N: usize>(world: &BddWorld, along: [f64; N]) -> [Place; N] {
    let [x, y] = spline_draw::spline_points_cm(world)[0];
    let direction = if is_horizontal(world) {
        HORIZONTAL
    } else {
        DIRECTION
    };
    along.map(|along| [x + along * direction[0], y + along * direction[1]])
}

fn is_horizontal(world: &BddWorld) -> bool {
    let sketch = active_sketch_index(world);
    let relations = assertions::sketch_constraints(world, sketch);
    // A separate rectangle has relations of the same kind, on its lines.
    let rows = active_sketch_entities(world);
    let is_line = |id: &u64| rows.iter().any(|row| row.id == *id && row.kind == "line");
    let horizontal = relations
        .iter()
        .filter(|row| HORIZONTAL_KINDS.contains(&row.kind.as_str()));
    let mut items = horizontal.filter_map(|row| row.entities.as_ref());
    items.any(|ids| !ids.iter().any(is_line))
}

/// Start Horizontal, click the handle, and leave the command. The handle gets the relation.
///
/// # Example
/// `handle_pick::make_horizontal(world)`
pub(super) fn make_horizontal(world: &mut BddWorld) {
    super::super::shared::invoke_command(world, "Sketch.Horizontal");
    click(world, "spline handle");
    relation_checks::relation_count(world, "horizontal", 1);
    rect_tool::leave(world);
}

/// The place of the object `name`, or none for the mark of a relation.
fn place_of(world: &BddWorld, name: &str) -> Place {
    match name {
        "spline handle" | "handle" => on_line(world, ALONG)[1],
        "spline curve" => on_curve(world, CURVE_LOOKS[0]),
        "endpoint" => spline_draw::spline_points_cm(world)[0],
        other => panic!("object {other:?}: expected the handle, the curve or the end point"),
    }
}

/// A place on the curve between its second fit point, 1, and its third one, 2. The handle bends the
/// first part.
fn on_curve(world: &BddWorld, at: f64) -> Place {
    let points = spline_draw::spline_points_cm(world);
    let [first, second, third, ..] = points.as_slice() else {
        panic!("spline: expected three fit points, got {points:?}");
    };
    let shares = [
        (at - 1.0) * (at - 2.0) * 0.5,
        at * (2.0 - at),
        at * (at - 1.0) * 0.5,
    ];
    [0, 1].map(|axis| shares[0] * first[axis] + shares[1] * second[axis] + shares[2] * third[axis])
}

/// The accessible name of the mark of a relation.
fn mark_of(name: &str) -> Option<&'static str> {
    let found = MARKS.iter().find(|(object, _)| *object == name);
    found.map(|(_, mark)| *mark)
}

/// Click the object `name`.
///
/// # Example
/// `handle_pick::click(world, "spline handle")`
pub(super) fn click(world: &mut BddWorld, name: &str) {
    if let Some(mark) = mark_of(name) {
        return pick::click_glyph(world, mark, None);
    }
    let at = place_of(world, name);
    pick::click(world, Target::At(at));
}

/// Right-click the object `name`, and see the menu.
///
/// # Example
/// `handle_pick::right_click(world, "Parallel constraint")`
pub(super) fn right_click(world: &mut BddWorld, name: &str) {
    if let Some(mark) = mark_of(name) {
        pick::right_click_glyph(world, mark, None);
    } else {
        let at = match name {
            "spline curve" => on_curve(world, CURVE_MENU),
            "endpoint" => place_of(world, name),
            _ => on_line(world, ALONG)[0],
        };
        pick::look_at_area(world, at, MENU_VIEW);
        pick::right_click(world, Target::At(at));
    }
    expect::menu_open(world, true);
}

/// Click the object `name`; it is the only selected object.
///
/// # Example
/// `handle_pick::select(world, "spline curve")`
pub(super) fn select(world: &mut BddWorld, name: &str) {
    click(world, name);
    is_only_selection(world, name);
}

/// One object is selected, and it is `name`: its mark is checked, or it has the color of the
/// selection.
///
/// # Example
/// `handle_pick::is_only_selection(world, "spline handle")`
pub(super) fn is_only_selection(world: &mut BddWorld, name: &str) {
    expect::selected(world, 1);
    if let Some(mark) = mark_of(name) {
        return expect::widget_checked(world, &[mark], true);
    }
    if name != "endpoint" {
        handle_has_selection_color(world, name != "spline curve");
    } else {
        pick::has_selection_color(world, place_of(world, name), true);
    }
    curve_has_selection_color(world, name == "spline curve");
}

fn handle_has_selection_color(world: &mut BddWorld, chosen: bool) {
    let places = on_line(world, HANDLE_LOOKS);
    let [x, y] = beside_menu(world, &places);
    area_has_selection_color(world, [x - 2, y - 2, 5, 5], chosen);
}

/// The area is larger, because the places are only near the curve.
fn curve_has_selection_color(world: &mut BddWorld, chosen: bool) {
    // A curve below the pointer is green, also when it is selected.
    pick::hover(world, Target::Empty);
    let places = CURVE_LOOKS.map(|at| on_curve(world, at));
    let [x, y] = beside_menu(world, &places);
    let side = 2 * CURVE_AREA + 1;
    let area = [x - CURVE_AREA, y - CURVE_AREA, side, side];
    area_has_selection_color(world, area, chosen);
}

/// The first one of the places that no menu and no cue covers.
fn beside_menu(world: &BddWorld, places: &[Place]) -> [i16; 2] {
    let areas = ellipse_pick::covered_areas(world);
    let mut pixels = pick::pixels_at(world, places).into_iter();
    pixels
        .find(|at| !ellipse_pick::is_covered(&areas, *at))
        .unwrap_or_else(|| panic!("places {places:?} (cm): the menu areas {areas:?} cover all"))
}

/// The view shows the handle line, or it does not.
///
/// # Example
/// `handle_pick::is_drawn(world, false)`
pub(super) fn is_drawn(world: &mut BddWorld, shown: bool) {
    let places = on_line(world, ALONG);
    let pixels = pick::pixels_at(world, &places);
    let share = drawn_share(world, &pixels);
    // A hidden line leaves nothing at all of these places.
    let is_right = if shown { share >= DRAWN } else { share == 0.0 };
    assert!(
        is_right,
        "handle line at {places:?} (cm): expected shown = {shown}, a curve covers {share:.2}"
    );
}

#[cfg(test)]
mod tests {
    use super::mark_of;

    #[test]
    fn only_a_relation_has_a_mark() {
        assert_eq!(mark_of("handle constraint"), Some("Horizontal constraint"));
        assert_eq!(mark_of("spline handle"), None);
    }
}
