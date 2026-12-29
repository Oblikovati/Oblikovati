// SPDX-License-Identifier: GPL-2.0-only
//! Move with a dimensioned rectangle, first placement (move-25, move-26) (#4306, #4430).

use super::{
    move_setup::{self, PLAIN},
    move_target::{self, FIRST, SECOND, START},
    ops, rotate_state,
    rotate_tool::{self, DIMENSIONS, RELATIONS},
    shift_tool::{self, MOVE},
};
use crate::steps::sketch::measure_tool;
use crate::world::BddWorld;
use cucumber::{given, then, when};

/// Select the edge and its end, and place it on the first target.
fn place_first(world: &mut BddWorld, dimensions: &str) {
    move_target::open(world, dimensions);
    move_target::pick_edge_and_base(world, START);
    move_target::pick_target(world, FIRST);
    move_target::is_widened(world, FIRST);
}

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
    move_target::frame(world);
}

#[given(
    "the rectangle has a 30 mm driving width, a fixed opposite edge and a circle linked to the moving edge"
)]
fn verify_rect_fixture(world: &mut BddWorld) {
    move_target::is_fixture(world);
}

#[given("a separate fixed point marks (0, -174.642, -202.352) mm")]
#[given("a fixed point marks the target (0, -174.642, -202.352) mm")]
fn verify_first_target(world: &mut BddWorld) {
    move_target::has_point(world, FIRST);
}

#[given("fixed points mark the two measured targets at Z -202.352 mm and -186.644 mm")]
#[given("separate fixed points mark (0, -174.642, -202.352) mm and (0, -174.642, -186.644) mm")]
fn verify_both_targets(world: &mut BddWorld) {
    for target in [FIRST, SECOND] {
        move_target::has_point(world, target);
    }
}

#[given("Move has Copy off, Precise Input off and optimization on")]
#[given("the user opens Move with Copy and Precise Input off and optimization on")]
#[when("the user opens Move with Copy and Precise Input off and optimization on")]
fn open_plain(world: &mut BddWorld) {
    move_setup::open(world, PLAIN);
}

#[given("dimensional relaxation is Always and geometric breaking is Never")]
#[when("the user sets dimensional relaxation to Always and geometric breaking to Never")]
fn set_always_never(world: &mut BddWorld) {
    rotate_tool::set_policy(world, DIMENSIONS, "Always");
    rotate_tool::set_policy(world, RELATIONS, "Never");
}

#[given("the user sets dimensional relaxation to If No Equation and geometric breaking to Never")]
fn set_if_no_equation_never(world: &mut BddWorld) {
    rotate_tool::set_policy(world, DIMENSIONS, "If No Equation");
    rotate_tool::set_policy(world, RELATIONS, "Never");
}

#[when("the user selects the rectangle left edge and its lower endpoint as base")]
#[when("the user selects the rectangle edge at Z -234.575 mm and its lower endpoint as the base")]
fn select_edge_and_base(world: &mut BddWorld) {
    move_target::pick_edge_and_base(world, START);
}

#[when("the user clicks the endpoint 40 pixels left")]
#[when("the user clicks the marked target")]
fn click_first_target(world: &mut BddWorld) {
    move_target::pick_target(world, FIRST);
}

#[then("the rectangle widens with linked geometry shifting")]
#[then("the rectangle widens and the linked circle shifts")]
#[then("the same visible coupled deformation appears")]
fn rectangle_widened(world: &mut BddWorld) {
    move_target::is_widened(world, FIRST);
}

#[when("the user clicks Done and measures the moved lower endpoint")]
fn finish_and_measure_first(world: &mut BddWorld) {
    shift_tool::finish(world);
    move_target::measure(world, FIRST);
}

#[when("the user opens Measure and selects the final lower-left rectangle endpoint")]
#[when("the user measures the moved lower endpoint")]
fn measure_second(world: &mut BddWorld) {
    move_target::measure(world, SECOND);
}

#[then("its position is (0.000, -174.642, -202.352) mm")]
fn position_is_first(world: &mut BddWorld) {
    measure_tool::reports(world, &["Point (0.000, -174.642, -202.352) mm"]);
}

#[then("its position is (0.000, -174.642, -186.644) mm")]
#[then("its position remains (0.000, -174.642, -186.644) mm")]
fn position_is_second(world: &mut BddWorld) {
    measure_tool::reports(world, &["Point (0.000, -174.642, -186.644) mm"]);
}

#[when("the user closes Measure and undoes")]
#[when("the user closes Measure and undoes the move")]
fn close_measure_and_undo(world: &mut BddWorld) {
    measure_tool::close(world);
    ops::undo(world);
}

#[then("the earlier rectangle width and linked geometry return")]
#[then("the original rectangle and linked circle positions return")]
fn original_rectangle_returns(world: &mut BddWorld) {
    rotate_state::is_at(world, 1);
    move_target::is_fixture(world);
}

#[given(
    "the user performs the 40-pixel-left Move trial with dimensional relaxation Always and geometric breaking Never"
)]
#[given(
    "the user moves the rectangle edge at Z -234.575 mm to the marked target with dimensional relaxation Always and geometric breaking Never"
)]
fn first_trial_always(world: &mut BddWorld) {
    place_first(world, "Always");
}

#[given("the user finishes Move and undoes that trial in this session")]
#[given("the user finishes Move and undoes that trial")]
fn finish_and_undo_trial(world: &mut BddWorld) {
    shift_tool::finish(world);
    ops::undo(world);
    rotate_state::is_at(world, 1);
    rotate_state::note(world);
}

#[when("the user reopens and expands Move")]
fn reopen_and_expand_move(world: &mut BddWorld) {
    shift_tool::open(world, MOVE);
    rotate_tool::show_policies(world);
}

#[when("the user selects If No Equation for dimensional relaxation")]
#[when("the user changes dimensional relaxation to If No Equation")]
fn choose_if_no_equation(world: &mut BddWorld) {
    rotate_tool::set_policy(world, DIMENSIONS, "If No Equation");
}

#[when("repeat the same edge base and endpoint clicks")]
#[when(
    "the user selects the same edge and lower endpoint as base and clicks the same marked target"
)]
fn repeat_first_target(world: &mut BddWorld) {
    move_target::pick_edge_and_base(world, START);
    move_target::pick_target(world, FIRST);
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
fn first_trial_if_no_equation(world: &mut BddWorld) {
    place_first(world, "If No Equation");
}

#[given(
    "the user moves the rectangle edge at Z -234.575 mm using its lower endpoint as base to the first marked target"
)]
fn move_to_first_target(world: &mut BddWorld) {
    move_target::pick_edge_and_base(world, START);
    move_target::pick_target(world, FIRST);
    move_target::is_widened(world, FIRST);
}
