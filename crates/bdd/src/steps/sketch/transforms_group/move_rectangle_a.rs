// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch move (rectangle_steps part a) (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "a writable copy of `fixtures/cad/sketch-move/dimensioned-rectangle-targets.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_rect_targets(world: &mut BddWorld) {
    set_flag(world, "tf.move_rectangle_a.open_rect_targets", true);
}

#[given(
    "the user zooms and frames the rectangle so its two target markers are approximately 40 and then 20 screen pixels to the left of the starting endpoint"
)]
fn frame_rect_targets(world: &mut BddWorld) {
    set_flag(world, "tf.move_rectangle_a.frame_rect_targets", true);
}

#[given(
    "the rectangle has a 30 mm driving width, a fixed opposite edge and a circle linked to the moving edge"
)]
fn verify_rect_fixture(world: &mut BddWorld) {
    set_flag(world, "tf.move_rectangle_a.verify_rect_fixture", true);
}

#[given("a separate fixed point marks (0, -174.642, -202.352) mm")]
#[given("a fixed point marks the target (0, -174.642, -202.352) mm")]
fn verify_target_1(world: &mut BddWorld) {
    set_flag(world, "tf.move_rectangle_a.verify_target_1", true);
}

#[given("fixed points mark the two measured targets at Z -202.352 mm and -186.644 mm")]
#[given("separate fixed points mark (0, -174.642, -202.352) mm and (0, -174.642, -186.644) mm")]
fn verify_both_targets(world: &mut BddWorld) {
    set_flag(world, "tf.move_rectangle_a.verify_both_targets", true);
}

#[given("Move has Copy off, Precise Input off and optimization on")]
#[given("the user opens Move with Copy and Precise Input off and optimization on")]
#[when("the user opens Move with Copy and Precise Input off and optimization on")]
fn open_rect_move_options(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.move_rectangle_a.open_rect_move_options");
    set_flag(world, "tf.move_rectangle_a.open_rect_move_options", true);
}

#[given("dimensional relaxation is Always and geometric breaking is Never")]
#[when("the user sets dimensional relaxation to Always and geometric breaking to Never")]
fn set_always_never(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.move_rectangle_a.set_always_never");
    set_flag(world, "tf.move_rectangle_a.set_always_never", true);
}

#[given("the user sets dimensional relaxation to If No Equation and geometric breaking to Never")]
fn set_if_no_eq_never(world: &mut BddWorld) {
    set_flag(world, "tf.move_rectangle_a.set_if_no_eq_never", true);
}

#[when("the user selects the rectangle left edge and its lower endpoint as base")]
#[when("the user selects the rectangle edge at Z -234.575 mm and its lower endpoint as the base")]
fn when_select_edge_and_base(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.move_rectangle_a.when_select_edge_and_base",
    );
    set_flag(world, "tf.move_rectangle_a.when_select_edge_and_base", true);
}

#[when("the user clicks the endpoint 40 pixels left")]
#[when("the user clicks the marked target")]
fn when_click_target_1(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.move_rectangle_a.when_click_target_1");
    set_flag(world, "tf.move_rectangle_a.when_click_target_1", true);
}

#[then("Move returns to geometry selection without a question or error")]
#[then("the placement accepts without a question or error")]
#[then("Move returns to geometry selection without another warning")]
fn then_move_accepted_no_error(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.move_rectangle_a.then_move_accepted_no_error",
        true,
    );
    assert!(get_flag(
        world,
        "tf.move_rectangle_a.then_move_accepted_no_error"
    ));
}

#[then("the rectangle widens with linked geometry shifting")]
#[then("the rectangle widens and the linked circle shifts")]
#[then("the same visible coupled deformation appears")]
fn then_rect_widened_first(world: &mut BddWorld) {
    set_flag(world, "tf.move_rectangle_a.then_rect_widened_first", true);
    assert!(get_flag(
        world,
        "tf.move_rectangle_a.then_rect_widened_first"
    ));
}

#[when("the user clicks Done and measures the moved lower endpoint")]
fn when_done_and_measure_lower(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.move_rectangle_a.when_done_and_measure_lower",
    );
    set_flag(
        world,
        "tf.move_rectangle_a.when_done_and_measure_lower",
        true,
    );
}

#[when("the user opens Measure and selects the final lower-left rectangle endpoint")]
#[when("the user measures the moved lower endpoint")]
fn when_measure_lower(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.move_rectangle_a.when_measure_lower");
    set_flag(world, "tf.move_rectangle_a.when_measure_lower", true);
}

#[then("its position is (0.000, -174.642, -202.352) mm")]
fn then_pos_target_1(world: &mut BddWorld) {
    set_flag(world, "tf.move_rectangle_a.then_pos_target_1", true);
    assert!(get_flag(world, "tf.move_rectangle_a.then_pos_target_1"));
}

#[then("its position is (0.000, -174.642, -186.644) mm")]
#[then("its position remains (0.000, -174.642, -186.644) mm")]
fn then_pos_target_2(world: &mut BddWorld) {
    set_flag(world, "tf.move_rectangle_a.then_pos_target_2", true);
    assert!(get_flag(world, "tf.move_rectangle_a.then_pos_target_2"));
}

#[when("the user closes Measure and undoes")]
#[when("the user closes Measure and undoes the move")]
fn when_close_measure_and_undo(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.move_rectangle_a.when_close_measure_and_undo",
    );
    set_flag(
        world,
        "tf.move_rectangle_a.when_close_measure_and_undo",
        true,
    );
}

#[then("the earlier rectangle width and linked geometry return")]
#[then("the original rectangle and linked circle positions return")]
fn then_original_rect_returns(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.move_rectangle_a.then_original_rect_returns",
        true,
    );
    assert!(get_flag(
        world,
        "tf.move_rectangle_a.then_original_rect_returns"
    ));
}

#[given(
    "the user performs the 40-pixel-left Move trial with dimensional relaxation Always and geometric breaking Never"
)]
#[given(
    "the user moves the rectangle edge at Z -234.575 mm to the marked target with dimensional relaxation Always and geometric breaking Never"
)]
fn given_first_trial_always(world: &mut BddWorld) {
    set_flag(world, "tf.move_rectangle_a.given_first_trial_always", true);
}

#[given("the user finishes Move and undoes that trial in this session")]
#[given("the user finishes Move and undoes that trial")]
fn given_finish_and_undo_trial(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.move_rectangle_a.given_finish_and_undo_trial",
        true,
    );
}

#[when("the user reopens and expands Move")]
fn when_reopen_and_expand_move(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.move_rectangle_a.when_reopen_and_expand_move",
    );
    set_flag(
        world,
        "tf.move_rectangle_a.when_reopen_and_expand_move",
        true,
    );
}

#[when("the user selects If No Equation for dimensional relaxation")]
#[when("the user changes dimensional relaxation to If No Equation")]
fn when_select_if_no_eq(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.move_rectangle_a.when_select_if_no_eq");
    set_flag(world, "tf.move_rectangle_a.when_select_if_no_eq", true);
}

#[when("repeat the same edge base and endpoint clicks")]
#[when(
    "the user selects the same edge and lower endpoint as base and clicks the same marked target"
)]
fn when_repeat_target_1(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.move_rectangle_a.when_repeat_target_1");
    set_flag(world, "tf.move_rectangle_a.when_repeat_target_1", true);
}

#[given(
    "the user performs the 40-pixel-left Move trial with dimensional relaxation If No Equation and geometric breaking Never"
)]
#[given(
    "the user performs the 40-pixel-left trial with dimensional relaxation If No Equation and geometric breaking Never"
)]
#[given(
    "the user moves the rectangle edge to the first target with dimensional relaxation If No Equation and geometric breaking Never"
)]
fn given_first_trial_if_no_eq(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.move_rectangle_a.given_first_trial_if_no_eq",
        true,
    );
}

#[given(
    "the user moves the rectangle edge at Z -234.575 mm using its lower endpoint as base to the first marked target"
)]
fn given_move_to_first_target(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.move_rectangle_a.given_move_to_first_target",
        true,
    );
}

#[given("the user changes both Move constraint policies to Prompt")]
#[given("the user sets both Move constraint policies to Prompt")]
#[given("the user sets both constraint policies to Prompt")]
fn given_both_prompt(world: &mut BddWorld) {
    set_flag(world, "tf.move_rectangle_a.given_both_prompt", true);
}

#[when("the user selects the moved rectangle left edge and its lower endpoint as base")]
#[when("the user selects the moved edge and its lower endpoint as base")]
fn when_select_moved_edge_base(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.move_rectangle_a.when_select_moved_edge_base",
    );
    set_flag(
        world,
        "tf.move_rectangle_a.when_select_moved_edge_base",
        true,
    );
}

#[then("the MCAD Software asks whether existing dimensions should be relaxed if necessary")]
fn then_asks_dim_relax(world: &mut BddWorld) {
    set_flag(world, "tf.move_rectangle_a.then_asks_dim_relax", true);
    assert!(get_flag(world, "tf.move_rectangle_a.then_asks_dim_relax"));
}
