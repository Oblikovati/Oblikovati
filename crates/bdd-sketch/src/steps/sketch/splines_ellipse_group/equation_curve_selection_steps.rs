// SPDX-License-Identifier: GPL-2.0-only
//! Selection of an equation curve in the live window (equation-curve-20 to -22) (#4306, #4430).

use super::super::{
    dimensions_group::annotation,
    format_text_group::curve_format,
    pick::{self, Target},
    primitives_group::rect_tool,
    trace,
};
use super::{common, equation_pick, equation_tool};
use crate::{steps::expect, world::BddWorld};
use cucumber::{given, then, when};

/// The middle of the diagonal curve, where the line of the scenario crosses it, in centimeters.
const CROSSING: [f64; 2] = [1.0, 1.0];
/// The ends of the crossing line, in millimeters.
const LINE: [[f64; 2]; 2] = [[0.0, 20.0], [20.0, 0.0]];
/// The middle of the turned rectangle, in millimeters, and its angle, in degrees.
const MIDDLE: [f64; 2] = [0.0, -9.0];
const TURN: f64 = 20.0;
/// A place on a side, away from its middle, in millimeters.
const ON_SIDE: f64 = 1.5;
/// A place on the crossing line, away from the crossing, in centimeters.
const ON_LINE: [f64; 2] = [0.4, 1.6];

#[given(
    "the user creates a Cartesian parametric equation curve with x(t)=20*t and y(t)=20*t over t=0 to 1"
)]
#[given(
    "the user creates a separate Cartesian parametric equation curve with x(t)=20*t and y(t)=20*t over t=0 to 1"
)]
fn create_diagonal_curve(world: &mut BddWorld) {
    equation_tool::create_diagonal(world);
}

#[given("no sketch command is active and the Parallel glyph is visible")]
fn ready_with_parallel_glyph(world: &mut BddWorld) {
    equation_pick::ready(world);
    show_glyphs(world);
    expect::text_shown(world, &[equation_pick::RELATION]);
}

fn show_glyphs(world: &mut BddWorld) {
    common::tap_key_step(world, "F8");
    expect::constraint_glyphs(world, true);
}

#[given("no sketch creation tool is active")]
#[given("no sketch command is active and the equation curve and dimension are separately pickable")]
#[given(
    "no sketch command is active and the curve body and dimension annotation are separately pickable"
)]
#[given("no sketch command is active and the ordinary equation curve body is separately pickable")]
#[given("its t=1 endpoint is unobstructed and no sketch command is active")]
fn no_command_active(world: &mut BddWorld) {
    equation_pick::ready(world);
}

#[when("the user points at an unobstructed interior portion of the equation curve")]
fn point_at_curve(world: &mut BddWorld) {
    let at = equation_pick::body(world);
    pick::hover(world, at);
}

/// The view shows the curve below the pointer in the color of the selection, but nothing is
/// selected.
#[then("the entire equation curve is highlighted in the preselection color")]
fn curve_is_preselected(world: &mut BddWorld) {
    expect::selected(world, 0);
    equation_pick::is_below_pointer(world);
}

#[when("the user right-clicks the highlighted curve to open its context menu")]
fn right_click_curve(world: &mut BddWorld) {
    let at = equation_pick::body(world);
    curve_format::open_menu(world, at);
}

#[then("the entire equation curve is shown in the selection color")]
#[then("the equation curve is shown in the selection color")]
fn curve_is_selected(world: &mut BddWorld) {
    equation_pick::is_only_selection(world);
}

#[then("the context commands include Edit Equation Curve, Construction, and Display Curvature")]
fn menu_has_curve_commands(world: &mut BddWorld) {
    for row in ["Edit Equation Curve", "Construction", "Display Curvature"] {
        curve_format::row_is_offered(world, row);
    }
}

#[then("the context commands include Delete and Copy")]
fn menu_has_delete_and_copy(world: &mut BddWorld) {
    for row in ["Delete", "Copy"] {
        curve_format::row_is_offered(world, row);
    }
}

#[when("the user clicks the unobstructed t=1 endpoint of the equation curve")]
#[when("the user clicks that endpoint")]
fn click_end(world: &mut BddWorld) {
    let at = equation_pick::end(world);
    pick::click(world, at);
}

#[when("opens the selection candidate list")]
fn open_candidates(world: &mut BddWorld) {
    pick::chooser_open(world);
}

#[then("the candidate list contains Point and Curve for the active sketch")]
#[then("the list offers Point followed by Curve in the active sketch")]
fn candidates_are_point_and_curve(world: &mut BddWorld) {
    pick::chooser_lists(world, &["Point", "Curve"]);
}

#[given("a separate sketch line crosses an interior portion of that equation curve")]
fn add_crossing_line(world: &mut BddWorld) {
    common::seed_line(world, LINE[0], LINE[1]);
    expect::sketch_has(world, "line", 1);
}

#[when("the user clicks the crossing and opens the selection candidate list")]
fn click_crossing(world: &mut BddWorld) {
    pick::click(world, Target::At(CROSSING));
    pick::chooser_open(world);
}

#[then("the candidate list contains two Curve entries for the active sketch")]
fn candidates_are_two_curves(world: &mut BddWorld) {
    assert_eq!(
        pick::candidate_count(world, "Curve"),
        2,
        "curves in the list"
    );
}

#[when("the user chooses the candidate corresponding to the equation curve")]
fn choose_equation_curve(world: &mut BddWorld) {
    equation_pick::choose_of_two(world, Target::At(CROSSING));
}

#[then("the crossing sketch line is not selected")]
fn line_is_not_selected(world: &mut BddWorld) {
    expect::selected(world, 1);
    pick::has_selection_color(world, ON_LINE, false);
}

fn draw_rectangle(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
    rect_tool::draw_typed(world, rect_tool::TWO_POINT, &["10", "6"]);
    rect_tool::leave(world);
}

#[given(
    "the user creates and edits a planar sketch containing a rectangle with geometric constraints"
)]
fn sketch_with_related_rectangle(world: &mut BddWorld) {
    draw_rectangle(world);
}

/// A corner of the turned rectangle, in millimeters. A side along an axis gets a Horizontal or a
/// Vertical relation, and then a Parallel relation is redundant.
fn turned_corner([along, across]: [f64; 2]) -> [f64; 2] {
    let (sin, cos) = TURN.to_radians().sin_cos();
    let [x, y] = MIDDLE;
    [
        x + along * cos - across * sin,
        y + along * sin + across * cos,
    ]
}

#[given(
    "the user creates and edits a planar sketch containing a rectangle with a Parallel relation between opposite sides"
)]
fn sketch_with_parallel_sides(world: &mut BddWorld) {
    let corners = [[-5.0, -3.0], [-5.0, 3.0], [5.0, 3.0], [5.0, -3.0]].map(turned_corner);
    for side in [[0, 1], [2, 3], [1, 2], [3, 0]] {
        common::seed_line(world, corners[side[0]], corners[side[1]]);
    }
    pick::look_at_sketch(world);
    common::invoke_tool(world, "Sketch.Parallel");
    for along in [-5.0, 5.0] {
        let at = turned_corner([along, ON_SIDE]);
        pick::click(world, Target::At(at.map(|size| size / 10.0)));
    }
    rect_tool::leave(world);
}

#[given(
    "the user creates and edits a planar sketch containing a rectangle with a visible linear dimension"
)]
fn sketch_with_dimensioned_rectangle(world: &mut BddWorld) {
    draw_rectangle(world);
    annotation::shown(world, &[equation_pick::SIZE]);
}

#[given(
    "the user creates and edits a planar sketch containing a Cartesian parametric equation curve with x(t)=20*t and y(t)=20*t over t=0 to 1"
)]
fn sketch_with_diagonal_curve(world: &mut BddWorld) {
    equation_tool::create_diagonal(world);
}

#[given("no sketch command is active and geometric constraint glyphs are visible")]
fn ready_with_glyphs(world: &mut BddWorld) {
    equation_pick::ready(world);
    show_glyphs(world);
}

#[given(
    "the user selects the equation curve using the Curve candidate at its unobstructed endpoint"
)]
fn select_curve_at_end(world: &mut BddWorld) {
    pick::look_at_curves(world);
    equation_pick::choose_at_end(world, "Curve");
    equation_pick::is_only_selection(world);
    // The rectangle and the curve are the start of what the scenario compares.
    trace::note_start(world);
}
