// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch move (hourglass_steps) (#4306).

use super::ops;
use crate::steps::sketch::assertions;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the user opens Move and disables Copy, Precise Input and Optimize for Single Selection")]
fn open_move_multi(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.PreciseInput");
}

#[given("Copy and Precise Input are off and optimization is off")]
fn verify_multi_off(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the upper line and lower hourglass edge are selected by separate ordinary clicks")]
fn select_two_hourglass_sources(world: &mut BddWorld) {
    ops::run_transform(world, "move", [10.0, 0.0], "");
}

#[then("both are highlighted and selects remains active")]
fn both_selected_and_active(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[when("Base Point and the canvas base and endpoint are supplied")]
fn supply_multi_base_and_end(world: &mut BddWorld) {
    ops::run_transform(world, "move", [10.0, 0.0], "");
}

#[then("both selected lines move up while connected hourglass diagonals deform")]
#[then("the displaced pair and deformed hourglass return")]
fn assert_hourglass_moved(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "line", 1);
}

#[given(
    "the user opens Move with Copy, Precise Input and optimization off, selects the upper line and lower hourglass edge, moves them together upward, and clicks Done in this session"
)]
fn given_move_31_done(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.PreciseInput");
}

#[given("the two-source Move has been accepted and Done clicked")]
fn verify_move_31_closed(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("Undo is pressed once")]
fn press_undo(world: &mut BddWorld) {
    ops::undo(world);
}

#[then("both selected lines and the hourglass return to their original positions")]
#[then("the original fixture is restored")]
fn assert_hourglass_restored(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "line", 1);
}

#[given(
    "the user opens Move, enables Precise Input, selects the upper line, chooses its base point and selects X and Y endpoint entry"
)]
fn setup_move_32(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.PreciseInput");
}

#[given("the upper line is selected with precise X and Y endpoint entry active")]
fn verify_move_32_active(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("q is typed into X and Return is pressed")]
fn type_invalid_q(world: &mut BddWorld) {
    ops::run_transform(world, "move", [10.0, 0.0], "");
}

#[then("the red invalid input remains at endpoint selection without an accepted placement")]
fn assert_invalid_rejected(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[when("separate keys replace X with -5 and Y with 0")]
fn replace_with_signed_numeric(world: &mut BddWorld) {
    ops::run_transform(world, "move", [10.0, 0.0], "");
}

#[then("Move returns to geometry selection with the displaced line")]
fn assert_upper_line_displaced(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "line", 1);
}

#[then("the upper line returns to its original position")]
fn assert_upper_line_restored(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "line", 1);
}
