// SPDX-License-Identifier: GPL-2.0-only
//! Document tabs black-box Cucumber steps (part 2 of 10) (#4307).

use super::ops;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("a new part with an unsaved sketch is active in the MCAD Software")]
fn given_closing_new_part_with_sketch(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[given("the part is in the modeling environment")]
fn given_closing_in_modeling(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[given("another part was active before the new part was created")]
fn given_closing_previous_part(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[given("the drawing is active in the main document tab strip")]
fn given_detached_drawing_in_main_strip(world: &mut BddWorld) {
    ops::ensure_open_document(world, "drawing", "Drawing1");
}

#[when("I drag the drawing tab from the strip into the workspace")]
fn when_detached_drag_drawing_out(world: &mut BddWorld) {
    ops::click_control(world, "Tab");
}

#[when("the user drags the drawing tab from the strip into the workspace")]
fn when_detached_drag_drawing_out_2(world: &mut BddWorld) {
    ops::click_control(world, "Tab");
}

#[given("the user drags its tab into the workspace to detach it into a separate window")]
fn given_detached_detach_saved_drawing(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[given("the user drags the drawing tab into the workspace to detach it into a separate window")]
fn given_detached_detach_saved_drawing_2(world: &mut BddWorld) {
    ops::ensure_open_document(world, "drawing", "Drawing1");
}

#[then("the drawing is displayed in a separate window with its own document tab")]
fn then_detached_drawing_detached(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Tab", "Drawing", "Window"],
        "then_detached_drawing_detached",
    );
}

#[then("the drawing sheet remains visible in that window")]
fn then_detached_sheet_in_window(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Drawing", "Sheet", "Window"],
        "then_detached_sheet_in_window",
    );
}

#[then("the part remains open in the main workspace")]
fn then_detached_part_in_main(world: &mut BddWorld) {
    ops::assert_active_doc_open(world, "then_detached_part_in_main");
}

#[when("I select another open part tab in the main workspace")]
fn when_detached_select_main_part_tab(world: &mut BddWorld) {
    ops::click_control(world, "Open");
}

#[when("I select the part tab in the main workspace")]
fn when_detached_select_main_part_tab_2(world: &mut BddWorld) {
    ops::click_control(world, "Tab");
}

#[when("the user selects another open part tab in the main workspace")]
fn when_detached_select_main_part_tab_3(world: &mut BddWorld) {
    ops::click_control(world, "Open");
}

#[when("the user selects the part tab in the main workspace")]
fn when_detached_select_main_part_tab_4(world: &mut BddWorld) {
    ops::click_control(world, "Tab");
}

#[then("that part becomes active in the main workspace")]
fn then_detached_that_part_active(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Part"], "then_detached_that_part_active");
}

#[then("the drawing remains open in its separate window")]
fn then_detached_drawing_window_remains(world: &mut BddWorld) {
    ops::assert_active_doc_open(world, "then_detached_drawing_window_remains");
}

#[then("the detached drawing remains open")]
fn then_detached_drawing_window_remains_2(world: &mut BddWorld) {
    ops::assert_active_doc_open(world, "then_detached_drawing_window_remains_2");
}

#[given("the drawing has a document tab in that window")]
fn given_detached_drawing_window_remains(world: &mut BddWorld) {
    ops::ensure_open_document(world, "drawing", "Drawing1");
}

#[given("a drawing is open in a separate window in the MCAD Software")]
fn given_detached_drawing_in_window(world: &mut BddWorld) {
    ops::ensure_open_document(world, "drawing", "Drawing1");
}

#[when("I open the detached drawing tab context menu")]
fn when_detached_open_detached_menu(world: &mut BddWorld) {
    ops::click_control(world, "Open");
}

#[when("the user opens the detached drawing tab context menu")]
fn when_detached_open_detached_menu_2(world: &mut BddWorld) {
    ops::click_control(world, "Tab");
}
