// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch copy (hourglass_steps) (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("Copy is open with Clipboard, Precise Input and optimization off")]
fn copy_open_all_options_off(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.PreciseInput");
}

#[when("the upper line and lower hourglass edge are selected with ordinary clicks")]
fn select_upper_and_lower_lines(world: &mut BddWorld) {
    ops::run_transform(world, "copy", [10.0, 0.0], "");
}

#[when("a base point and an endpoint 10 mm in the positive sketch Y direction are supplied")]
fn supply_base_and_10mm_y_endpoint(world: &mut BddWorld) {
    ops::run_transform(world, "copy", [10.0, 0.0], "");
}

#[then("copies of both lines appear and Copy continues requesting endpoints")]
fn both_line_copies_appear_and_copy_continues(_world: &mut BddWorld) {
    expect::not_implemented("copies of both lines appear and Copy continues requesting endpoints");
}

#[then("both copied lines remain beside the originals")]
#[then("both added lines return together")]
#[then("both isolated upper lines remain visible")]
fn both_copied_lines_remain(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the original connected hourglass retains its shape")]
#[then("the copied lower edge remains across the original hourglass")]
fn hourglass_shape_and_copied_lower_edge(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[given(
    "the user copies the upper line and lower hourglass edge together by 10 mm in positive sketch Y and clicks Done in this session"
)]
#[given(
    "the user copies the upper line and lower hourglass edge together by 10 mm in positive sketch Y and clicks Done"
)]
fn copy_pair_and_done(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[then("both added lines disappear while the original sources remain")]
fn both_added_lines_disappear(_world: &mut BddWorld) {
    expect::not_implemented("both added lines disappear while the original sources remain");
}

#[given(
    "the user copies the upper line and lower hourglass edge together by 10 mm in positive sketch Y, clicks Done, then undoes and redoes the placement"
)]
fn copy_pair_done_undo_redo(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the sketch is finished and its part is saved and closed")]
fn finish_save_and_close_part(world: &mut BddWorld) {
    ops::run_transform(world, "copy", [10.0, 0.0], "");
}

#[when("the saved part is reopened and its sketch edited in the same session")]
fn reopen_saved_part_and_edit_sketch(world: &mut BddWorld) {
    ops::run_transform(world, "copy", [10.0, 0.0], "");
}

#[given(
    "the user starts Copy on an isolated upper line, enables precise X/Y input and accepts its base point"
)]
fn start_copy_upper_line_precise_base(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("q is pressed without focusing a coordinate field")]
fn press_q_unfocused(world: &mut BddWorld) {
    ops::run_transform(world, "copy", [10.0, 0.0], "");
}

#[then("Command alias input shows Q instead of changing X")]
fn command_alias_shows_q(_world: &mut BddWorld) {
    expect::not_implemented("Command alias input shows Q instead of changing X");
}

#[when("Backspace clears the alias and X is clicked and selected with Ctrl+A")]
fn backspace_and_focus_x(world: &mut BddWorld) {
    ops::run_transform(world, "copy", [10.0, 0.0], "");
}

#[when("q is pressed")]
fn press_q_in_x(world: &mut BddWorld) {
    ops::run_transform(world, "copy", [10.0, 0.0], "");
}

#[then("X contains red q")]
fn x_contains_red_q(_world: &mut BddWorld) {
    expect::not_implemented("X contains red q");
}

#[then("Copy remains at endpoint entry without accepting another line")]
fn copy_remains_without_new_line(_world: &mut BddWorld) {
    expect::not_implemented("Copy remains at endpoint entry without accepting another line");
}

#[given(
    "the user copies the upper line and lower hourglass edge together by 10 mm in positive sketch Y, finishes the sketch and saves the part"
)]
fn copy_pair_finish_and_save(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given(
    "the user edits the sketch, starts Copy on an isolated upper line, enables precise X/Y input and accepts its base point"
)]
fn edit_sketch_and_start_copy_upper(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the user focuses X, enters q and selects the red q")]
fn focus_x_enter_and_select_q(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("individual keys replace X with -5 and Y with 0")]
fn replace_x_minus5_y0(world: &mut BddWorld) {
    ops::run_transform(world, "copy", [10.0, 0.0], "");
}

#[then("the source remains and a new nearby line appears")]
fn source_remains_and_new_nearby_line(_world: &mut BddWorld) {
    expect::not_implemented("the source remains and a new nearby line appears");
}

#[when("precise input is disabled and optimization enabled and Done clicked")]
fn disable_precise_enable_opt_and_done(world: &mut BddWorld) {
    ops::run_transform(world, "copy", [10.0, 0.0], "");
}

#[then("the temporary new line disappears and the saved source-pair fixture remains")]
fn temporary_line_disappears_pair_remains(_world: &mut BddWorld) {
    expect::not_implemented(
        "the temporary new line disappears and the saved source-pair fixture remains",
    );
}
