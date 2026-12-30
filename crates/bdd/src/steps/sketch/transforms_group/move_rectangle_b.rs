// SPDX-License-Identifier: GPL-2.0-only
//! Move with a dimensioned rectangle, second placement (move-27 to move-29) (#4306, #4430).

use super::{
    move_target::{self, FIRST, SECOND},
    ops, rotate_state, rotate_tool,
    shift_tool::{self, MOVE},
};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

/// Answer the question with Yes, and place the edge on the second target.
fn relax_and_place_second(world: &mut BddWorld) {
    move_target::relax(world, FIRST);
    move_target::pick_target(world, SECOND);
}

#[given("the user changes both Move constraint policies to Prompt")]
#[given("the user sets both Move constraint policies to Prompt")]
#[given("the user sets both constraint policies to Prompt")]
fn set_both_prompt(world: &mut BddWorld) {
    rotate_tool::set_policies(world, "Prompt");
}

/// The question can come before the base point, thus the answer gives the base again if necessary.
#[when("the user selects the moved rectangle left edge and its lower endpoint as base")]
#[when("the user selects the moved edge and its lower endpoint as base")]
fn select_moved_edge_and_base(world: &mut BddWorld) {
    move_target::pick_edge(world, FIRST);
    super::super::pick::click(world, super::super::pick::Target::At(FIRST));
}

#[then("the MCAD Software asks whether existing dimensions should be relaxed if necessary")]
fn asks_to_relax(world: &mut BddWorld) {
    move_target::asks_to_relax(world);
}

#[when("the user clicks Yes and supplies the endpoint 20 pixels further left")]
#[when("the user clicks Yes and selects the second marked target")]
fn answer_yes_and_place_second(world: &mut BddWorld) {
    relax_and_place_second(world);
}

#[then("the loop widens further with linked geometry shifted")]
#[then("the rectangle widens further and the linked circle shifts")]
fn widened_further(world: &mut BddWorld) {
    move_target::is_widened(world, SECOND);
}

#[then("the rectangle and linked circle remain visibly displaced")]
fn remains_displaced(world: &mut BddWorld) {
    rotate_state::is_at(world, 0);
    move_target::stays_at(world, SECOND);
}

#[then("Move closes and the accepted placement remains")]
fn closed_with_placement(world: &mut BddWorld) {
    shift_tool::ended_unchanged(world, MOVE);
    move_target::stays_at(world, SECOND);
}

#[given(
    "the user changes both policies to Prompt and accepts the additional 20-pixel-left placement"
)]
fn prompt_and_place_second(world: &mut BddWorld) {
    set_both_prompt(world);
    place_second(world);
}

#[given(
    "the user selects the moved edge and its lower endpoint, answers Yes to dimensional relaxation and moves it to the second marked target"
)]
fn place_second(world: &mut BddWorld) {
    select_moved_edge_and_base(world);
    relax_and_place_second(world);
    widened_further(world);
}

#[given("the user finishes Move with both placements retained in this session")]
#[given("the user finishes Move")]
fn finish_move(world: &mut BddWorld) {
    shift_tool::finish(world);
    closed_with_placement(world);
}

#[given(
    "a writable copy of `fixtures/cad/sketch-move/measured-rectangle.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_measured_rect(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/sketch-move/measured-rectangle.opd");
    rotate_state::note_first(world);
}

#[when("the user closes and reopens the part in the same session")]
fn close_and_reopen(world: &mut BddWorld) {
    ops::close_and_reopen(world, "Sketch1");
}

#[when("edit the saved sketch and measures the lower-left rectangle endpoint")]
fn edit_and_measure(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
    move_target::measure(world, SECOND);
}

#[then("Measure closes and the saved geometry remains")]
fn measure_closed(world: &mut BddWorld) {
    expect::panel_open(world, &["Measure"], false);
    rotate_state::is_at(world, 0);
}
