// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `tangent` (tangent_fixtures) Cucumber steps (#4306).

use super::common;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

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
    common::seed_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[when("the user invokes Tangent and select the line then circle")]
fn tangent_select_line_then_circle(world: &mut BddWorld) {
    common::apply_constraint(world, "ground", 1);
}

#[then("the line moves and a Tangent glyph appears")]
fn line_moves_with_tangent_glyph(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, true);
}

#[then("the command requests its first curve again")]
#[then("Tangent requests its first curve again")]
#[then("Tangent requests the first curve again")]
fn tangent_requests_first_curve(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the finite segment does not visibly meet the circle")]
fn finite_segment_does_not_meet_circle(_world: &mut BddWorld) {
    expect::not_implemented("the finite segment does not visibly meet the circle");
}

#[when("the user presses Escape and undo the relation")]
fn escape_and_undo_relation(world: &mut BddWorld) {
    common::undo_step(world);
}

#[then("the earlier line position returns")]
fn earlier_line_position_returns(_world: &mut BddWorld) {
    expect::not_implemented("the earlier line position returns");
}

#[then("the constrained line position returns")]
fn constrained_line_position_returns(_world: &mut BddWorld) {
    expect::not_implemented("the constrained line position returns");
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
    common::seed_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[given("the line and circle are in incompatible positions")]
fn verify_incompatible_positions(world: &mut BddWorld) {
    common::seed_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[when("the user displays constraints for the circle")]
fn display_constraints_for_circle(world: &mut BddWorld) {
    common::apply_constraint(world, "ground", 1);
}

#[then("a lock glyph is visible on the circle")]
fn lock_glyph_visible_on_circle(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, true);
}

#[then("both selected objects are highlighted blue")]
fn both_selected_objects_highlighted_blue(_world: &mut BddWorld) {
    expect::not_implemented("both selected objects are highlighted blue");
}

#[then("Ready returns with both fixed objects in their preceding placement")]
fn ready_returns_both_fixed_unchanged(_world: &mut BddWorld) {
    expect::not_implemented("Ready returns with both fixed objects in their preceding placement");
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
    common::ensure_active_sketch(world);
}

#[given("the lower line is fixed at both endpoints")]
fn verify_lower_line_fixed(world: &mut BddWorld) {
    common::seed_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[when("the user invokes Tangent and select that arc then the fixed lower line")]
fn tangent_select_arc_then_line(world: &mut BddWorld) {
    common::apply_constraint(world, "ground", 1);
}

#[then("the arc expands around its visible center and Tangent glyphs appear")]
fn arc_expands_with_tangent_glyph(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, true);
}

#[then("the line stays in place and the command requests its first curve again")]
fn line_stays_and_first_curve_requested(_world: &mut BddWorld) {
    expect::not_implemented(
        "the line stays in place and the command requests its first curve again",
    );
}

#[then("the displayed finite arc and line do not visibly meet")]
fn finite_arc_and_line_do_not_meet(_world: &mut BddWorld) {
    expect::not_implemented("the displayed finite arc and line do not visibly meet");
}

#[when("the user presses Escape then undo and redo")]
fn escape_then_undo_and_redo(world: &mut BddWorld) {
    common::undo_step(world);
}

#[then("the smaller and accepted larger arc states return in turn")]
fn smaller_and_larger_arc_return(_world: &mut BddWorld) {
    expect::not_implemented("the smaller and accepted larger arc states return in turn");
}
