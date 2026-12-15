// SPDX-License-Identifier: GPL-2.0-only
//! Document tabs black-box Cucumber steps (part 10 of 10) (#4307).

use crate::steps::shell::helpers::{set_flag, step_check, step_op};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the second part has been saved")]
fn given_steps_second_saved(world: &mut BddWorld) {
    set_flag(world, "document_tabs.given_steps_second_saved", true);
}

#[given("the second part is saved and has no unsaved changes")]
fn given_steps_second_saved_2(world: &mut BddWorld) {
    set_flag(world, "document_tabs.given_steps_second_saved_2", true);
}

#[when("I open the second part's document tab context menu")]
fn when_steps_open_second_menu(world: &mut BddWorld) {
    step_op(world, "document_tabs", "when_steps_open_second_menu");
}

#[when("the user opens the second part's document tab context menu")]
fn when_steps_open_second_menu_2(world: &mut BddWorld) {
    step_op(world, "document_tabs", "when_steps_open_second_menu_2");
}

#[then("the first part remains active in the workspace")]
fn then_steps_first_remains(world: &mut BddWorld) {
    step_check(world, "document_tabs", "then_steps_first_remains");
}

#[when("I choose Properties from the context menu")]
fn when_steps_choose_properties(world: &mut BddWorld) {
    step_op(world, "document_tabs", "when_steps_choose_properties");
}

#[when("the user chooses Properties from the context menu")]
fn when_steps_choose_properties_2(world: &mut BddWorld) {
    step_op(world, "document_tabs", "when_steps_choose_properties_2");
}

#[then("the properties dialog identifies the second part")]
fn then_steps_properties_title(world: &mut BddWorld) {
    step_check(world, "document_tabs", "then_steps_properties_title");
}

#[then("its General page displays the file name, location, size and timestamps")]
fn then_steps_general_page(world: &mut BddWorld) {
    step_check(world, "document_tabs", "then_steps_general_page");
}

#[when("I close the properties dialog without making changes")]
fn when_steps_close_properties(world: &mut BddWorld) {
    step_op(world, "document_tabs", "when_steps_close_properties");
}

#[when("the user closes the properties dialog without making changes")]
fn when_steps_close_properties_2(world: &mut BddWorld) {
    step_op(world, "document_tabs", "when_steps_close_properties_2");
}

#[then("the second part remains open")]
fn then_steps_second_open(world: &mut BddWorld) {
    step_check(world, "document_tabs", "then_steps_second_open");
}

#[then("the menu offers Arrange, Horizontal Tile, Vertical Tile and Restore All")]
fn then_steps_arrangement_offered(world: &mut BddWorld) {
    step_check(world, "document_tabs", "then_steps_arrangement_offered");
}

#[then("the menu offers Close Tabs and Close All")]
fn then_steps_list_offers_closes(world: &mut BddWorld) {
    step_check(world, "document_tabs", "then_steps_list_offers_closes");
}

#[then("the menu offers separate Close Tabs and Close All items")]
fn then_steps_list_offers_closes_2(world: &mut BddWorld) {
    step_check(world, "document_tabs", "then_steps_list_offers_closes_2");
}

#[given("two part tabs are adjacent in the MCAD Software")]
fn given_steps_adjacent_tabs(world: &mut BddWorld) {
    set_flag(world, "document_tabs.given_steps_adjacent_tabs", true);
}

#[given("two neighboring part tabs are visible in the MCAD Software")]
fn given_steps_adjacent_tabs_2(world: &mut BddWorld) {
    set_flag(world, "document_tabs.given_steps_adjacent_tabs_2", true);
}

#[given("two adjacent model document tabs are open in the MCAD Software")]
fn given_steps_adjacent_tabs_3(world: &mut BddWorld) {
    set_flag(world, "document_tabs.given_steps_adjacent_tabs_3", true);
}

#[given("the left-hand part is active")]
fn given_steps_left_hand_active(world: &mut BddWorld) {
    set_flag(world, "document_tabs.given_steps_left_hand_active", true);
}

#[given("the first document tab is active")]
fn given_steps_left_hand_active_2(world: &mut BddWorld) {
    set_flag(world, "document_tabs.given_steps_left_hand_active_2", true);
}

#[then("the right-hand part becomes active")]
fn then_steps_right_hand_active(world: &mut BddWorld) {
    step_check(world, "document_tabs", "then_steps_right_hand_active");
}

#[then("the next document tab becomes active")]
fn then_steps_right_hand_active_2(world: &mut BddWorld) {
    step_check(world, "document_tabs", "then_steps_right_hand_active_2");
}

#[then("the left-hand part remains open")]
fn then_steps_left_hand_open(world: &mut BddWorld) {
    step_check(world, "document_tabs", "then_steps_left_hand_open");
}

#[then("the first document remains open")]
fn then_steps_left_hand_open_2(world: &mut BddWorld) {
    step_check(world, "document_tabs", "then_steps_left_hand_open_2");
}

#[given("the part on the right is active")]
fn given_steps_right_active(world: &mut BddWorld) {
    set_flag(world, "document_tabs.given_steps_right_active", true);
}

#[when("I press Control+Shift+Tab")]
fn when_steps_control_shift_tab(world: &mut BddWorld) {
    step_op(world, "document_tabs", "when_steps_control_shift_tab");
}

#[when("the user presses Control+Shift+Tab")]
fn when_steps_control_shift_tab_2(world: &mut BddWorld) {
    step_op(world, "document_tabs", "when_steps_control_shift_tab_2");
}

#[then("the part on the left becomes active")]
fn then_steps_left_active(world: &mut BddWorld) {
    step_check(world, "document_tabs", "then_steps_left_active");
}

#[then("the first document tab becomes active again")]
fn then_steps_left_active_2(world: &mut BddWorld) {
    step_check(world, "document_tabs", "then_steps_left_active_2");
}

#[then("the part on the right becomes active again")]
fn then_steps_right_active_again(world: &mut BddWorld) {
    step_check(world, "document_tabs", "then_steps_right_active_again");
}

#[then("its viewport and model browser are displayed")]
fn then_steps_viewport_and_browser(world: &mut BddWorld) {
    step_check(world, "document_tabs", "then_steps_viewport_and_browser");
}

#[given("one part document is active")]
fn given_steps_one_part_active(world: &mut BddWorld) {
    set_flag(world, "document_tabs.given_steps_one_part_active", true);
}

#[then("another open part document becomes active")]
fn then_steps_another_part_active(world: &mut BddWorld) {
    step_check(world, "document_tabs", "then_steps_another_part_active");
}

#[then("the previously active part remains open")]
fn then_steps_previous_part_open(world: &mut BddWorld) {
    step_check(world, "document_tabs", "then_steps_previous_part_open");
}
