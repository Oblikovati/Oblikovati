// SPDX-License-Identifier: GPL-2.0-only
//! Home and recent documents black-box Cucumber steps (part 7 of 10) (#4307).

use crate::steps::shell::helpers::{set_flag, step_check, step_op};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("no recent-document rows are checked")]
fn given_sort_and_rows_no_checks(world: &mut BddWorld) {
    set_flag(world, "home_recent.given_sort_and_rows_no_checks", true);
}

#[when("the user opens the actions menu on a recent part row")]
fn when_sort_and_rows_open_actions(world: &mut BddWorld) {
    step_op(world, "home_recent", "when_sort_and_rows_open_actions");
}

#[when("I open the actions menu on a recent part row")]
fn when_sort_and_rows_open_actions_2(world: &mut BddWorld) {
    step_op(world, "home_recent", "when_sort_and_rows_open_actions_2");
}

#[when("the user opens a recent row's actions menu")]
fn when_sort_and_rows_open_actions_3(world: &mut BddWorld) {
    step_op(world, "home_recent", "when_sort_and_rows_open_actions_3");
}

#[when("I open a recent row's actions menu")]
fn when_sort_and_rows_open_actions_4(world: &mut BddWorld) {
    step_op(world, "home_recent", "when_sort_and_rows_open_actions_4");
}

#[when("the user opens the part row's actions menu")]
fn when_sort_and_rows_open_actions_5(world: &mut BddWorld) {
    step_op(world, "home_recent", "when_sort_and_rows_open_actions_5");
}

#[when("I open the part row's actions menu")]
fn when_sort_and_rows_open_actions_6(world: &mut BddWorld) {
    step_op(world, "home_recent", "when_sort_and_rows_open_actions_6");
}

#[then("the menu offers Open and opens with options")]
fn then_sort_and_rows_menu_open(world: &mut BddWorld) {
    step_check(world, "home_recent", "then_sort_and_rows_menu_open");
}

#[then("the menu offers Open and Open with options")]
fn then_sort_and_rows_menu_open_2(world: &mut BddWorld) {
    step_check(world, "home_recent", "then_sort_and_rows_menu_open_2");
}

#[then("the menu offers Remove from Recent")]
fn then_sort_and_rows_menu_remove(world: &mut BddWorld) {
    step_check(world, "home_recent", "then_sort_and_rows_menu_remove");
}

#[then("the menu offers commands to open or explore the containing folder")]
fn then_sort_and_rows_menu_folder(world: &mut BddWorld) {
    step_check(world, "home_recent", "then_sort_and_rows_menu_folder");
}

#[then("the menu offers document properties")]
fn then_sort_and_rows_menu_properties(world: &mut BddWorld) {
    step_check(world, "home_recent", "then_sort_and_rows_menu_properties");
}

#[given("a recent-document checkbox is selected")]
fn given_sort_and_rows_one_checked(world: &mut BddWorld) {
    set_flag(world, "home_recent.given_sort_and_rows_one_checked", true);
}

#[given("the first part's row is checked")]
fn given_sort_and_rows_one_checked_2(world: &mut BddWorld) {
    set_flag(world, "home_recent.given_sort_and_rows_one_checked_2", true);
}

#[given("one part row is checked and no other rows are checked")]
fn given_sort_and_rows_one_checked_3(world: &mut BddWorld) {
    set_flag(world, "home_recent.given_sort_and_rows_one_checked_3", true);
}

#[then("the menu offers Open Selected and Remove Selected")]
fn then_sort_and_rows_menu_selected(world: &mut BddWorld) {
    step_check(world, "home_recent", "then_sort_and_rows_menu_selected");
}

#[when("the user checks a second recent-document row")]
fn when_sort_and_rows_check_second(world: &mut BddWorld) {
    step_op(world, "home_recent", "when_sort_and_rows_check_second");
}

#[when("I check a second recent-document row")]
fn when_sort_and_rows_check_second_2(world: &mut BddWorld) {
    step_op(world, "home_recent", "when_sort_and_rows_check_second_2");
}

#[then("both rows are checked and highlighted")]
fn then_sort_and_rows_both_checked(world: &mut BddWorld) {
    step_check(world, "home_recent", "then_sort_and_rows_both_checked");
}

#[then("both parts' rows are checked and highlighted")]
fn then_sort_and_rows_both_checked_2(world: &mut BddWorld) {
    step_check(world, "home_recent", "then_sort_and_rows_both_checked_2");
}

#[then("Open Selected and Remove Selected appear above the list")]
fn then_sort_and_rows_selected_shown(world: &mut BddWorld) {
    step_check(world, "home_recent", "then_sort_and_rows_selected_shown");
}

#[then("the selected-item actions remain visible")]
fn then_sort_and_rows_selected_shown_2(world: &mut BddWorld) {
    step_check(world, "home_recent", "then_sort_and_rows_selected_shown_2");
}

#[then("Open Selected and Remove Selected are displayed")]
fn then_sort_and_rows_selected_shown_3(world: &mut BddWorld) {
    step_check(world, "home_recent", "then_sort_and_rows_selected_shown_3");
}

#[then("Open Selected and Remove Selected remain displayed")]
fn then_sort_and_rows_selected_shown_4(world: &mut BddWorld) {
    step_check(world, "home_recent", "then_sort_and_rows_selected_shown_4");
}

#[when("the user clears the second row's checkbox")]
fn when_sort_and_rows_clear_second(world: &mut BddWorld) {
    step_op(world, "home_recent", "when_sort_and_rows_clear_second");
}

#[when("I clear the second row's checkbox")]
fn when_sort_and_rows_clear_second_2(world: &mut BddWorld) {
    step_op(world, "home_recent", "when_sort_and_rows_clear_second_2");
}

#[then("the first row remains checked")]
fn then_sort_and_rows_first_checked(world: &mut BddWorld) {
    step_check(world, "home_recent", "then_sort_and_rows_first_checked");
}

#[when("the user clears the first row's checkbox")]
fn when_sort_and_rows_clear_first(world: &mut BddWorld) {
    step_op(world, "home_recent", "when_sort_and_rows_clear_first");
}

#[when("I clear the first row's checkbox")]
fn when_sort_and_rows_clear_first_2(world: &mut BddWorld) {
    step_op(world, "home_recent", "when_sort_and_rows_clear_first_2");
}

#[then("no recent-document rows are checked")]
fn then_sort_and_rows_none_checked(world: &mut BddWorld) {
    step_check(world, "home_recent", "then_sort_and_rows_none_checked");
}

#[then("Open Selected and Remove Selected are no longer displayed above the list")]
fn then_sort_and_rows_selected_gone(world: &mut BddWorld) {
    step_check(world, "home_recent", "then_sort_and_rows_selected_gone");
}

#[then("Open Selected and Remove Selected are no longer displayed")]
fn then_sort_and_rows_selected_gone_2(world: &mut BddWorld) {
    step_check(world, "home_recent", "then_sort_and_rows_selected_gone_2");
}

#[then("Open Selected and Remove Selected remain absent")]
fn then_sort_and_rows_selected_gone_3(world: &mut BddWorld) {
    step_check(world, "home_recent", "then_sort_and_rows_selected_gone_3");
}

#[given("an unpinned recent part is displayed in Grid View")]
fn given_sort_and_rows_unpinned_in_grid(world: &mut BddWorld) {
    set_flag(
        world,
        "home_recent.given_sort_and_rows_unpinned_in_grid",
        true,
    );
}

#[when("the user hovers over the part's card")]
fn when_sort_and_rows_hover_card(world: &mut BddWorld) {
    step_op(world, "home_recent", "when_sort_and_rows_hover_card");
}

#[when("I hover over the part's card")]
fn when_sort_and_rows_hover_card_2(world: &mut BddWorld) {
    step_op(world, "home_recent", "when_sort_and_rows_hover_card_2");
}
