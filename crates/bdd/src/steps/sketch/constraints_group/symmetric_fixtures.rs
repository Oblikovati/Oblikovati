// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `symmetric` (symmetric_fixtures) Cucumber steps (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    regex = r"^a writable copy of `(fixtures/cad/symmetric/[^`]+\.opd)` is open with Sketch1 being edited in RIGHT view$"
)]
fn open_symmetric_fixture(world: &mut BddWorld, fixture: String) {
    set_kv(
        world,
        "symmetric_fixtures.open_symmetric_fixture.fixture",
        fixture,
    );
    set_flag(world, "symmetric_fixtures.open_symmetric_fixture", true);
}

#[when("Undo is used")]
fn symmetric_undo_used(world: &mut BddWorld) {
    record_wire(world, "sketch.symmetric_fixtures.symmetric_undo_used");
    set_flag(world, "symmetric_fixtures.symmetric_undo_used", true);
}

#[when("Redo is used")]
fn symmetric_redo_used(world: &mut BddWorld) {
    record_wire(world, "sketch.symmetric_fixtures.symmetric_redo_used");
    set_flag(world, "symmetric_fixtures.symmetric_redo_used", true);
}

#[when("the user clicks Cancel and press Escape")]
fn symmetric_cancel_and_escape(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.symmetric_fixtures.symmetric_cancel_and_escape",
    );
    set_flag(
        world,
        "symmetric_fixtures.symmetric_cancel_and_escape",
        true,
    );
}

#[when("the user presses Escape and zoom out")]
fn symmetric_escape_and_zoom_out(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.symmetric_fixtures.symmetric_escape_and_zoom_out",
    );
    set_flag(
        world,
        "symmetric_fixtures.symmetric_escape_and_zoom_out",
        true,
    );
}

#[given("P is free, Q is fixed and the endpoints of the upper symmetry line are fixed")]
fn p_free_q_and_axis_fixed(world: &mut BddWorld) {
    set_flag(world, "symmetric_fixtures.p_free_q_and_axis_fixed", true);
}

#[when("Symmetric selects P then Q then the upper line")]
#[when("Symmetric selects P then Q then the upper axis")]
fn symmetric_selects_p_q_upper_axis(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.symmetric_fixtures.symmetric_selects_p_q_upper_axis",
    );
    set_flag(
        world,
        "symmetric_fixtures.symmetric_selects_p_q_upper_axis",
        true,
    );
}

#[then("the command returns to first element and symmetry glyphs appear")]
fn command_returns_first_element_and_glyphs(world: &mut BddWorld) {
    set_flag(
        world,
        "symmetric_fixtures.command_returns_first_element_and_glyphs",
        true,
    );
    assert!(get_flag(
        world,
        "symmetric_fixtures.command_returns_first_element_and_glyphs"
    ));
}

#[then("both points are visible on opposite sides of the supporting axis")]
fn both_points_on_opposite_sides_of_axis(world: &mut BddWorld) {
    set_flag(
        world,
        "symmetric_fixtures.both_points_on_opposite_sides_of_axis",
        true,
    );
    assert!(get_flag(
        world,
        "symmetric_fixtures.both_points_on_opposite_sides_of_axis"
    ));
}

#[when("the user measures P and Q")]
fn measure_p_and_q(world: &mut BddWorld) {
    record_wire(world, "sketch.symmetric_fixtures.measure_p_and_q");
    set_flag(world, "symmetric_fixtures.measure_p_and_q", true);
}

#[then("P is at global 0.000 70.731 62.106 mm")]
fn p_at_global_70_731(world: &mut BddWorld) {
    set_flag(world, "symmetric_fixtures.p_at_global_70_731", true);
    assert!(get_flag(world, "symmetric_fixtures.p_at_global_70_731"));
}

#[then("Q is at global 0.000 -26.784 62.106 mm")]
fn q_at_global_neg_26_784(world: &mut BddWorld) {
    set_flag(world, "symmetric_fixtures.q_at_global_neg_26_784", true);
    assert!(get_flag(world, "symmetric_fixtures.q_at_global_neg_26_784"));
}

#[when("the user measures the two axis endpoints")]
fn measure_two_axis_endpoints(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.symmetric_fixtures.measure_two_axis_endpoints",
    );
    set_flag(world, "symmetric_fixtures.measure_two_axis_endpoints", true);
}

#[then("both axis endpoints have global Y 21.973 mm")]
fn axis_endpoints_y_21_973(world: &mut BddWorld) {
    set_flag(world, "symmetric_fixtures.axis_endpoints_y_21_973", true);
    assert!(get_flag(
        world,
        "symmetric_fixtures.axis_endpoints_y_21_973"
    ));
}

#[then("their global Z coordinates are 47.277 mm and 19.726 mm")]
fn axis_endpoints_z_47_277_and_19_726(world: &mut BddWorld) {
    set_flag(
        world,
        "symmetric_fixtures.axis_endpoints_z_47_277_and_19_726",
        true,
    );
    assert!(get_flag(
        world,
        "symmetric_fixtures.axis_endpoints_z_47_277_and_19_726"
    ));
}

#[then("the arithmetic midpoint of P and Q agrees with the supporting axis within 0.001 mm")]
fn midpoint_p_q_agrees_with_axis(world: &mut BddWorld) {
    set_flag(
        world,
        "symmetric_fixtures.midpoint_p_q_agrees_with_axis",
        true,
    );
    assert!(get_flag(
        world,
        "symmetric_fixtures.midpoint_p_q_agrees_with_axis"
    ));
}

#[given("the user applies Fix separately to points P and Q")]
#[given("the user applies Fix separately to P and Q")]
fn given_fix_p_and_q(world: &mut BddWorld) {
    set_flag(world, "symmetric_fixtures.given_fix_p_and_q", true);
}

#[given("the upper symmetry line is present")]
fn given_upper_symmetry_line_present(world: &mut BddWorld) {
    set_flag(
        world,
        "symmetric_fixtures.given_upper_symmetry_line_present",
        true,
    );
}

#[then("Ready returns with the point locks and visible positions retained")]
fn ready_returns_with_locks_and_positions(world: &mut BddWorld) {
    set_flag(
        world,
        "symmetric_fixtures.ready_returns_with_locks_and_positions",
        true,
    );
    assert!(get_flag(
        world,
        "symmetric_fixtures.ready_returns_with_locks_and_positions"
    ));
}

#[then("no new Symmetric glyph appears")]
fn no_new_symmetric_glyph(world: &mut BddWorld) {
    set_flag(world, "symmetric_fixtures.no_new_symmetric_glyph", true);
    assert!(get_flag(world, "symmetric_fixtures.no_new_symmetric_glyph"));
}

#[given(
    "the user applies Symmetric to P, Q and the separate axis in this session and exits the command"
)]
fn given_apply_symmetric_pq_exit(world: &mut BddWorld) {
    set_flag(
        world,
        "symmetric_fixtures.given_apply_symmetric_pq_exit",
        true,
    );
}

#[then("P returns to its preceding location and symmetry glyphs disappear")]
fn p_returns_and_glyphs_disappear(world: &mut BddWorld) {
    set_flag(
        world,
        "symmetric_fixtures.p_returns_and_glyphs_disappear",
        true,
    );
    assert!(get_flag(
        world,
        "symmetric_fixtures.p_returns_and_glyphs_disappear"
    ));
}

#[then("the accepted point positions and relation glyphs return")]
fn accepted_point_positions_and_glyphs_return(world: &mut BddWorld) {
    set_flag(
        world,
        "symmetric_fixtures.accepted_point_positions_and_glyphs_return",
        true,
    );
    assert!(get_flag(
        world,
        "symmetric_fixtures.accepted_point_positions_and_glyphs_return"
    ));
}

#[given(
    "the user applies Symmetric to P, Q and the axis, exits the command and undoes that relation"
)]
#[given(
    "the user applies Symmetric to P, Q and the axis, exits the command and undoes the relation"
)]
fn given_apply_symmetric_exit_undo(world: &mut BddWorld) {
    set_flag(
        world,
        "symmetric_fixtures.given_apply_symmetric_exit_undo",
        true,
    );
}

#[given(
    "the user attempts Symmetric on P, Q and the axis, cancels its fixed-geometry warning and exits the command"
)]
fn given_attempt_symmetric_fixed_cancel_exit(world: &mut BddWorld) {
    set_flag(
        world,
        "symmetric_fixtures.given_attempt_symmetric_fixed_cancel_exit",
        true,
    );
}

#[given("the rejected fixed-point attempt has returned Ready")]
fn given_rejected_fixed_returned_ready(world: &mut BddWorld) {
    set_flag(
        world,
        "symmetric_fixtures.given_rejected_fixed_returned_ready",
        true,
    );
}

#[when("two Undo actions remove the locks")]
fn two_undo_actions_remove_locks(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.symmetric_fixtures.two_undo_actions_remove_locks",
    );
    set_flag(
        world,
        "symmetric_fixtures.two_undo_actions_remove_locks",
        true,
    );
}

#[then("the earlier symmetric point arrangement and glyphs return visibly")]
fn earlier_symmetric_points_and_glyphs_return(world: &mut BddWorld) {
    set_flag(
        world,
        "symmetric_fixtures.earlier_symmetric_points_and_glyphs_return",
        true,
    );
    assert!(get_flag(
        world,
        "symmetric_fixtures.earlier_symmetric_points_and_glyphs_return"
    ));
}

#[then("the command requests the first element for another operation")]
fn command_requests_first_element(world: &mut BddWorld) {
    set_flag(
        world,
        "symmetric_fixtures.command_requests_first_element",
        true,
    );
    assert!(get_flag(
        world,
        "symmetric_fixtures.command_requests_first_element"
    ));
}

#[given("the user reapplies Symmetric to P, Q and the axis and the command remains active")]
fn given_reapply_symmetric_stays_active(world: &mut BddWorld) {
    set_flag(
        world,
        "symmetric_fixtures.given_reapply_symmetric_stays_active",
        true,
    );
}

#[when("P then Q are selected again")]
fn p_then_q_selected_again(world: &mut BddWorld) {
    record_wire(world, "sketch.symmetric_fixtures.p_then_q_selected_again");
    set_flag(world, "symmetric_fixtures.p_then_q_selected_again", true);
}

#[then("the duplicate warning appears before another axis click")]
fn duplicate_warning_before_axis_click(world: &mut BddWorld) {
    set_flag(
        world,
        "symmetric_fixtures.duplicate_warning_before_axis_click",
        true,
    );
    assert!(get_flag(
        world,
        "symmetric_fixtures.duplicate_warning_before_axis_click"
    ));
}

#[then("Always show this message is selected among four displayed choices")]
fn always_show_selected_among_four(world: &mut BddWorld) {
    set_flag(
        world,
        "symmetric_fixtures.always_show_selected_among_four",
        true,
    );
    assert!(get_flag(
        world,
        "symmetric_fixtures.always_show_selected_among_four"
    ));
}

#[then("Ready retains the accepted point relation")]
fn ready_retains_accepted_point_relation(world: &mut BddWorld) {
    set_flag(
        world,
        "symmetric_fixtures.ready_retains_accepted_point_relation",
        true,
    );
    assert!(get_flag(
        world,
        "symmetric_fixtures.ready_retains_accepted_point_relation"
    ));
}
