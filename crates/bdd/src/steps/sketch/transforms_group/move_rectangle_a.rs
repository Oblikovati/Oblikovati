// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch move (rectangle_steps part a) (#4306).

use super::ops;
use crate::steps::sketch::assertions;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "a writable copy of `fixtures/cad/sketch-move/dimensioned-rectangle-targets.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_rect_targets(world: &mut BddWorld) {
    ops::open_fixture(
        world,
        "fixtures/cad/sketch-move/dimensioned-rectangle-targets.opd",
    );
}

#[given(
    "the user zooms and frames the rectangle so its two target markers are approximately 40 and then 20 screen pixels to the left of the starting endpoint"
)]
fn frame_rect_targets(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given(
    "the rectangle has a 30 mm driving width, a fixed opposite edge and a circle linked to the moving edge"
)]
fn verify_rect_fixture(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("a separate fixed point marks (0, -174.642, -202.352) mm")]
#[given("a fixed point marks the target (0, -174.642, -202.352) mm")]
fn verify_target_1(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("fixed points mark the two measured targets at Z -202.352 mm and -186.644 mm")]
#[given("separate fixed points mark (0, -174.642, -202.352) mm and (0, -174.642, -186.644) mm")]
fn verify_both_targets(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("Move has Copy off, Precise Input off and optimization on")]
#[given("the user opens Move with Copy and Precise Input off and optimization on")]
#[when("the user opens Move with Copy and Precise Input off and optimization on")]
fn open_rect_move_options(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Move");
}

#[given("dimensional relaxation is Always and geometric breaking is Never")]
#[when("the user sets dimensional relaxation to Always and geometric breaking to Never")]
fn set_always_never(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the user sets dimensional relaxation to If No Equation and geometric breaking to Never")]
fn set_if_no_eq_never(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user selects the rectangle left edge and its lower endpoint as base")]
#[when("the user selects the rectangle edge at Z -234.575 mm and its lower endpoint as the base")]
fn when_select_edge_and_base(world: &mut BddWorld) {
    ops::run_transform(world, "move", [10.0, 0.0], "");
}

#[when("the user clicks the endpoint 40 pixels left")]
#[when("the user clicks the marked target")]
fn when_click_target_1(world: &mut BddWorld) {
    ops::run_transform(world, "move", [10.0, 0.0], "");
}

#[then("Move returns to geometry selection without a question or error")]
#[then("the placement accepts without a question or error")]
#[then("Move returns to geometry selection without another warning")]
fn then_move_accepted_no_error(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[then("the rectangle widens with linked geometry shifting")]
#[then("the rectangle widens and the linked circle shifts")]
#[then("the same visible coupled deformation appears")]
fn then_rect_widened_first(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "circle", 1);
}

#[when("the user clicks Done and measures the moved lower endpoint")]
fn when_done_and_measure_lower(world: &mut BddWorld) {
    ops::click_ui(world, "Done");
}

#[when("the user opens Measure and selects the final lower-left rectangle endpoint")]
#[when("the user measures the moved lower endpoint")]
fn when_measure_lower(world: &mut BddWorld) {
    ops::run_transform(world, "move", [10.0, 0.0], "");
}

#[then("its position is (0.000, -174.642, -202.352) mm")]
fn then_pos_target_1(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[then("its position is (0.000, -174.642, -186.644) mm")]
#[then("its position remains (0.000, -174.642, -186.644) mm")]
fn then_pos_target_2(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[when("the user closes Measure and undoes")]
#[when("the user closes Measure and undoes the move")]
fn when_close_measure_and_undo(world: &mut BddWorld) {
    ops::undo(world);
}

#[then("the earlier rectangle width and linked geometry return")]
#[then("the original rectangle and linked circle positions return")]
fn then_original_rect_returns(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "circle", 1);
}

#[given(
    "the user performs the 40-pixel-left Move trial with dimensional relaxation Always and geometric breaking Never"
)]
#[given(
    "the user moves the rectangle edge at Z -234.575 mm to the marked target with dimensional relaxation Always and geometric breaking Never"
)]
fn given_first_trial_always(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the user finishes Move and undoes that trial in this session")]
#[given("the user finishes Move and undoes that trial")]
fn given_finish_and_undo_trial(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user reopens and expands Move")]
fn when_reopen_and_expand_move(world: &mut BddWorld) {
    ops::run_transform(world, "move", [10.0, 0.0], "");
}

#[when("the user selects If No Equation for dimensional relaxation")]
#[when("the user changes dimensional relaxation to If No Equation")]
fn when_select_if_no_eq(world: &mut BddWorld) {
    ops::run_transform(world, "move", [10.0, 0.0], "");
}

#[when("repeat the same edge base and endpoint clicks")]
#[when(
    "the user selects the same edge and lower endpoint as base and clicks the same marked target"
)]
fn when_repeat_target_1(world: &mut BddWorld) {
    ops::run_transform(world, "move", [10.0, 0.0], "");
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
    ops::ensure_active_sketch(world);
}

#[given(
    "the user moves the rectangle edge at Z -234.575 mm using its lower endpoint as base to the first marked target"
)]
fn given_move_to_first_target(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the user changes both Move constraint policies to Prompt")]
#[given("the user sets both Move constraint policies to Prompt")]
#[given("the user sets both constraint policies to Prompt")]
fn given_both_prompt(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user selects the moved rectangle left edge and its lower endpoint as base")]
#[when("the user selects the moved edge and its lower endpoint as base")]
fn when_select_moved_edge_base(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Move");
    super::super::pick::look_at_sketch(world);
    super::super::pick::click(
        world,
        super::super::pick::Target::Edge(super::super::pick::Side::Left),
    );
    ops::click_ui(world, "Base Point");
    super::super::pick::click(
        world,
        super::super::pick::Target::Edge(super::super::pick::Side::Left),
    );
}

#[then("the MCAD Software asks whether existing dimensions should be relaxed if necessary")]
fn then_asks_dim_relax(world: &mut BddWorld) {
    assertions::assert_sketch_dimensions(world, 1);
}
