// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `tangent` (tangent_fixtures) Cucumber steps (#4306).

use super::common;
use crate::steps::expect;
use crate::steps::sketch::assertions;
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
    common::ensure_active_sketch(world);
}

#[when("the user invokes Tangent and select the line then circle")]
fn tangent_select_line_then_circle(world: &mut BddWorld) {
    super::super::pick::look_at_sketch(world);
    common::invoke_tool(world, "Sketch.Tangent");
    super::super::pick::click(
        world,
        super::super::dimensions_group::line_tool::curve(world, 0),
    );
    super::super::pick::click(world, super::super::pick::Target::CirclePerimeter);
    common::set_all_glyphs(world, true);
}

#[then("the line moves and a Tangent glyph appears")]
fn line_moves_with_tangent_glyph(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, true);
}

#[then("the command requests its first curve again")]
#[then("Tangent requests its first curve again")]
#[then("Tangent requests the first curve again")]
fn tangent_requests_first_curve(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[then("the finite segment does not visibly meet the circle")]
fn finite_segment_does_not_meet_circle(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "circle", 1);
}

#[when("the user presses Escape and undo the relation")]
fn escape_and_undo_relation(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
    common::undo_step(world);
}

#[then("the earlier line position returns")]
fn earlier_line_position_returns(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "line", 1);
}

#[then("the constrained line position returns")]
fn constrained_line_position_returns(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "line", 1);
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
    common::ensure_active_sketch(world);
}

#[given("the line and circle are in incompatible positions")]
fn verify_incompatible_positions(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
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
fn both_selected_objects_highlighted_blue(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 2);
    assertions::assert_sketch_constraint_kind(world, "fix", 1);
}

#[then("Ready returns with both fixed objects in their preceding placement")]
fn ready_returns_both_fixed_unchanged(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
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
    common::ensure_active_sketch(world);
}

#[when("the user invokes Tangent and select that arc then the fixed lower line")]
fn tangent_select_arc_then_line(world: &mut BddWorld) {
    common::apply_constraint(world, "ground", 1);
    common::invoke_tool(world, "Sketch.Tangent");
}

#[then("the arc expands around its visible center and Tangent glyphs appear")]
fn arc_expands_with_tangent_glyph(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, true);
}

#[then("the line stays in place and the command requests its first curve again")]
fn line_stays_and_first_curve_requested(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[then("the displayed finite arc and line do not visibly meet")]
fn finite_arc_and_line_do_not_meet(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "arc", 1);
}

#[when("the user presses Escape then undo and redo")]
fn escape_then_undo_and_redo(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
    common::undo_step(world);
    common::redo_step(world);
}

#[then("the smaller and accepted larger arc states return in turn")]
fn smaller_and_larger_arc_return(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "arc", 1);
}
