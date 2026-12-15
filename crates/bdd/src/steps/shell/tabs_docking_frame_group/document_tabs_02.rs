// SPDX-License-Identifier: GPL-2.0-only
//! Document tabs black-box Cucumber steps (part 2 of 10) (#4307).

use crate::steps::shell::helpers::{set_flag, step_check, step_op};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the part modeling environment is active")]
fn then_closing_modeling_active(world: &mut BddWorld) {
    step_check(world, "document_tabs", "then_closing_modeling_active");
}

#[given("a new part with an unsaved sketch is active in the MCAD Software")]
fn given_closing_new_part_with_sketch(world: &mut BddWorld) {
    set_flag(
        world,
        "document_tabs.given_closing_new_part_with_sketch",
        true,
    );
}

#[given(
    "the user creates a new unsaved metric part, starts a sketch on its XY plane and finishes the sketch"
)]
fn given_closing_new_part_with_sketch_2(world: &mut BddWorld) {
    set_flag(
        world,
        "document_tabs.given_closing_new_part_with_sketch_2",
        true,
    );
}

#[given("the part is in the modeling environment")]
fn given_closing_in_modeling(world: &mut BddWorld) {
    set_flag(world, "document_tabs.given_closing_in_modeling", true);
}

#[then("a Save As dialog opens with a suggested file name")]
fn then_closing_suggested_name(world: &mut BddWorld) {
    step_check(world, "document_tabs", "then_closing_suggested_name");
}

#[when("I cancel the Save As dialog")]
fn when_closing_cancel_save_as(world: &mut BddWorld) {
    step_op(world, "document_tabs", "when_closing_cancel_save_as");
}

#[when("the user cancels the Save As dialog")]
fn when_closing_cancel_save_as_2(world: &mut BddWorld) {
    step_op(world, "document_tabs", "when_closing_cancel_save_as_2");
}

#[then("the part remains open and active")]
fn then_closing_open_and_active(world: &mut BddWorld) {
    step_check(world, "document_tabs", "then_closing_open_and_active");
}

#[given("another part was active before the new part was created")]
fn given_closing_previous_part(world: &mut BddWorld) {
    set_flag(world, "document_tabs.given_closing_previous_part", true);
}

#[when("I accept the suggested file name in the Save As dialog")]
fn when_closing_accept_suggested(world: &mut BddWorld) {
    step_op(world, "document_tabs", "when_closing_accept_suggested");
}

#[when("the user accepts the suggested file name in the Save As dialog")]
fn when_closing_accept_suggested_2(world: &mut BddWorld) {
    step_op(world, "document_tabs", "when_closing_accept_suggested_2");
}

#[given("an empty disposable output folder is available")]
fn given_closing_empty_output_folder(world: &mut BddWorld) {
    set_flag(
        world,
        "document_tabs.given_closing_empty_output_folder",
        true,
    );
}

#[when("the user navigates to the disposable output folder in Save As")]
fn when_closing_navigate_to_output_folder(world: &mut BddWorld) {
    step_op(
        world,
        "document_tabs",
        "when_closing_navigate_to_output_folder",
    );
}

#[then("the part file exists at the selected location")]
fn then_closing_file_exists(world: &mut BddWorld) {
    step_check(world, "document_tabs", "then_closing_file_exists");
}

#[then("the new part's tab disappears")]
fn then_closing_new_tab_gone(world: &mut BddWorld) {
    step_check(world, "document_tabs", "then_closing_new_tab_gone");
}

#[when("I choose Close")]
fn when_closing_choose_close(world: &mut BddWorld) {
    step_op(world, "document_tabs", "when_closing_choose_close");
}

#[when("the user chooses Close")]
fn when_closing_choose_close_2(world: &mut BddWorld) {
    step_op(world, "document_tabs", "when_closing_choose_close_2");
}

#[given("the drawing is active in the main document tab strip")]
fn given_detached_drawing_in_main_strip(world: &mut BddWorld) {
    set_flag(
        world,
        "document_tabs.given_detached_drawing_in_main_strip",
        true,
    );
}

#[when("I drag the drawing tab from the strip into the workspace")]
fn when_detached_drag_drawing_out(world: &mut BddWorld) {
    step_op(world, "document_tabs", "when_detached_drag_drawing_out");
}

#[when("the user drags the drawing tab from the strip into the workspace")]
fn when_detached_drag_drawing_out_2(world: &mut BddWorld) {
    step_op(world, "document_tabs", "when_detached_drag_drawing_out_2");
}

#[given("the user drags its tab into the workspace to detach it into a separate window")]
fn given_detached_detach_saved_drawing(world: &mut BddWorld) {
    set_flag(
        world,
        "document_tabs.given_detached_detach_saved_drawing",
        true,
    );
}

#[given("the user drags the drawing tab into the workspace to detach it into a separate window")]
fn given_detached_detach_saved_drawing_2(world: &mut BddWorld) {
    set_flag(
        world,
        "document_tabs.given_detached_detach_saved_drawing_2",
        true,
    );
}

#[then("the drawing is displayed in a separate window with its own document tab")]
fn then_detached_drawing_detached(world: &mut BddWorld) {
    step_check(world, "document_tabs", "then_detached_drawing_detached");
}

#[then("the drawing sheet remains visible in that window")]
fn then_detached_sheet_in_window(world: &mut BddWorld) {
    step_check(world, "document_tabs", "then_detached_sheet_in_window");
}

#[then("the part remains open in the main workspace")]
fn then_detached_part_in_main(world: &mut BddWorld) {
    step_check(world, "document_tabs", "then_detached_part_in_main");
}

#[when("I select another open part tab in the main workspace")]
fn when_detached_select_main_part_tab(world: &mut BddWorld) {
    step_op(world, "document_tabs", "when_detached_select_main_part_tab");
}

#[when("I select the part tab in the main workspace")]
fn when_detached_select_main_part_tab_2(world: &mut BddWorld) {
    step_op(
        world,
        "document_tabs",
        "when_detached_select_main_part_tab_2",
    );
}

#[when("the user selects another open part tab in the main workspace")]
fn when_detached_select_main_part_tab_3(world: &mut BddWorld) {
    step_op(
        world,
        "document_tabs",
        "when_detached_select_main_part_tab_3",
    );
}

#[when("the user selects the part tab in the main workspace")]
fn when_detached_select_main_part_tab_4(world: &mut BddWorld) {
    step_op(
        world,
        "document_tabs",
        "when_detached_select_main_part_tab_4",
    );
}

#[then("that part becomes active in the main workspace")]
fn then_detached_that_part_active(world: &mut BddWorld) {
    step_check(world, "document_tabs", "then_detached_that_part_active");
}

#[then("the drawing remains open in its separate window")]
fn then_detached_drawing_window_remains(world: &mut BddWorld) {
    step_check(
        world,
        "document_tabs",
        "then_detached_drawing_window_remains",
    );
}

#[then("the detached drawing remains open")]
fn then_detached_drawing_window_remains_2(world: &mut BddWorld) {
    step_check(
        world,
        "document_tabs",
        "then_detached_drawing_window_remains_2",
    );
}

#[given("the drawing has a document tab in that window")]
fn given_detached_drawing_window_remains(world: &mut BddWorld) {
    set_flag(
        world,
        "document_tabs.given_detached_drawing_window_remains",
        true,
    );
}

#[given("a drawing is open in a separate window in the MCAD Software")]
fn given_detached_drawing_in_window(world: &mut BddWorld) {
    set_flag(
        world,
        "document_tabs.given_detached_drawing_in_window",
        true,
    );
}

#[when("I open the detached drawing tab context menu")]
fn when_detached_open_detached_menu(world: &mut BddWorld) {
    step_op(world, "document_tabs", "when_detached_open_detached_menu");
}

#[when("the user opens the detached drawing tab context menu")]
fn when_detached_open_detached_menu_2(world: &mut BddWorld) {
    step_op(world, "document_tabs", "when_detached_open_detached_menu_2");
}
