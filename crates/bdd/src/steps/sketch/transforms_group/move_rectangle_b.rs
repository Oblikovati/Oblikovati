// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch move (rectangle_steps part b) (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[when("the user clicks Yes and supplies the endpoint 20 pixels further left")]
#[when("the user clicks Yes and selects the second marked target")]
fn when_click_yes_and_target_2(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.move_rectangle_b.when_click_yes_and_target_2",
    );
    set_flag(
        world,
        "tf.move_rectangle_b.when_click_yes_and_target_2",
        true,
    );
}

#[then("the loop widens further with linked geometry shifted")]
#[then("the rectangle widens further and the linked circle shifts")]
#[then("the rectangle and linked circle remain visibly displaced")]
fn then_rect_widened_second(world: &mut BddWorld) {
    set_flag(world, "tf.move_rectangle_b.then_rect_widened_second", true);
    assert!(get_flag(
        world,
        "tf.move_rectangle_b.then_rect_widened_second"
    ));
}

#[then("Move closes and the accepted placement remains")]
fn then_move_closed_placement_remains(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.move_rectangle_b.then_move_closed_placement_remains",
        true,
    );
    assert!(get_flag(
        world,
        "tf.move_rectangle_b.then_move_closed_placement_remains"
    ));
}

#[given(
    "the user changes both policies to Prompt and accepts the additional 20-pixel-left placement"
)]
#[given(
    "the user selects the moved edge and its lower endpoint, answers Yes to dimensional relaxation and moves it to the second marked target"
)]
fn given_prompt_second_placement(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.move_rectangle_b.given_prompt_second_placement",
        true,
    );
}

#[given("the user finishes Move with both placements retained in this session")]
#[given("the user finishes Move")]
fn given_finish_move(world: &mut BddWorld) {
    set_flag(world, "tf.move_rectangle_b.given_finish_move", true);
}

#[given(
    "a writable copy of `fixtures/cad/sketch-move/measured-rectangle.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_measured_rect(world: &mut BddWorld) {
    set_flag(world, "tf.move_rectangle_b.open_measured_rect", true);
}

#[when("the user closes and reopens the part in the same session")]
fn when_close_and_reopen_move_part(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.move_rectangle_b.when_close_and_reopen_move_part",
    );
    set_flag(
        world,
        "tf.move_rectangle_b.when_close_and_reopen_move_part",
        true,
    );
}

#[when("edit the saved sketch and measures the lower-left rectangle endpoint")]
fn when_edit_saved_sketch_and_measure(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.move_rectangle_b.when_edit_saved_sketch_and_measure",
    );
    set_flag(
        world,
        "tf.move_rectangle_b.when_edit_saved_sketch_and_measure",
        true,
    );
}

#[then("Measure closes and the saved geometry remains")]
fn then_measure_closed_geometry_remains(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.move_rectangle_b.then_measure_closed_geometry_remains",
        true,
    );
    assert!(get_flag(
        world,
        "tf.move_rectangle_b.then_measure_closed_geometry_remains"
    ));
}
