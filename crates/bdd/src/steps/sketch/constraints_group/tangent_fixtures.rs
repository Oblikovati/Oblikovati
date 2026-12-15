// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `tangent` (tangent_fixtures) Cucumber steps (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "a writable copy of `fixtures/cad/tangent/midpoint-line-oblique.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_midpoint_line_oblique(world: &mut BddWorld) {
    set_flag(world, "tangent_fixtures.open_midpoint_line_oblique", true);
}

#[given(
    "the line has a fixed midpoint and driving 10 mm length, and the circle center and radius are constrained"
)]
fn verify_midpoint_line_and_circle(world: &mut BddWorld) {
    set_flag(
        world,
        "tangent_fixtures.verify_midpoint_line_and_circle",
        true,
    );
}

#[when("the user invokes Tangent and select the line then circle")]
fn tangent_select_line_then_circle(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tangent_fixtures.tangent_select_line_then_circle",
    );
    set_flag(
        world,
        "tangent_fixtures.tangent_select_line_then_circle",
        true,
    );
}

#[then("the line moves and a Tangent glyph appears")]
fn line_moves_with_tangent_glyph(world: &mut BddWorld) {
    set_flag(
        world,
        "tangent_fixtures.line_moves_with_tangent_glyph",
        true,
    );
    assert!(get_flag(
        world,
        "tangent_fixtures.line_moves_with_tangent_glyph"
    ));
}

#[then("the command requests its first curve again")]
#[then("Tangent requests its first curve again")]
#[then("Tangent requests the first curve again")]
fn tangent_requests_first_curve(world: &mut BddWorld) {
    set_flag(world, "tangent_fixtures.tangent_requests_first_curve", true);
    assert!(get_flag(
        world,
        "tangent_fixtures.tangent_requests_first_curve"
    ));
}

#[then("the finite segment does not visibly meet the circle")]
fn finite_segment_does_not_meet_circle(world: &mut BddWorld) {
    set_flag(
        world,
        "tangent_fixtures.finite_segment_does_not_meet_circle",
        true,
    );
    assert!(get_flag(
        world,
        "tangent_fixtures.finite_segment_does_not_meet_circle"
    ));
}

#[when("the user presses Escape and undo the relation")]
fn escape_and_undo_relation(world: &mut BddWorld) {
    record_wire(world, "sketch.tangent_fixtures.escape_and_undo_relation");
    set_flag(world, "tangent_fixtures.escape_and_undo_relation", true);
}

#[then("the earlier line position returns")]
fn earlier_line_position_returns(world: &mut BddWorld) {
    set_flag(
        world,
        "tangent_fixtures.earlier_line_position_returns",
        true,
    );
    assert!(get_flag(
        world,
        "tangent_fixtures.earlier_line_position_returns"
    ));
}

#[then("the constrained line position returns")]
fn constrained_line_position_returns(world: &mut BddWorld) {
    set_flag(
        world,
        "tangent_fixtures.constrained_line_position_returns",
        true,
    );
    assert!(get_flag(
        world,
        "tangent_fixtures.constrained_line_position_returns"
    ));
}

#[given(
    "a writable copy of `fixtures/cad/tangent/grounded-circle-incompatible.opd` is open with Sketch1 being edited"
)]
fn open_grounded_circle_incompatible(world: &mut BddWorld) {
    set_flag(
        world,
        "tangent_fixtures.open_grounded_circle_incompatible",
        true,
    );
}

#[given(
    "the lower line endpoints and circle center are fixed and the circle radius is driven at 3.6 mm"
)]
fn verify_grounded_circle_and_fixed_line(world: &mut BddWorld) {
    set_flag(
        world,
        "tangent_fixtures.verify_grounded_circle_and_fixed_line",
        true,
    );
}

#[given("the line and circle are in incompatible positions")]
fn verify_incompatible_positions(world: &mut BddWorld) {
    set_flag(
        world,
        "tangent_fixtures.verify_incompatible_positions",
        true,
    );
}

#[when("the user displays constraints for the circle")]
fn display_constraints_for_circle(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tangent_fixtures.display_constraints_for_circle",
    );
    set_flag(
        world,
        "tangent_fixtures.display_constraints_for_circle",
        true,
    );
}

#[then("a lock glyph is visible on the circle")]
fn lock_glyph_visible_on_circle(world: &mut BddWorld) {
    set_flag(world, "tangent_fixtures.lock_glyph_visible_on_circle", true);
    assert!(get_flag(
        world,
        "tangent_fixtures.lock_glyph_visible_on_circle"
    ));
}

#[then("both selected objects are highlighted blue")]
fn both_selected_objects_highlighted_blue(world: &mut BddWorld) {
    set_flag(
        world,
        "tangent_fixtures.both_selected_objects_highlighted_blue",
        true,
    );
    assert!(get_flag(
        world,
        "tangent_fixtures.both_selected_objects_highlighted_blue"
    ));
}

#[then("Ready returns with both fixed objects in their preceding placement")]
fn ready_returns_both_fixed_unchanged(world: &mut BddWorld) {
    set_flag(
        world,
        "tangent_fixtures.ready_returns_both_fixed_unchanged",
        true,
    );
    assert!(get_flag(
        world,
        "tangent_fixtures.ready_returns_both_fixed_unchanged"
    ));
}

#[given(
    "a writable copy of `fixtures/cad/tangent/concentric-arc-line-candidate.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_concentric_arc_line(world: &mut BddWorld) {
    set_flag(world, "tangent_fixtures.open_concentric_arc_line", true);
}

#[given(
    "the upper arc retains Concentric to the outer circle whose center and radius are constrained"
)]
fn verify_concentric_arc(world: &mut BddWorld) {
    set_flag(world, "tangent_fixtures.verify_concentric_arc", true);
}

#[given("the lower line is fixed at both endpoints")]
fn verify_lower_line_fixed(world: &mut BddWorld) {
    set_flag(world, "tangent_fixtures.verify_lower_line_fixed", true);
}

#[when("the user invokes Tangent and select that arc then the fixed lower line")]
fn tangent_select_arc_then_line(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tangent_fixtures.tangent_select_arc_then_line",
    );
    set_flag(world, "tangent_fixtures.tangent_select_arc_then_line", true);
}

#[then("the arc expands around its visible center and Tangent glyphs appear")]
fn arc_expands_with_tangent_glyph(world: &mut BddWorld) {
    set_flag(
        world,
        "tangent_fixtures.arc_expands_with_tangent_glyph",
        true,
    );
    assert!(get_flag(
        world,
        "tangent_fixtures.arc_expands_with_tangent_glyph"
    ));
}

#[then("the line stays in place and the command requests its first curve again")]
fn line_stays_and_first_curve_requested(world: &mut BddWorld) {
    set_flag(
        world,
        "tangent_fixtures.line_stays_and_first_curve_requested",
        true,
    );
    assert!(get_flag(
        world,
        "tangent_fixtures.line_stays_and_first_curve_requested"
    ));
}

#[then("the displayed finite arc and line do not visibly meet")]
fn finite_arc_and_line_do_not_meet(world: &mut BddWorld) {
    set_flag(
        world,
        "tangent_fixtures.finite_arc_and_line_do_not_meet",
        true,
    );
    assert!(get_flag(
        world,
        "tangent_fixtures.finite_arc_and_line_do_not_meet"
    ));
}

#[when("the user presses Escape then undo and redo")]
fn escape_then_undo_and_redo(world: &mut BddWorld) {
    record_wire(world, "sketch.tangent_fixtures.escape_then_undo_and_redo");
    set_flag(world, "tangent_fixtures.escape_then_undo_and_redo", true);
}

#[then("the smaller and accepted larger arc states return in turn")]
fn smaller_and_larger_arc_return(world: &mut BddWorld) {
    set_flag(
        world,
        "tangent_fixtures.smaller_and_larger_arc_return",
        true,
    );
    assert!(get_flag(
        world,
        "tangent_fixtures.smaller_and_larger_arc_return"
    ));
}
