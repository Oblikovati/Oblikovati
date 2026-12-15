// SPDX-License-Identifier: GPL-2.0-only
//! Document tabs black-box Cucumber steps (part 9 of 10) (#4307).

use crate::steps::shell::helpers::{set_flag, step_check, step_op};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user selects the second part's document tab")]
fn when_steps_select_second(world: &mut BddWorld) {
    step_op(world, "document_tabs", "when_steps_select_second");
}

#[when("I select the first part's document tab")]
fn when_steps_select_first(world: &mut BddWorld) {
    step_op(world, "document_tabs", "when_steps_select_first");
}

#[when("the user selects the first part's document tab")]
fn when_steps_select_first_2(world: &mut BddWorld) {
    step_op(world, "document_tabs", "when_steps_select_first_2");
}

#[then("the second part becomes active")]
fn then_steps_second_is_active(world: &mut BddWorld) {
    step_check(world, "document_tabs", "then_steps_second_is_active");
}

#[then("its rectangular profile appears in the viewport")]
fn then_steps_rectangle_appears(world: &mut BddWorld) {
    step_check(world, "document_tabs", "then_steps_rectangle_appears");
}

#[then("the model browser shows the second part")]
fn then_steps_browser_second(world: &mut BddWorld) {
    step_check(world, "document_tabs", "then_steps_browser_second");
}

#[then("the first part becomes active")]
fn then_steps_first_is_active(world: &mut BddWorld) {
    step_check(world, "document_tabs", "then_steps_first_is_active");
}

#[then("its model browser and viewport are displayed")]
fn then_steps_browser_and_viewport(world: &mut BddWorld) {
    step_check(world, "document_tabs", "then_steps_browser_and_viewport");
}

#[then("the second part remains available as an open tab")]
fn then_steps_second_tab_remains(world: &mut BddWorld) {
    step_check(world, "document_tabs", "then_steps_second_tab_remains");
}

#[then("the next document remains open")]
fn then_steps_second_tab_remains_2(world: &mut BddWorld) {
    step_check(world, "document_tabs", "then_steps_second_tab_remains_2");
}

#[when("I open the document tab's context menu")]
fn when_steps_open_menu(world: &mut BddWorld) {
    step_op(world, "document_tabs", "when_steps_open_menu");
}

#[when("the user opens the document tab's context menu")]
fn when_steps_open_menu_2(world: &mut BddWorld) {
    step_op(world, "document_tabs", "when_steps_open_menu_2");
}

#[then("the menu offers Close, Close Tabs, Close All, Save and Properties")]
fn then_steps_menu_entries(world: &mut BddWorld) {
    step_check(world, "document_tabs", "then_steps_menu_entries");
}

#[then("it displays shortcuts for Close and Save")]
fn then_steps_menu_shortcuts(world: &mut BddWorld) {
    step_check(world, "document_tabs", "then_steps_menu_shortcuts");
}

#[when("I dismiss the menu")]
fn when_steps_dismiss_menu(world: &mut BddWorld) {
    step_op(world, "document_tabs", "when_steps_dismiss_menu");
}

#[when("the user dismisses the menu")]
fn when_steps_dismiss_menu_2(world: &mut BddWorld) {
    step_op(world, "document_tabs", "when_steps_dismiss_menu_2");
}

#[then("the document remains active")]
fn then_steps_document_remains(world: &mut BddWorld) {
    step_check(world, "document_tabs", "then_steps_document_remains");
}

#[given("document tabs are visible")]
fn given_steps_tabs_visible(world: &mut BddWorld) {
    set_flag(world, "document_tabs.given_steps_tabs_visible", true);
}

#[when("I clear Document Tabs in the View tab's User Interface menu")]
fn when_steps_toggle_tabs(world: &mut BddWorld) {
    step_op(world, "document_tabs", "when_steps_toggle_tabs");
}

#[when("I select Document Tabs in the same menu")]
fn when_steps_toggle_tabs_2(world: &mut BddWorld) {
    step_op(world, "document_tabs", "when_steps_toggle_tabs_2");
}

#[when("the user clears Document Tabs in the View tab's User Interface menu")]
fn when_steps_toggle_tabs_3(world: &mut BddWorld) {
    step_op(world, "document_tabs", "when_steps_toggle_tabs_3");
}

#[when("the user selects Document Tabs in the same menu")]
fn when_steps_toggle_tabs_4(world: &mut BddWorld) {
    step_op(world, "document_tabs", "when_steps_toggle_tabs_4");
}

#[given("document tabs are hidden")]
fn given_steps_tabs_hidden(world: &mut BddWorld) {
    set_flag(world, "document_tabs.given_steps_tabs_hidden", true);
}

#[then("the document tab strip disappears")]
fn then_steps_strip_gone(world: &mut BddWorld) {
    step_check(world, "document_tabs", "then_steps_strip_gone");
}

#[then("the document tab strip reappears")]
fn then_steps_strip_back(world: &mut BddWorld) {
    step_check(world, "document_tabs", "then_steps_strip_back");
}

#[then("the open documents are available as tabs")]
fn then_steps_all_tabs(world: &mut BddWorld) {
    step_check(world, "document_tabs", "then_steps_all_tabs");
}

#[when("I open the Switch menu on the View tab")]
fn when_steps_open_switch(world: &mut BddWorld) {
    step_op(world, "document_tabs", "when_steps_open_switch");
}

#[when("the user opens the Switch menu on the View tab")]
fn when_steps_open_switch_2(world: &mut BddWorld) {
    step_op(world, "document_tabs", "when_steps_open_switch_2");
}

#[then("the menu lists open windows and offers More Windows")]
fn then_steps_switch_entries(world: &mut BddWorld) {
    step_check(world, "document_tabs", "then_steps_switch_entries");
}

#[when("I choose More Windows")]
fn when_steps_more_windows(world: &mut BddWorld) {
    step_op(world, "document_tabs", "when_steps_more_windows");
}

#[when("the user chooses More Windows")]
fn when_steps_more_windows_2(world: &mut BddWorld) {
    step_op(world, "document_tabs", "when_steps_more_windows_2");
}

#[then("a Select Window dialog displays a scrollable list of open documents")]
fn then_steps_select_window_list(world: &mut BddWorld) {
    step_check(world, "document_tabs", "then_steps_select_window_list");
}

#[then("the dialog offers OK and Cancel")]
fn then_steps_ok_and_cancel(world: &mut BddWorld) {
    step_check(world, "document_tabs", "then_steps_ok_and_cancel");
}

#[then("the dialog offers OK and cancels")]
fn then_steps_ok_and_cancel_2(world: &mut BddWorld) {
    step_check(world, "document_tabs", "then_steps_ok_and_cancel_2");
}

#[when("I press Control+Tab")]
fn when_steps_control_tab(world: &mut BddWorld) {
    step_op(world, "document_tabs", "when_steps_control_tab");
}

#[when("the user presses Control+Tab")]
fn when_steps_control_tab_2(world: &mut BddWorld) {
    step_op(world, "document_tabs", "when_steps_control_tab_2");
}
