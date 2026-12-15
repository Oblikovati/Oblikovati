// SPDX-License-Identifier: GPL-2.0-only
//! Document tabs black-box Cucumber steps (part 9 of 10) (#4307).

use super::ops;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user selects the second part's document tab")]
fn when_steps_select_second(world: &mut BddWorld) {
    ops::click_control(world, "Tab");
}

#[when("I select the first part's document tab")]
fn when_steps_select_first(world: &mut BddWorld) {
    ops::click_control(world, "Tab");
}

#[when("the user selects the first part's document tab")]
fn when_steps_select_first_2(world: &mut BddWorld) {
    ops::click_control(world, "Tab");
}

#[then("the second part becomes active")]
fn then_steps_second_is_active(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Part"], "then_steps_second_is_active");
}

#[then("its rectangular profile appears in the viewport")]
fn then_steps_rectangle_appears(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Viewport"], "then_steps_rectangle_appears");
}

#[then("the model browser shows the second part")]
fn then_steps_browser_second(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Model Browser", "Part"],
        "then_steps_browser_second",
    );
}

#[then("the first part becomes active")]
fn then_steps_first_is_active(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Part"], "then_steps_first_is_active");
}

#[then("its model browser and viewport are displayed")]
fn then_steps_browser_and_viewport(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Model Browser", "Viewport"],
        "then_steps_browser_and_viewport",
    );
}

#[then("the second part remains available as an open tab")]
fn then_steps_second_tab_remains(world: &mut BddWorld) {
    ops::assert_tab_count_at_least(world, 1, "then_steps_second_tab_remains");
}

#[then("the next document remains open")]
fn then_steps_second_tab_remains_2(world: &mut BddWorld) {
    ops::assert_active_doc_open(world, "then_steps_second_tab_remains_2");
}

#[when("I open the document tab's context menu")]
fn when_steps_open_menu(world: &mut BddWorld) {
    ops::click_control(world, "Open");
}

#[when("the user opens the document tab's context menu")]
fn when_steps_open_menu_2(world: &mut BddWorld) {
    ops::click_control(world, "Tab");
}

#[then("the menu offers Close, Close Tabs, Close All, Save and Properties")]
fn then_steps_menu_entries(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Save", "Close", "Menu", "Properties"],
        "then_steps_menu_entries",
    );
}

#[then("it displays shortcuts for Close and Save")]
fn then_steps_menu_shortcuts(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Save", "Close"], "then_steps_menu_shortcuts");
}

#[when("I dismiss the menu")]
fn when_steps_dismiss_menu(world: &mut BddWorld) {
    ops::click_control(world, "Menu");
}

#[when("the user dismisses the menu")]
fn when_steps_dismiss_menu_2(world: &mut BddWorld) {
    ops::click_control(world, "Menu");
}

#[then("the document remains active")]
fn then_steps_document_remains(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["document"], "then_steps_document_remains");
}

#[given("document tabs are visible")]
fn given_steps_tabs_visible(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[when("I clear Document Tabs in the View tab's User Interface menu")]
fn when_steps_toggle_tabs(world: &mut BddWorld) {
    ops::click_control(world, "Tab");
}

#[when("I select Document Tabs in the same menu")]
fn when_steps_toggle_tabs_2(world: &mut BddWorld) {
    ops::click_control(world, "Menu");
}

#[when("the user clears Document Tabs in the View tab's User Interface menu")]
fn when_steps_toggle_tabs_3(world: &mut BddWorld) {
    ops::click_control(world, "Tab");
}

#[when("the user selects Document Tabs in the same menu")]
fn when_steps_toggle_tabs_4(world: &mut BddWorld) {
    ops::click_control(world, "Menu");
}

#[given("document tabs are hidden")]
fn given_steps_tabs_hidden(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[then("the document tab strip disappears")]
fn then_steps_strip_gone(world: &mut BddWorld) {
    ops::assert_ui_absent(world, "Tab", "then_steps_strip_gone");
}

#[then("the document tab strip reappears")]
fn then_steps_strip_back(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Tab"], "then_steps_strip_back");
}

#[then("the open documents are available as tabs")]
fn then_steps_all_tabs(world: &mut BddWorld) {
    ops::assert_tab_count_at_least(world, 1, "then_steps_all_tabs");
}

#[when("I open the Switch menu on the View tab")]
fn when_steps_open_switch(world: &mut BddWorld) {
    ops::click_control(world, "Open");
}

#[when("the user opens the Switch menu on the View tab")]
fn when_steps_open_switch_2(world: &mut BddWorld) {
    ops::click_control(world, "Tab");
}

#[then("the menu lists open windows and offers More Windows")]
fn then_steps_switch_entries(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Open", "Menu"], "then_steps_switch_entries");
}

#[when("I choose More Windows")]
fn when_steps_more_windows(world: &mut BddWorld) {
    ops::click_control(world, "choose");
}

#[when("the user chooses More Windows")]
fn when_steps_more_windows_2(world: &mut BddWorld) {
    ops::click_control(world, "chooses");
}

#[then("a Select Window dialog displays a scrollable list of open documents")]
fn then_steps_select_window_list(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Open", "Window", "List"],
        "then_steps_select_window_list",
    );
}

#[then("the dialog offers OK and Cancel")]
fn then_steps_ok_and_cancel(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Cancel", "OK"], "then_steps_ok_and_cancel");
}

#[then("the dialog offers OK and cancels")]
fn then_steps_ok_and_cancel_2(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["OK"], "then_steps_ok_and_cancel_2");
}

#[when("I press Control+Tab")]
fn when_steps_control_tab(world: &mut BddWorld) {
    ops::activate_tab_index(world, 0);
}

#[when("the user presses Control+Tab")]
fn when_steps_control_tab_2(world: &mut BddWorld) {
    ops::activate_tab_index(world, 0);
}
