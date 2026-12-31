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
    spline_draw,
};
use crate::{steps::expect, world::BddWorld};

type Place = [f64; 2];

/// The direction of the handle. An axis of the sketch must not cover its line.
pub(super) const DIRECTION: Place = [0.8, -0.6];
/// The direction of the handle with a Horizontal relation.
const HORIZONTAL: Place = [1.0, 0.0];
/// Places on the handle line, in centimeters from its fit point. The curve is on the other side
/// of the point.
const ALONG: [f64; 3] = [-0.35, -0.5, -0.65];
/// The part of the places that a visible handle line covers.
const DRAWN: f64 = 0.6;
const MARKS: [(&str, &str); 3] = [
    ("Parallel constraint", "Parallel constraint"),
    ("Horizontal constraint", "Horizontal constraint"),
    ("handle constraint", "Horizontal constraint"),
];

fn on_line(world: &BddWorld) -> [Place; 3] {
    let [x, y] = spline_draw::spline_points_cm(world)[0];
    let direction = if is_horizontal(world) {
        HORIZONTAL
    } else {
        DIRECTION
    };
    ALONG.map(|along| [x + along * direction[0], y + along * direction[1]])
}

fn is_horizontal(world: &BddWorld) -> bool {
    let sketch = active_sketch_index(world);
    let relations = assertions::sketch_constraints(world, sketch);
    // A separate rectangle has relations of the same kind, on its lines.
    let rows = active_sketch_entities(world);
    let is_line = |id: &u64| rows.iter().any(|row| row.id == *id && row.kind == "line");
    let horizontal = relations
        .iter()
        .filter(|row| row.kind.eq_ignore_ascii_case("horizontal"));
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
        "spline handle" | "handle" => on_line(world)[1],
        "spline curve" => far_curve(world),
        "endpoint" => spline_draw::spline_points_cm(world)[0],
        other => panic!("object {other:?}: expected the handle, the curve or the end point"),
    }
}

/// A place on the curve between its second and third fit point. The handle bends the first part.
fn far_curve(world: &BddWorld) -> Place {
    let points = spline_draw::spline_points_cm(world);
    let [first, second, third, ..] = points.as_slice() else {
        panic!("spline: expected three fit points, got {points:?}");
    };
    [0, 1].map(|axis| 0.375 * third[axis] + 0.75 * second[axis] - 0.125 * first[axis])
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
        let at = place_of(world, name);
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
    let at = place_of(world, name);
    pick::has_selection_color(world, at, true);
    if name != "spline curve" {
        let curve = far_curve(world);
        pick::has_selection_color(world, curve, false);
    }
}

/// The view shows the handle line, or it does not.
///
/// # Example
/// `handle_pick::is_drawn(world, false)`
pub(super) fn is_drawn(world: &mut BddWorld, shown: bool) {
    let places = on_line(world);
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
