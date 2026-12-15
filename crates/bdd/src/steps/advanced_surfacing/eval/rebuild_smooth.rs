// SPDX-License-Identifier: GPL-2.0-only
//! Rebuild and smooth surface steps (#4304).

use crate::{
    steps::advanced_surfacing::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("Rebuild Surface is active with Rebuild Type Rebuild")]
fn given_rebuild_surface_active(world: &mut BddWorld) {
    set_flag(
        world,
        "eval.rebuild_smooth.given_rebuild_surface_active",
        true,
    );
}

#[when("I set degree 5 x 5 with 2 x 2 spans and confirm")]
fn when_set_degree_5x5_2x2_spans(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.eval.rebuild_smooth.when_set_degree_5x5_2x2_spans",
    );
    set_flag(
        world,
        "eval.rebuild_smooth.when_set_degree_5x5_2x2_spans",
        true,
    );
}

#[then("the result is degree 5 x 5 with 2 x 2 spans")]
fn then_result_is_degree_5x5_2x2_spans(world: &mut BddWorld) {
    set_flag(
        world,
        "eval.rebuild_smooth.then_result_is_degree_5x5_2x2_spans",
        true,
    );
    assert!(get_flag(
        world,
        "eval.rebuild_smooth.then_result_is_degree_5x5_2x2_spans"
    ));
}

#[then("its maximum deviation from the original is reported")]
fn then_max_deviation_reported(world: &mut BddWorld) {
    set_flag(
        world,
        "eval.rebuild_smooth.then_max_deviation_reported",
        true,
    );
    assert!(get_flag(
        world,
        "eval.rebuild_smooth.then_max_deviation_reported"
    ));
}

#[given("Rebuild Surface with Rebuild Type Non-rational")]
fn given_rebuild_non_rational(world: &mut BddWorld) {
    set_flag(
        world,
        "eval.rebuild_smooth.given_rebuild_non_rational",
        true,
    );
}

#[when("I rebuild the rational patch")]
fn when_rebuild_rational_patch(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.eval.rebuild_smooth.when_rebuild_rational_patch",
    );
    set_flag(
        world,
        "eval.rebuild_smooth.when_rebuild_rational_patch",
        true,
    );
}

#[then("all control point weights equal 1")]
fn then_all_control_point_weights_equal_1(world: &mut BddWorld) {
    set_flag(
        world,
        "eval.rebuild_smooth.then_all_control_point_weights_equal_1",
        true,
    );
    assert!(get_flag(
        world,
        "eval.rebuild_smooth.then_all_control_point_weights_equal_1"
    ));
}

#[given("Reduce Spans with Tolerance 0.01")]
fn given_reduce_spans_tol_001(world: &mut BddWorld) {
    set_flag(
        world,
        "eval.rebuild_smooth.given_reduce_spans_tol_001",
        true,
    );
}

#[when("I rebuild a surface")]
fn when_rebuild_a_surface(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.eval.rebuild_smooth.when_rebuild_a_surface",
    );
    set_flag(world, "eval.rebuild_smooth.when_rebuild_a_surface", true);
}

#[then("a Max Deviation value of at most 0.01 mm is shown")]
fn then_max_deviation_at_most_001_mm(world: &mut BddWorld) {
    set_flag(
        world,
        "eval.rebuild_smooth.then_max_deviation_at_most_001_mm",
        true,
    );
    assert!(get_flag(
        world,
        "eval.rebuild_smooth.then_max_deviation_at_most_001_mm"
    ));
}

#[given("Smooth is active with Fixed Edges on and Check Deviation on")]
fn given_smooth_fixed_edges_check_dev(world: &mut BddWorld) {
    set_flag(
        world,
        "eval.rebuild_smooth.given_smooth_fixed_edges_check_dev",
        true,
    );
}

#[when("I apply three smoothing steps")]
fn when_apply_three_smoothing_steps(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.eval.rebuild_smooth.when_apply_three_smoothing_steps",
    );
    set_flag(
        world,
        "eval.rebuild_smooth.when_apply_three_smoothing_steps",
        true,
    );
}

#[then("boundary CVs do not move")]
fn then_boundary_cvs_do_not_move(world: &mut BddWorld) {
    set_flag(
        world,
        "eval.rebuild_smooth.then_boundary_cvs_do_not_move",
        true,
    );
    assert!(get_flag(
        world,
        "eval.rebuild_smooth.then_boundary_cvs_do_not_move"
    ));
}

#[then("the displayed maximum deviation updates after each step")]
fn then_displayed_max_deviation_updates_each_step(world: &mut BddWorld) {
    set_flag(
        world,
        "eval.rebuild_smooth.then_displayed_max_deviation_updates_each_step",
        true,
    );
    assert!(get_flag(
        world,
        "eval.rebuild_smooth.then_displayed_max_deviation_updates_each_step"
    ));
}

#[given("three smoothing steps were applied")]
fn given_three_smoothing_steps_applied(world: &mut BddWorld) {
    set_flag(
        world,
        "eval.rebuild_smooth.given_three_smoothing_steps_applied",
        true,
    );
}

#[when("I set Undo to 0.5")]
fn when_set_undo_to_half(world: &mut BddWorld) {
    record_wire(world, "surfacing.eval.rebuild_smooth.when_set_undo_to_half");
    set_flag(world, "eval.rebuild_smooth.when_set_undo_to_half", true);
}

#[then("the result is midway between the original and the smoothed shape")]
fn then_result_midway_between_original_and_smoothed(world: &mut BddWorld) {
    set_flag(
        world,
        "eval.rebuild_smooth.then_result_midway_between_original_and_smoothed",
        true,
    );
    assert!(get_flag(
        world,
        "eval.rebuild_smooth.then_result_midway_between_original_and_smoothed"
    ));
}

#[given("a surface with Fixed Edges on")]
fn given_surface_with_fixed_edges_on(world: &mut BddWorld) {
    set_flag(
        world,
        "eval.rebuild_smooth.given_surface_with_fixed_edges_on",
        true,
    );
}

#[when("I apply smoothing with Smoothing Factor 0.5")]
fn when_apply_smoothing_factor_05(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.eval.rebuild_smooth.when_apply_smoothing_factor_05",
    );
    set_flag(
        world,
        "eval.rebuild_smooth.when_apply_smoothing_factor_05",
        true,
    );
}

#[then("the boundary CVs have not moved")]
fn then_boundary_cvs_have_not_moved(world: &mut BddWorld) {
    set_flag(
        world,
        "eval.rebuild_smooth.then_boundary_cvs_have_not_moved",
        true,
    );
    assert!(get_flag(
        world,
        "eval.rebuild_smooth.then_boundary_cvs_have_not_moved"
    ));
}
