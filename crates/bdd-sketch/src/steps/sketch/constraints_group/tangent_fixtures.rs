// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `tangent` (tangent_fixtures) Cucumber steps (#4306).

use super::{common, relation_tool, tangent_contact};
use crate::steps::expect;
use crate::steps::sketch::dimensions_group::{line_tool, round_tool};
use crate::steps::sketch::pick::{self, Target};
use crate::steps::sketch::shared_asserts::distance;
use crate::steps::sketch::{relation_checks, trace, widget_state};
use crate::world::BddWorld;
use cucumber::{given, then, when};

/// The radius of the circle in the two fixtures with a circle that cannot move.
const CIRCLE_RADIUS_CM: f64 = 0.36;

#[given(
    "a writable copy of `fixtures/cad/tangent/midpoint-line-oblique.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_midpoint_line_oblique(world: &mut BddWorld) {
    common::open_sketch_fixture(world, "fixtures/cad/tangent/midpoint-line-oblique.opd");
}

#[given(
    "the line has a fixed midpoint and driving 10 mm length, and the circle center and radius are constrained"
)]
fn verify_midpoint_line_and_circle(world: &mut BddWorld) {
    line_tool::is_long(world, 0, 10.0);
    relation_checks::relation_count(world, "midpoint", 1);
    relation_checks::relation_count(world, "fix", 2);
    relation_checks::relation_count(world, "tangent", 0);
}

#[when("the user invokes Tangent and select the line then circle")]
fn tangent_select_line_then_circle(world: &mut BddWorld) {
    let targets = relation_tool::line_and_circle(world);
    relation_tool::select(world, "Tangent", &targets);
}

#[then("the line moves and a Tangent glyph appears")]
fn line_moves_with_tangent_glyph(world: &mut BddWorld) {
    trace::has_moved(world, 1);
    relation_tool::marks_appear(world, "Tangent", 1);
    tangent_contact::line_touches(world, "circle");
}

#[then("the command requests its first curve again")]
#[then("Tangent requests its first curve again")]
#[then("Tangent requests the first curve again")]
fn tangent_requests_first_curve(world: &mut BddWorld) {
    relation_tool::asks_first(world);
}

#[then("the finite segment does not visibly meet the circle")]
fn finite_segment_does_not_meet_circle(world: &mut BddWorld) {
    let [from, to] = line_tool::ends(world, 0);
    let center = relation_tool::center_of(world, "circle");
    assert!(
        distance_to_segment(center, [from, to]) > CIRCLE_RADIUS_CM + 1.0e-3,
        "line: expected it away from the circle at {center:?}, got {from:?} to {to:?} (cm)"
    );
}

#[when("the user presses Escape and undo the relation")]
fn escape_and_undo_relation(world: &mut BddWorld) {
    round_tool::leave(world);
    common::undo_step(world);
}

#[then("the earlier line position returns")]
fn earlier_line_position_returns(world: &mut BddWorld) {
    trace::is_reverted(world);
}

#[then("the constrained line position returns")]
fn constrained_line_position_returns(world: &mut BddWorld) {
    trace::came_back(world);
}

#[given(
    "a writable copy of `fixtures/cad/tangent/grounded-circle-incompatible.opd` is open with Sketch1 being edited"
)]
fn open_grounded_circle_incompatible(world: &mut BddWorld) {
    common::open_sketch_fixture(
        world,
        "fixtures/cad/tangent/grounded-circle-incompatible.opd",
    );
}

#[given(
    "the lower line endpoints and circle center are fixed and the circle radius is driven at 3.6 mm"
)]
fn verify_grounded_circle_and_fixed_line(world: &mut BddWorld) {
    round_tool::has_radius(world, "circle", 3.6);
    relation_checks::relation_count(world, "fix", 2);
    relation_checks::relation_count(world, "ground", 1);
}

#[given("the line and circle are in incompatible positions")]
fn verify_incompatible_positions(world: &mut BddWorld) {
    let ends = line_tool::ends(world, 0);
    let gap = distance_to_segment(relation_tool::center_of(world, "circle"), ends);
    assert!(
        (gap - CIRCLE_RADIUS_CM).abs() > 1.0e-3,
        "line: expected it not tangent to the circle, got the distance {gap} cm to its center"
    );
    pick::look_at_sketch(world);
    // The question shades the view, thus the color of the background comes from before it.
    pick::note_background(world, ends[0]);
}

#[when("the user displays constraints for the circle")]
fn display_constraints_for_circle(world: &mut BddWorld) {
    common::tap_key_step(world, "F8");
}

#[then("a lock glyph is visible on the circle")]
fn lock_glyph_visible_on_circle(world: &mut BddWorld) {
    // Two locks hold the line, and the third one stands on the circle.
    widget_state::label_count(world, "Fix constraint", 3);
}

#[then("both selected objects are highlighted blue")]
fn both_selected_objects_highlighted_blue(world: &mut BddWorld) {
    let [from, to] = line_tool::ends(world, 0);
    // The last click left its cue on the circle, and the question is on the other side.
    let on_line = [0, 1].map(|axis| from[axis] * 0.8 + to[axis] * 0.2);
    let [x, y] = relation_tool::center_of(world, "circle");
    let part = CIRCLE_RADIUS_CM / f64::sqrt(2.0);
    for place in [on_line, [x + part, y - part]] {
        pick::has_selection_tint(world, place);
    }
}

#[then("Ready returns with both fixed objects in their preceding placement")]
fn ready_returns_both_fixed_unchanged(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    trace::is_unchanged(world);
}

#[given(
    "a writable copy of `fixtures/cad/tangent/concentric-arc-line-candidate.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_concentric_arc_line(world: &mut BddWorld) {
    common::open_sketch_fixture(
        world,
        "fixtures/cad/tangent/concentric-arc-line-candidate.opd",
    );
}

#[given(
    "the upper arc retains Concentric to the outer circle whose center and radius are constrained"
)]
fn verify_concentric_arc(world: &mut BddWorld) {
    relation_checks::relation_count(world, "concentric", 1);
    round_tool::has_radius(world, "circle", 3.6);
}

#[given("the lower line is fixed at both endpoints")]
fn verify_lower_line_fixed(world: &mut BddWorld) {
    relation_checks::relation_count(world, "fix", 3);
}

#[when("the user invokes Tangent and select that arc then the fixed lower line")]
fn tangent_select_arc_then_line(world: &mut BddWorld) {
    let line = line_tool::curve(world, 0);
    relation_tool::select(world, "Tangent", &[Target::ArcNearStart, line]);
}

#[then("the arc expands around its visible center and Tangent glyphs appear")]
fn arc_expands_with_tangent_glyph(world: &mut BddWorld) {
    trace::has_moved(world, 1);
    expect::sketch_has(world, "arc", 1);
    tangent_contact::arc_is_larger(world);
    tangent_contact::line_touches(world, "arc");
    relation_tool::marks_appear(world, "Tangent", 1);
}

#[then("the line stays in place and the command requests its first curve again")]
fn line_stays_and_first_curve_requested(world: &mut BddWorld) {
    trace::has_moved(world, 1);
    relation_tool::asks_first(world);
}

#[then("the displayed finite arc and line do not visibly meet")]
fn finite_arc_and_line_do_not_meet(world: &mut BddWorld) {
    let [from, to] = line_tool::ends(world, 0);
    let center = relation_tool::center_of(world, "arc");
    let radius = 0.3;
    assert!(
        distance_to_segment(center, [from, to]) > radius + 1.0e-3,
        "line: expected it away from the arc at {center:?}, got {from:?} to {to:?} (cm)"
    );
}

#[when("the user presses Escape then undo and redo")]
fn escape_then_undo_and_redo(world: &mut BddWorld) {
    round_tool::leave(world);
    common::undo_step(world);
    trace::is_reverted(world);
    common::redo_step(world);
}

#[then("the smaller and accepted larger arc states return in turn")]
fn smaller_and_larger_arc_return(world: &mut BddWorld) {
    trace::came_back(world);
}

/// The distance from `at` to the nearest place on the segment, in centimeters.
fn distance_to_segment(at: [f64; 2], [from, to]: [[f64; 2]; 2]) -> f64 {
    let along = [to[0] - from[0], to[1] - from[1]];
    let length = along[0] * along[0] + along[1] * along[1];
    let part = (at[0] - from[0]) * along[0] + (at[1] - from[1]) * along[1];
    let part = (part / length).clamp(0.0, 1.0);
    distance(at, [from[0] + part * along[0], from[1] + part * along[1]])
}
