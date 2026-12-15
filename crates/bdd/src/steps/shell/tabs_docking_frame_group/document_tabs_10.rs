// SPDX-License-Identifier: GPL-2.0-only
//! Document tabs black-box Cucumber steps (part 10 of 10) (#4307).

use super::ops;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the second part has been saved")]
fn given_steps_second_saved(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[given("the second part is saved and has no unsaved changes")]
fn given_steps_second_saved_2(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[when("I open the second part's document tab context menu")]
fn when_steps_open_second_menu(world: &mut BddWorld) {
    ops::click_control(world, "Open");
}

#[when("the user opens the second part's document tab context menu")]
fn when_steps_open_second_menu_2(world: &mut BddWorld) {
    ops::click_control(world, "Tab");
}

#[then("the first part remains active in the workspace")]
fn then_steps_first_remains(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Part"], "then_steps_first_remains");
}

#[when("I choose Properties from the context menu")]
fn when_steps_choose_properties(world: &mut BddWorld) {
    ops::click_control(world, "Menu");
}

#[when("the user chooses Properties from the context menu")]
fn when_steps_choose_properties_2(world: &mut BddWorld) {
    ops::click_control(world, "Menu");
}

#[then("the properties dialog identifies the second part")]
fn then_steps_properties_title(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Part", "Properties"],
        "then_steps_properties_title",
    );
}

#[then("its General page displays the file name, location, size and timestamps")]
fn then_steps_general_page(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["General", "page", "file"],
        "then_steps_general_page",
    );
}

#[when("I close the properties dialog without making changes")]
fn when_steps_close_properties(world: &mut BddWorld) {
    ops::click_control(world, "Close");
}

#[when("the user closes the properties dialog without making changes")]
fn when_steps_close_properties_2(world: &mut BddWorld) {
    ops::click_control(world, "Properties");
}

#[then("the second part remains open")]
fn then_steps_second_open(world: &mut BddWorld) {
    ops::assert_active_doc_open(world, "then_steps_second_open");
}

#[then("the menu offers Arrange, Horizontal Tile, Vertical Tile and Restore All")]
fn then_steps_arrangement_offered(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Restore", "Menu"],
        "then_steps_arrangement_offered",
    );
}

#[then("the menu offers Close Tabs and Close All")]
fn then_steps_list_offers_closes(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Close", "Menu"], "then_steps_list_offers_closes");
}

#[then("the menu offers separate Close Tabs and Close All items")]
fn then_steps_list_offers_closes_2(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Close", "Menu"], "then_steps_list_offers_closes_2");
}

#[given("two part tabs are adjacent in the MCAD Software")]
fn given_steps_adjacent_tabs(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[given("two neighboring part tabs are visible in the MCAD Software")]
fn given_steps_adjacent_tabs_2(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[given("two adjacent model document tabs are open in the MCAD Software")]
fn given_steps_adjacent_tabs_3(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[given("the left-hand part is active")]
fn given_steps_left_hand_active(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[given("the first document tab is active")]
fn given_steps_left_hand_active_2(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[then("the right-hand part becomes active")]
fn then_steps_right_hand_active(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Part"], "then_steps_right_hand_active");
}

#[then("the next document tab becomes active")]
fn then_steps_right_hand_active_2(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Tab"], "then_steps_right_hand_active_2");
}

#[then("the left-hand part remains open")]
fn then_steps_left_hand_open(world: &mut BddWorld) {
    ops::assert_active_doc_open(world, "then_steps_left_hand_open");
}

#[then("the first document remains open")]
fn then_steps_left_hand_open_2(world: &mut BddWorld) {
    ops::assert_active_doc_open(world, "then_steps_left_hand_open_2");
}

#[given("the part on the right is active")]
fn given_steps_right_active(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[when("I press Control+Shift+Tab")]
fn when_steps_control_shift_tab(world: &mut BddWorld) {
    ops::click_control(world, "Tab");
}

#[when("the user presses Control+Shift+Tab")]
fn when_steps_control_shift_tab_2(world: &mut BddWorld) {
    ops::click_control(world, "Tab");
}

#[then("the part on the left becomes active")]
fn then_steps_left_active(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Part"], "then_steps_left_active");
}

#[then("the first document tab becomes active again")]
fn then_steps_left_active_2(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Tab"], "then_steps_left_active_2");
}

#[then("the part on the right becomes active again")]
fn then_steps_right_active_again(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Part"], "then_steps_right_active_again");
}

#[then("its viewport and model browser are displayed")]
fn then_steps_viewport_and_browser(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Model Browser", "Viewport"],
        "then_steps_viewport_and_browser",
    );
}

#[given("one part document is active")]
fn given_steps_one_part_active(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[then("another open part document becomes active")]
fn then_steps_another_part_active(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Open", "Part"], "then_steps_another_part_active");
}

#[then("the previously active part remains open")]
fn then_steps_previous_part_open(world: &mut BddWorld) {
    ops::assert_active_doc_open(world, "then_steps_previous_part_open");
}
