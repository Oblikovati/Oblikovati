// SPDX-License-Identifier: GPL-2.0-only
//! Home and recent documents black-box Cucumber steps (part 9 of 10) (#4307).

use crate::steps::shell::helpers::{set_flag, step_check, step_op};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("several recent documents are displayed in List View")]
fn given_steps_displayed_as_list(world: &mut BddWorld) {
    set_flag(world, "home_recent.given_steps_displayed_as_list", true);
}

#[given("recent documents with different names are displayed in List View")]
fn given_steps_displayed_as_list_2(world: &mut BddWorld) {
    set_flag(world, "home_recent.given_steps_displayed_as_list_2", true);
}

#[given("two recent parts are displayed in List View")]
fn given_steps_displayed_as_list_3(world: &mut BddWorld) {
    set_flag(world, "home_recent.given_steps_displayed_as_list_3", true);
}

#[given("recent parts and assemblies are displayed in List View")]
fn given_steps_displayed_as_list_4(world: &mut BddWorld) {
    set_flag(world, "home_recent.given_steps_displayed_as_list_4", true);
}

#[given("a recent part is displayed in List View")]
fn given_steps_displayed_as_list_5(world: &mut BddWorld) {
    set_flag(world, "home_recent.given_steps_displayed_as_list_5", true);
}

#[when("the user enters \"Part26\" in Search recent")]
fn when_steps_enter_part26(world: &mut BddWorld) {
    step_op(world, "home_recent", "when_steps_enter_part26");
}

#[when(regex = r#"^I enter "Part26" in Search recent$"#)]
fn when_steps_enter_part26_2(world: &mut BddWorld) {
    step_op(world, "home_recent", "when_steps_enter_part26_2");
}

#[when("the user activates the Search control")]
fn when_steps_activate_search(world: &mut BddWorld) {
    step_op(world, "home_recent", "when_steps_activate_search");
}

#[when("I activate the Search control")]
fn when_steps_activate_search_2(world: &mut BddWorld) {
    step_op(world, "home_recent", "when_steps_activate_search_2");
}

#[when("the user activates the Search control again")]
fn when_steps_activate_search_3(world: &mut BddWorld) {
    step_op(world, "home_recent", "when_steps_activate_search_3");
}

#[when("I activate the Search control again")]
fn when_steps_activate_search_4(world: &mut BddWorld) {
    step_op(world, "home_recent", "when_steps_activate_search_4");
}

#[then("the recent list shows the matching part")]
fn then_steps_shows_match(world: &mut BddWorld) {
    step_check(world, "home_recent", "then_steps_shows_match");
}

#[then("the recent list displays the matching part")]
fn then_steps_shows_match_2(world: &mut BddWorld) {
    step_check(world, "home_recent", "then_steps_shows_match_2");
}

#[then("the matching part is displayed")]
fn then_steps_shows_match_3(world: &mut BddWorld) {
    step_check(world, "home_recent", "then_steps_shows_match_3");
}

#[then("the matching part is displayed again")]
fn then_steps_shows_match_4(world: &mut BddWorld) {
    step_check(world, "home_recent", "then_steps_shows_match_4");
}

#[then("the other previously visible documents are not displayed")]
fn then_steps_others_hidden(world: &mut BddWorld) {
    step_check(world, "home_recent", "then_steps_others_hidden");
}

#[when("the user clears the search field with its clear control")]
fn when_steps_clear_field(world: &mut BddWorld) {
    step_op(world, "home_recent", "when_steps_clear_field");
}

#[when("I clear the search field with its clear control")]
fn when_steps_clear_field_2(world: &mut BddWorld) {
    step_op(world, "home_recent", "when_steps_clear_field_2");
}

#[then("the search field is empty")]
fn then_steps_field_empty(world: &mut BddWorld) {
    step_check(world, "home_recent", "then_steps_field_empty");
}

#[then("the filtered result remains displayed")]
fn then_steps_filtered_remains(world: &mut BddWorld) {
    step_check(world, "home_recent", "then_steps_filtered_remains");
}

#[then("the other recent documents are displayed again")]
fn then_steps_others_back(world: &mut BddWorld) {
    step_check(world, "home_recent", "then_steps_others_back");
}

#[then("the broader recent-document list is displayed again")]
fn then_steps_others_back_2(world: &mut BddWorld) {
    step_check(world, "home_recent", "then_steps_others_back_2");
}

#[then("the broader recent list is displayed")]
fn then_steps_others_back_3(world: &mut BddWorld) {
    step_check(world, "home_recent", "then_steps_others_back_3");
}

#[given("the user has searched recent documents for \"Part26\"")]
fn given_steps_searched(world: &mut BddWorld) {
    set_flag(world, "home_recent.given_steps_searched", true);
}

#[given(regex = r#"^I have searched recent documents for "Part26"$"#)]
fn given_steps_searched_2(world: &mut BddWorld) {
    set_flag(world, "home_recent.given_steps_searched_2", true);
}

#[then("a Search History panel appears beneath the field")]
fn then_steps_history_panel(world: &mut BddWorld) {
    step_check(world, "home_recent", "then_steps_history_panel");
}

#[then(regex = r#"^it includes "Part26"$"#)]
fn then_steps_history_includes(world: &mut BddWorld) {
    step_check(world, "home_recent", "then_steps_history_includes");
}

#[then("it includes \"Part26\" preceded by a history symbol")]
fn then_steps_history_includes_2(world: &mut BddWorld) {
    step_check(world, "home_recent", "then_steps_history_includes_2");
}

#[when("the user selects Grid View")]
fn when_steps_select_grid(world: &mut BddWorld) {
    step_op(world, "home_recent", "when_steps_select_grid");
}

#[when("I select Grid View")]
fn when_steps_select_grid_2(world: &mut BddWorld) {
    step_op(world, "home_recent", "when_steps_select_grid_2");
}

#[when("the user switches to Grid View")]
fn when_steps_select_grid_3(world: &mut BddWorld) {
    step_op(world, "home_recent", "when_steps_select_grid_3");
}

#[when("I switch to Grid View")]
fn when_steps_select_grid_4(world: &mut BddWorld) {
    step_op(world, "home_recent", "when_steps_select_grid_4");
}

#[then("recent documents appear as a grid of thumbnail cards")]
fn then_steps_grid_cards(world: &mut BddWorld) {
    step_check(world, "home_recent", "then_steps_grid_cards");
}

#[then("each visible card shows a document name and date")]
fn then_steps_card_facts(world: &mut BddWorld) {
    step_check(world, "home_recent", "then_steps_card_facts");
}

#[then("a Sort by control is displayed")]
fn then_steps_sort_shown(world: &mut BddWorld) {
    step_check(world, "home_recent", "then_steps_sort_shown");
}

#[when("the user selects List View")]
fn when_steps_select_list(world: &mut BddWorld) {
    step_op(world, "home_recent", "when_steps_select_list");
}
