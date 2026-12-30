// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch copy (hourglass_steps) (#4306, #4430).

use super::{
    done_button,
    hourglass::{self, PAIR_SHIFT},
    ops, rotate_state,
    rotate_tool::{self, OPTIMIZE, PRECISE},
    shift_precise,
    shift_tool::{self, CLIPBOARD, COPY},
};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("Copy is open with Clipboard, Precise Input and optimization off")]
fn copy_open_all_options_off(world: &mut BddWorld) {
    let off = [CLIPBOARD, PRECISE, OPTIMIZE].map(|name| (name, false));
    shift_tool::open_with(world, COPY, &off);
}

#[when("the upper line and lower hourglass edge are selected with ordinary clicks")]
fn select_upper_and_lower_lines(world: &mut BddWorld) {
    hourglass::pick_pair(world);
}

#[when("a base point and an endpoint 10 mm in the positive sketch Y direction are supplied")]
fn supply_base_and_10mm_y_endpoint(world: &mut BddWorld) {
    hourglass::place(world, COPY, PAIR_SHIFT);
}

#[then("copies of both lines appear and Copy continues requesting endpoints")]
fn both_line_copies_appear_and_copy_continues(world: &mut BddWorld) {
    shift_tool::is_copied(world);
    shift_tool::asks_for_end(world, COPY);
}

#[then("both copied lines remain beside the originals")]
#[then("both added lines return together")]
#[then("both isolated upper lines remain visible")]
#[then("the original connected hourglass retains its shape")]
#[then("the copied lower edge remains across the original hourglass")]
fn both_copied_lines_remain(world: &mut BddWorld) {
    rotate_state::is_at(world, 0);
}

#[given(
    "the user copies the upper line and lower hourglass edge together by 10 mm in positive sketch Y and clicks Done in this session"
)]
#[given(
    "the user copies the upper line and lower hourglass edge together by 10 mm in positive sketch Y and clicks Done"
)]
fn copy_pair_and_done(world: &mut BddWorld) {
    hourglass::copy_pair(world);
}

#[then("both added lines disappear while the original sources remain")]
fn both_added_lines_disappear(world: &mut BddWorld) {
    rotate_state::is_at(world, 1);
}

#[given(
    "the user copies the upper line and lower hourglass edge together by 10 mm in positive sketch Y, clicks Done, then undoes and redoes the placement"
)]
fn copy_pair_done_undo_redo(world: &mut BddWorld) {
    hourglass::copy_pair(world);
    ops::undo(world);
    rotate_state::is_at(world, 1);
    ops::redo(world);
    rotate_state::is_at(world, 0);
}

#[when("the sketch is finished and its part is saved and closed")]
fn finish_save_and_close_part(world: &mut BddWorld) {
    ops::finish_and_save(world);
}

#[when("the saved part is reopened and its sketch edited in the same session")]
fn reopen_saved_part_and_edit_sketch(world: &mut BddWorld) {
    ops::close_and_reopen(world, "Sketch1");
}

#[given(
    "the user starts Copy on an isolated upper line, enables precise X/Y input and accepts its base point"
)]
fn start_copy_upper_line_precise_base(world: &mut BddWorld) {
    shift_tool::open(world, COPY);
    hourglass::pick_upper_and_base(world, COPY);
    shift_precise::switch_on(world, COPY);
    shift_precise::choose_mode(world, shift_precise::XY);
}

#[when("q is pressed without focusing a coordinate field")]
#[when("q is pressed")]
fn press_q(world: &mut BddWorld) {
    ops::type_value(world, "q");
}

#[then("Command alias input shows Q instead of changing X")]
fn command_alias_shows_q(world: &mut BddWorld) {
    expect::text_shown(world, &["Command alias input: Q"]);
    expect::field_value(world, "X", "");
}

#[when("Backspace clears the alias and X is clicked and selected with Ctrl+A")]
fn backspace_and_focus_x(world: &mut BddWorld) {
    ops::tap_key(world, "BackSpace");
    expect::text_absent(world, &["Command alias input: Q"]);
    ops::click_ui(world, "X");
    ops::press_ctrl(world, 'a');
}

#[then("X contains red q")]
fn x_contains_red_q(world: &mut BddWorld) {
    expect::field_value(world, "X", "q");
    expect::red_text(world, "X");
}

#[then("Copy remains at endpoint entry without accepting another line")]
fn copy_remains_without_new_line(world: &mut BddWorld) {
    shift_tool::asks_for_end(world, COPY);
    rotate_state::is_at(world, 0);
}

#[given(
    "the user copies the upper line and lower hourglass edge together by 10 mm in positive sketch Y, finishes the sketch and saves the part"
)]
fn copy_pair_finish_and_save(world: &mut BddWorld) {
    hourglass::copy_pair(world);
    ops::finish_and_save(world);
}

#[given(
    "the user edits the sketch, starts Copy on an isolated upper line, enables precise X/Y input and accepts its base point"
)]
fn edit_sketch_and_start_copy_upper(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
    start_copy_upper_line_precise_base(world);
}

#[given("the user focuses X, enters q and selects the red q")]
fn focus_x_enter_and_select_q(world: &mut BddWorld) {
    shift_precise::replace(world, "X", "q");
    x_contains_red_q(world);
    ops::press_ctrl(world, 'a');
}

#[when("individual keys replace X with -5 and Y with 0")]
fn replace_x_minus5_y0(world: &mut BddWorld) {
    shift_precise::type_pair(world, shift_precise::XY, ["-5", "0"]);
    shift_tool::typed(world, [-0.5, 0.0]);
}

#[then("the source remains and a new nearby line appears")]
fn source_remains_and_new_nearby_line(world: &mut BddWorld) {
    shift_tool::is_copied(world);
}

#[when("precise input is disabled and optimization enabled and Done clicked")]
fn disable_precise_enable_opt_and_done(world: &mut BddWorld) {
    shift_precise::switch_off(world);
    rotate_tool::set_option(world, OPTIMIZE, true);
    done_button::click(world);
}

#[then("the temporary new line disappears and the saved source-pair fixture remains")]
fn temporary_line_disappears_pair_remains(world: &mut BddWorld) {
    rotate_state::is_at(world, 1);
}
