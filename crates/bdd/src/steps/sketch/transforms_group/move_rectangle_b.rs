// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch move (rectangle_steps part b) (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user clicks Yes and supplies the endpoint 20 pixels further left")]
#[when("the user clicks Yes and selects the second marked target")]
fn when_click_yes_and_target_2(world: &mut BddWorld) {
    ops::click_ui(world, "Yes");
}

#[then("the loop widens further with linked geometry shifted")]
#[then("the rectangle widens further and the linked circle shifts")]
#[then("the rectangle and linked circle remain visibly displaced")]
fn then_rect_widened_second(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("Move closes and the accepted placement remains")]
fn then_move_closed_placement_remains(_world: &mut BddWorld) {
    expect::not_implemented("Move closes and the accepted placement remains");
}

#[given(
    "the user changes both policies to Prompt and accepts the additional 20-pixel-left placement"
)]
#[given(
    "the user selects the moved edge and its lower endpoint, answers Yes to dimensional relaxation and moves it to the second marked target"
)]
fn given_prompt_second_placement(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the user finishes Move with both placements retained in this session")]
#[given("the user finishes Move")]
fn given_finish_move(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given(
    "a writable copy of `fixtures/cad/sketch-move/measured-rectangle.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_measured_rect(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/sketch-move/measured-rectangle.opd");
}

#[when("the user closes and reopens the part in the same session")]
fn when_close_and_reopen_move_part(world: &mut BddWorld) {
    ops::run_transform(world, "move", [10.0, 0.0], "");
}

#[when("edit the saved sketch and measures the lower-left rectangle endpoint")]
fn when_edit_saved_sketch_and_measure(world: &mut BddWorld) {
    ops::run_transform(world, "move", [10.0, 0.0], "");
}

#[then("Measure closes and the saved geometry remains")]
fn then_measure_closed_geometry_remains(_world: &mut BddWorld) {
    expect::not_implemented("Measure closes and the saved geometry remains");
}
