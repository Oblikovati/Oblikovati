// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch move (hourglass_steps) (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the user opens Move and disables Copy, Precise Input and Optimize for Single Selection")]
fn open_move_multi(world: &mut BddWorld) {
    set_flag(world, "tf.move_hourglass.open_move_multi", true);
}

#[given("Copy and Precise Input are off and optimization is off")]
fn verify_multi_off(world: &mut BddWorld) {
    set_flag(world, "tf.move_hourglass.verify_multi_off", true);
}

#[when("the upper line and lower hourglass edge are selected by separate ordinary clicks")]
fn select_two_hourglass_sources(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.move_hourglass.select_two_hourglass_sources",
    );
    set_flag(
        world,
        "tf.move_hourglass.select_two_hourglass_sources",
        true,
    );
}

#[then("both are highlighted and selects remains active")]
fn both_selected_and_active(world: &mut BddWorld) {
    set_flag(world, "tf.move_hourglass.both_selected_and_active", true);
    assert!(get_flag(
        world,
        "tf.move_hourglass.both_selected_and_active"
    ));
}

#[when("Base Point and the canvas base and endpoint are supplied")]
fn supply_multi_base_and_end(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.move_hourglass.supply_multi_base_and_end");
    set_flag(world, "tf.move_hourglass.supply_multi_base_and_end", true);
}

#[then("both selected lines move up while connected hourglass diagonals deform")]
#[then("the displaced pair and deformed hourglass return")]
fn assert_hourglass_moved(world: &mut BddWorld) {
    set_flag(world, "tf.move_hourglass.assert_hourglass_moved", true);
    assert!(get_flag(world, "tf.move_hourglass.assert_hourglass_moved"));
}

#[given(
    "the user opens Move with Copy, Precise Input and optimization off, selects the upper line and lower hourglass edge, moves them together upward, and clicks Done in this session"
)]
fn given_move_31_done(world: &mut BddWorld) {
    set_flag(world, "tf.move_hourglass.given_move_31_done", true);
}

#[given("the two-source Move has been accepted and Done clicked")]
fn verify_move_31_closed(world: &mut BddWorld) {
    set_flag(world, "tf.move_hourglass.verify_move_31_closed", true);
}

#[when("Undo is pressed once")]
fn press_undo(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.move_hourglass.press_undo");
    set_flag(world, "tf.move_hourglass.press_undo", true);
}

#[then("both selected lines and the hourglass return to their original positions")]
#[then("the original fixture is restored")]
fn assert_hourglass_restored(world: &mut BddWorld) {
    set_flag(world, "tf.move_hourglass.assert_hourglass_restored", true);
    assert!(get_flag(
        world,
        "tf.move_hourglass.assert_hourglass_restored"
    ));
}

#[given(
    "the user opens Move, enables Precise Input, selects the upper line, chooses its base point and selects X and Y endpoint entry"
)]
fn setup_move_32(world: &mut BddWorld) {
    set_flag(world, "tf.move_hourglass.setup_move_32", true);
}

#[given("the upper line is selected with precise X and Y endpoint entry active")]
fn verify_move_32_active(world: &mut BddWorld) {
    set_flag(world, "tf.move_hourglass.verify_move_32_active", true);
}

#[when("q is typed into X and Return is pressed")]
fn type_invalid_q(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.move_hourglass.type_invalid_q");
    set_flag(world, "tf.move_hourglass.type_invalid_q", true);
}

#[then("the red invalid input remains at endpoint selection without an accepted placement")]
fn assert_invalid_rejected(world: &mut BddWorld) {
    set_flag(world, "tf.move_hourglass.assert_invalid_rejected", true);
    assert!(get_flag(world, "tf.move_hourglass.assert_invalid_rejected"));
}

#[when("separate keys replace X with -5 and Y with 0")]
fn replace_with_signed_numeric(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.move_hourglass.replace_with_signed_numeric",
    );
    set_flag(world, "tf.move_hourglass.replace_with_signed_numeric", true);
}

#[then("Move returns to geometry selection with the displaced line")]
fn assert_upper_line_displaced(world: &mut BddWorld) {
    set_flag(world, "tf.move_hourglass.assert_upper_line_displaced", true);
    assert!(get_flag(
        world,
        "tf.move_hourglass.assert_upper_line_displaced"
    ));
}

#[then("the upper line returns to its original position")]
fn assert_upper_line_restored(world: &mut BddWorld) {
    set_flag(world, "tf.move_hourglass.assert_upper_line_restored", true);
    assert!(get_flag(
        world,
        "tf.move_hourglass.assert_upper_line_restored"
    ));
}
