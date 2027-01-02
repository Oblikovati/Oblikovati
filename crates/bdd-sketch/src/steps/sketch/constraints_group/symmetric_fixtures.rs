// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `symmetric` (symmetric_fixtures) Cucumber steps (#4306).

use super::relation_flow;
use super::symmetric_tool::{self, MARKS, SYMMETRIC};
use super::{common, relation_tool};
use crate::steps::expect;
use crate::steps::sketch::dimensions_group::{line_tool, round_tool};
use crate::steps::sketch::pick::{self, Target};
use crate::steps::sketch::{measure_tool, relation_checks, trace};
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
    relation_tool::cancel_question(world);
    round_tool::leave(world);
}

#[when("the user presses Escape and zoom out")]
fn symmetric_escape_and_zoom_out(world: &mut BddWorld) {
    round_tool::leave(world);
    pick::look_at_sketch(world);
}

#[given("P is free, Q is fixed and the endpoints of the upper symmetry line are fixed")]
fn p_free_q_and_axis_fixed(world: &mut BddWorld) {
    relation_flow::has(world, "Fix", 3);
    relation_flow::has(world, SYMMETRIC, 0);
}

#[when("Symmetric selects P then Q then the upper line")]
#[when("Symmetric selects P then Q then the upper axis")]
fn symmetric_selects_p_q_upper_axis(world: &mut BddWorld) {
    let targets = symmetric_tool::points_and_axis(world);
    relation_tool::select(world, SYMMETRIC, &targets);
}

#[then("the command returns to first element and symmetry glyphs appear")]
fn command_returns_first_element_and_glyphs(world: &mut BddWorld) {
    relation_flow::has(world, SYMMETRIC, 1);
    relation_flow::marks_are(world, SYMMETRIC, MARKS);
    relation_tool::asks_first(world);
}

#[then("both points are visible on opposite sides of the supporting axis")]
fn both_points_on_opposite_sides_of_axis(world: &mut BddWorld) {
    let points = symmetric_tool::point_places(world);
    symmetric_tool::are_on_two_sides(world, points, 0);
    symmetric_tool::are_mirrored(world, points, 0);
}

#[when("the user measures P and Q")]
fn measure_p_and_q(world: &mut BddWorld) {
    let points = symmetric_tool::point_places(world).map(Target::At);
    measure_tool::select(world, &points);
}

#[then("P is at global 0.000 70.731 62.106 mm")]
fn p_at_global_70_731(world: &mut BddWorld) {
    measure_tool::reports_parts(world, &["0.000, 70.731, 62.106"]);
}

#[then("Q is at global 0.000 -26.784 62.106 mm")]
fn q_at_global_neg_26_784(world: &mut BddWorld) {
    measure_tool::reports_parts(world, &["0.000, -26.784, 62.106"]);
}

#[when("the user measures the two axis endpoints")]
fn measure_two_axis_endpoints(world: &mut BddWorld) {
    let ends = line_tool::ends(world, 0).map(Target::At);
    measure_tool::select(world, &ends);
}

#[then("both axis endpoints have global Y 21.973 mm")]
fn axis_endpoints_y_21_973(world: &mut BddWorld) {
    measure_tool::reports_parts(world, &["0.000, 21.973, 47.277", "0.000, 21.973, 19.726"]);
}

#[then("their global Z coordinates are 47.277 mm and 19.726 mm")]
fn axis_endpoints_z_47_277_and_19_726(world: &mut BddWorld) {
    measure_tool::reports_parts(world, &["47.277"]);
    measure_tool::reports_parts(world, &["19.726"]);
}

#[then("the arithmetic midpoint of P and Q agrees with the supporting axis within 0.001 mm")]
fn midpoint_p_q_agrees_with_axis(world: &mut BddWorld) {
    let points = symmetric_tool::point_places(world);
    symmetric_tool::are_mirrored(world, points, 0);
    relation_checks::points_are_symmetric(world);
}

#[given("the user applies Fix separately to points P and Q")]
#[given("the user applies Fix separately to P and Q")]
fn given_fix_p_and_q(world: &mut BddWorld) {
    symmetric_tool::fix_points(world);
}

#[given("the upper symmetry line is present")]
fn given_upper_symmetry_line_present(world: &mut BddWorld) {
    expect::sketch_has(world, "line", 1);
    relation_flow::has(world, "Fix", 2);
}

#[then("Ready returns with the point locks and visible positions retained")]
fn ready_returns_with_locks_and_positions(world: &mut BddWorld) {
    relation_flow::ended_unchanged(world, "Fix", 2);
}

#[then("no new Symmetric glyph appears")]
fn no_new_symmetric_glyph(world: &mut BddWorld) {
    relation_tool::marks_are_gone(world, SYMMETRIC);
}

#[given(
    "the user applies Symmetric to P, Q and the separate axis in this session and exits the command"
)]
fn given_apply_symmetric_pq_exit(world: &mut BddWorld) {
    let targets = symmetric_tool::points_and_axis(world);
    relation_flow::relate_and_leave(world, SYMMETRIC, &targets);
}

#[then("P returns to its preceding location and symmetry glyphs disappear")]
fn p_returns_and_glyphs_disappear(world: &mut BddWorld) {
    trace::is_reverted(world);
    relation_flow::has(world, SYMMETRIC, 0);
    relation_flow::marks_are(world, SYMMETRIC, 0);
}

#[then("the accepted point positions and relation glyphs return")]
fn accepted_point_positions_and_glyphs_return(world: &mut BddWorld) {
    trace::came_back(world);
    both_points_on_opposite_sides_of_axis(world);
    relation_tool::marks_are_shown(world, SYMMETRIC, MARKS);
}

#[given(
    "the user applies Symmetric to P, Q and the axis, exits the command and undoes that relation"
)]
#[given(
    "the user applies Symmetric to P, Q and the axis, exits the command and undoes the relation"
)]
fn given_apply_symmetric_exit_undo(world: &mut BddWorld) {
    given_apply_symmetric_pq_exit(world);
    common::undo_step(world);
    relation_flow::has(world, SYMMETRIC, 0);
}

#[given(
    "the user attempts Symmetric on P, Q and the axis, cancels its fixed-geometry warning and exits the command"
)]
fn given_attempt_symmetric_fixed_cancel_exit(world: &mut BddWorld) {
    symmetric_selects_p_q_upper_axis(world);
    let reason = "Cannot constrain or dimension reference or fixed geometry";
    expect::text_shown(world, &["Create Constraint", reason]);
    symmetric_cancel_and_escape(world);
}

#[given("the rejected fixed-point attempt has returned Ready")]
fn given_rejected_fixed_returned_ready(world: &mut BddWorld) {
    ready_returns_with_locks_and_positions(world);
    relation_flow::has(world, SYMMETRIC, 0);
}

#[when("two Undo actions remove the locks")]
fn two_undo_actions_remove_locks(world: &mut BddWorld) {
    for locks in [1, 0] {
        common::undo_step(world);
        relation_flow::has(world, "Fix", locks);
    }
}

#[then("the earlier symmetric point arrangement and glyphs return visibly")]
fn earlier_symmetric_points_and_glyphs_return(world: &mut BddWorld) {
    relation_flow::has(world, SYMMETRIC, 1);
    both_points_on_opposite_sides_of_axis(world);
    relation_flow::marks_are(world, SYMMETRIC, MARKS);
}

#[then("the command requests the first element for another operation")]
fn command_requests_first_element(world: &mut BddWorld) {
    relation_tool::asks_first(world);
}

#[given("the user reapplies Symmetric to P, Q and the axis and the command remains active")]
fn given_reapply_symmetric_stays_active(world: &mut BddWorld) {
    let targets = symmetric_tool::points_and_axis(world);
    relation_flow::relate(world, SYMMETRIC, &targets);
    relation_tool::asks_first(world);
    trace::note_start(world);
}

#[when("P then Q are selected again")]
fn p_then_q_selected_again(world: &mut BddWorld) {
    for point in symmetric_tool::point_places(world) {
        pick::click(world, Target::At(point));
    }
}

#[then("the duplicate warning appears before another axis click")]
fn duplicate_warning_before_axis_click(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &["Create Constraint", "Sketch constraint already exists"],
    );
}

#[then("Always show this message is selected among four displayed choices")]
fn always_show_selected_among_four(world: &mut BddWorld) {
    relation_checks::offers_four_choices(world);
}

#[then("Ready retains the accepted point relation")]
fn ready_retains_accepted_point_relation(world: &mut BddWorld) {
    relation_flow::ended_unchanged(world, SYMMETRIC, 1);
    both_points_on_opposite_sides_of_axis(world);
}
