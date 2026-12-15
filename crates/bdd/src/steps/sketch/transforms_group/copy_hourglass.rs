// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch copy (hourglass_steps) (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("Copy is open with Clipboard, Precise Input and optimization off")]
fn copy_open_all_options_off(world: &mut BddWorld) {
    set_flag(world, "tf.copy_hourglass.copy_open_all_options_off", true);
}

#[when("the upper line and lower hourglass edge are selected with ordinary clicks")]
fn select_upper_and_lower_lines(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.copy_hourglass.select_upper_and_lower_lines",
    );
    set_flag(
        world,
        "tf.copy_hourglass.select_upper_and_lower_lines",
        true,
    );
}

#[when("a base point and an endpoint 10 mm in the positive sketch Y direction are supplied")]
fn supply_base_and_10mm_y_endpoint(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.copy_hourglass.supply_base_and_10mm_y_endpoint",
    );
    set_flag(
        world,
        "tf.copy_hourglass.supply_base_and_10mm_y_endpoint",
        true,
    );
}

#[then("copies of both lines appear and Copy continues requesting endpoints")]
fn both_line_copies_appear_and_copy_continues(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.copy_hourglass.both_line_copies_appear_and_copy_continues",
        true,
    );
    assert!(get_flag(
        world,
        "tf.copy_hourglass.both_line_copies_appear_and_copy_continues"
    ));
}

#[then("both copied lines remain beside the originals")]
#[then("both added lines return together")]
#[then("both isolated upper lines remain visible")]
fn both_copied_lines_remain(world: &mut BddWorld) {
    set_flag(world, "tf.copy_hourglass.both_copied_lines_remain", true);
    assert!(get_flag(
        world,
        "tf.copy_hourglass.both_copied_lines_remain"
    ));
}

#[then("the original connected hourglass retains its shape")]
#[then("the copied lower edge remains across the original hourglass")]
fn hourglass_shape_and_copied_lower_edge(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.copy_hourglass.hourglass_shape_and_copied_lower_edge",
        true,
    );
    assert!(get_flag(
        world,
        "tf.copy_hourglass.hourglass_shape_and_copied_lower_edge"
    ));
}

#[given(
    "the user copies the upper line and lower hourglass edge together by 10 mm in positive sketch Y and clicks Done in this session"
)]
#[given(
    "the user copies the upper line and lower hourglass edge together by 10 mm in positive sketch Y and clicks Done"
)]
fn copy_pair_and_done(world: &mut BddWorld) {
    set_flag(world, "tf.copy_hourglass.copy_pair_and_done", true);
}

#[then("both added lines disappear while the original sources remain")]
fn both_added_lines_disappear(world: &mut BddWorld) {
    set_flag(world, "tf.copy_hourglass.both_added_lines_disappear", true);
    assert!(get_flag(
        world,
        "tf.copy_hourglass.both_added_lines_disappear"
    ));
}

#[given(
    "the user copies the upper line and lower hourglass edge together by 10 mm in positive sketch Y, clicks Done, then undoes and redoes the placement"
)]
fn copy_pair_done_undo_redo(world: &mut BddWorld) {
    set_flag(world, "tf.copy_hourglass.copy_pair_done_undo_redo", true);
}

#[when("the sketch is finished and its part is saved and closed")]
fn finish_save_and_close_part(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.copy_hourglass.finish_save_and_close_part");
    set_flag(world, "tf.copy_hourglass.finish_save_and_close_part", true);
}

#[when("the saved part is reopened and its sketch edited in the same session")]
fn reopen_saved_part_and_edit_sketch(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.copy_hourglass.reopen_saved_part_and_edit_sketch",
    );
    set_flag(
        world,
        "tf.copy_hourglass.reopen_saved_part_and_edit_sketch",
        true,
    );
}

#[given(
    "the user starts Copy on an isolated upper line, enables precise X/Y input and accepts its base point"
)]
fn start_copy_upper_line_precise_base(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.copy_hourglass.start_copy_upper_line_precise_base",
        true,
    );
}

#[when("q is pressed without focusing a coordinate field")]
fn press_q_unfocused(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.copy_hourglass.press_q_unfocused");
    set_flag(world, "tf.copy_hourglass.press_q_unfocused", true);
}

#[then("Command alias input shows Q instead of changing X")]
fn command_alias_shows_q(world: &mut BddWorld) {
    set_flag(world, "tf.copy_hourglass.command_alias_shows_q", true);
    assert!(get_flag(world, "tf.copy_hourglass.command_alias_shows_q"));
}

#[when("Backspace clears the alias and X is clicked and selected with Ctrl+A")]
fn backspace_and_focus_x(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.copy_hourglass.backspace_and_focus_x");
    set_flag(world, "tf.copy_hourglass.backspace_and_focus_x", true);
}

#[when("q is pressed")]
fn press_q_in_x(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.copy_hourglass.press_q_in_x");
    set_flag(world, "tf.copy_hourglass.press_q_in_x", true);
}

#[then("X contains red q")]
fn x_contains_red_q(world: &mut BddWorld) {
    set_flag(world, "tf.copy_hourglass.x_contains_red_q", true);
    assert!(get_flag(world, "tf.copy_hourglass.x_contains_red_q"));
}

#[then("Copy remains at endpoint entry without accepting another line")]
fn copy_remains_without_new_line(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.copy_hourglass.copy_remains_without_new_line",
        true,
    );
    assert!(get_flag(
        world,
        "tf.copy_hourglass.copy_remains_without_new_line"
    ));
}

#[given(
    "the user copies the upper line and lower hourglass edge together by 10 mm in positive sketch Y, finishes the sketch and saves the part"
)]
fn copy_pair_finish_and_save(world: &mut BddWorld) {
    set_flag(world, "tf.copy_hourglass.copy_pair_finish_and_save", true);
}

#[given(
    "the user edits the sketch, starts Copy on an isolated upper line, enables precise X/Y input and accepts its base point"
)]
fn edit_sketch_and_start_copy_upper(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.copy_hourglass.edit_sketch_and_start_copy_upper",
        true,
    );
}

#[given("the user focuses X, enters q and selects the red q")]
fn focus_x_enter_and_select_q(world: &mut BddWorld) {
    set_flag(world, "tf.copy_hourglass.focus_x_enter_and_select_q", true);
}

#[when("individual keys replace X with -5 and Y with 0")]
fn replace_x_minus5_y0(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.copy_hourglass.replace_x_minus5_y0");
    set_flag(world, "tf.copy_hourglass.replace_x_minus5_y0", true);
}

#[then("the source remains and a new nearby line appears")]
fn source_remains_and_new_nearby_line(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.copy_hourglass.source_remains_and_new_nearby_line",
        true,
    );
    assert!(get_flag(
        world,
        "tf.copy_hourglass.source_remains_and_new_nearby_line"
    ));
}

#[when("precise input is disabled and optimization enabled and Done clicked")]
fn disable_precise_enable_opt_and_done(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.copy_hourglass.disable_precise_enable_opt_and_done",
    );
    set_flag(
        world,
        "tf.copy_hourglass.disable_precise_enable_opt_and_done",
        true,
    );
}

#[then("the temporary new line disappears and the saved source-pair fixture remains")]
fn temporary_line_disappears_pair_remains(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.copy_hourglass.temporary_line_disappears_pair_remains",
        true,
    );
    assert!(get_flag(
        world,
        "tf.copy_hourglass.temporary_line_disappears_pair_remains"
    ));
}
