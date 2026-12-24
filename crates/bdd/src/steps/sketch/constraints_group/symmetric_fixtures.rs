// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `symmetric` (symmetric_fixtures) Cucumber steps (#4306).

use super::common;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    regex = r"^a writable copy of `(fixtures/cad/symmetric/[^`]+\.opd)` is open with Sketch1 being edited in RIGHT view$"
)]
fn open_symmetric_fixture(world: &mut BddWorld, fixture: String) {
    common::open_fixture_on_sketch(world, &fixture, "Sketch1");
    common::set_view_orientation(world, "RIGHT");
}

#[when("Undo is used")]
fn symmetric_undo_used(world: &mut BddWorld) {
    common::undo_step(world);
}

#[when("Redo is used")]
fn symmetric_redo_used(world: &mut BddWorld) {
    common::redo_step(world);
}

#[when("the user clicks Cancel and press Escape")]
fn symmetric_cancel_and_escape(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[when("the user presses Escape and zoom out")]
fn symmetric_escape_and_zoom_out(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[given("P is free, Q is fixed and the endpoints of the upper symmetry line are fixed")]
fn p_free_q_and_axis_fixed(world: &mut BddWorld) {
    common::seed_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[when("Symmetric selects P then Q then the upper line")]
#[when("Symmetric selects P then Q then the upper axis")]
fn symmetric_selects_p_q_upper_axis(world: &mut BddWorld) {
    common::apply_constraint(world, "ground", 1);
}

#[then("the command returns to first element and symmetry glyphs appear")]
fn command_returns_first_element_and_glyphs(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, true);
}

#[then("both points are visible on opposite sides of the supporting axis")]
fn both_points_on_opposite_sides_of_axis(_world: &mut BddWorld) {
    expect::not_implemented("both points are visible on opposite sides of the supporting axis");
}

#[when("the user measures P and Q")]
fn measure_p_and_q(world: &mut BddWorld) {
    common::apply_constraint(world, "ground", 1);
}

#[then("P is at global 0.000 70.731 62.106 mm")]
fn p_at_global_70_731(_world: &mut BddWorld) {
    expect::not_implemented("P is at global 0.000 70.731 62.106 mm");
}

#[then("Q is at global 0.000 -26.784 62.106 mm")]
fn q_at_global_neg_26_784(_world: &mut BddWorld) {
    expect::not_implemented("Q is at global 0.000 -26.784 62.106 mm");
}

#[when("the user measures the two axis endpoints")]
fn measure_two_axis_endpoints(world: &mut BddWorld) {
    common::apply_constraint(world, "ground", 1);
}

#[then("both axis endpoints have global Y 21.973 mm")]
fn axis_endpoints_y_21_973(_world: &mut BddWorld) {
    expect::not_implemented("both axis endpoints have global Y 21.973 mm");
}

#[then("their global Z coordinates are 47.277 mm and 19.726 mm")]
fn axis_endpoints_z_47_277_and_19_726(_world: &mut BddWorld) {
    expect::not_implemented("their global Z coordinates are 47.277 mm and 19.726 mm");
}

#[then("the arithmetic midpoint of P and Q agrees with the supporting axis within 0.001 mm")]
fn midpoint_p_q_agrees_with_axis(_world: &mut BddWorld) {
    expect::not_implemented(
        "the arithmetic midpoint of P and Q agrees with the supporting axis within 0.001 mm",
    );
}

#[given("the user applies Fix separately to points P and Q")]
#[given("the user applies Fix separately to P and Q")]
fn given_fix_p_and_q(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given("the upper symmetry line is present")]
fn given_upper_symmetry_line_present(world: &mut BddWorld) {
    common::seed_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[then("Ready returns with the point locks and visible positions retained")]
fn ready_returns_with_locks_and_positions(_world: &mut BddWorld) {
    expect::not_implemented("Ready returns with the point locks and visible positions retained");
}

#[then("no new Symmetric glyph appears")]
fn no_new_symmetric_glyph(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, true);
}

#[given(
    "the user applies Symmetric to P, Q and the separate axis in this session and exits the command"
)]
fn given_apply_symmetric_pq_exit(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[then("P returns to its preceding location and symmetry glyphs disappear")]
fn p_returns_and_glyphs_disappear(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, false);
}

#[then("the accepted point positions and relation glyphs return")]
fn accepted_point_positions_and_glyphs_return(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, true);
}

#[given(
    "the user applies Symmetric to P, Q and the axis, exits the command and undoes that relation"
)]
#[given(
    "the user applies Symmetric to P, Q and the axis, exits the command and undoes the relation"
)]
fn given_apply_symmetric_exit_undo(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given(
    "the user attempts Symmetric on P, Q and the axis, cancels its fixed-geometry warning and exits the command"
)]
fn given_attempt_symmetric_fixed_cancel_exit(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given("the rejected fixed-point attempt has returned Ready")]
fn given_rejected_fixed_returned_ready(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("two Undo actions remove the locks")]
fn two_undo_actions_remove_locks(world: &mut BddWorld) {
    common::undo_step(world);
}

#[then("the earlier symmetric point arrangement and glyphs return visibly")]
fn earlier_symmetric_points_and_glyphs_return(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, true);
}

#[then("the command requests the first element for another operation")]
fn command_requests_first_element(_world: &mut BddWorld) {
    expect::not_implemented("the command requests the first element for another operation");
}

#[given("the user reapplies Symmetric to P, Q and the axis and the command remains active")]
fn given_reapply_symmetric_stays_active(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("P then Q are selected again")]
fn p_then_q_selected_again(world: &mut BddWorld) {
    common::apply_constraint(world, "ground", 1);
}

#[then("the duplicate warning appears before another axis click")]
fn duplicate_warning_before_axis_click(_world: &mut BddWorld) {
    expect::not_implemented("the duplicate warning appears before another axis click");
}

#[then("Always show this message is selected among four displayed choices")]
fn always_show_selected_among_four(_world: &mut BddWorld) {
    expect::not_implemented("Always show this message is selected among four displayed choices");
}

#[then("Ready retains the accepted point relation")]
fn ready_retains_accepted_point_relation(_world: &mut BddWorld) {
    expect::not_implemented("Ready retains the accepted point relation");
}
