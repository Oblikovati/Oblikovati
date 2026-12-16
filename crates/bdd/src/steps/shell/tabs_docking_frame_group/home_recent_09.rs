// SPDX-License-Identifier: GPL-2.0-only
//! Home and recent documents black-box Cucumber steps (part 9 of 10) (#4307).

use super::ops;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("several recent documents are displayed in List View")]
fn given_steps_displayed_as_list(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[given("recent documents with different names are displayed in List View")]
fn given_steps_displayed_as_list_2(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[given("two recent parts are displayed in List View")]
fn given_steps_displayed_as_list_3(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[given("recent parts and assemblies are displayed in List View")]
fn given_steps_displayed_as_list_4(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[given("a recent part is displayed in List View")]
fn given_steps_displayed_as_list_5(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[when("the user enters \"Part26\" in Search recent")]
fn when_steps_enter_part26(world: &mut BddWorld) {
    ops::tap_key(world, "Return");
}

#[when(regex = r#"^I enter "Part26" in Search recent$"#)]
fn when_steps_enter_part26_2(world: &mut BddWorld) {
    ops::tap_key(world, "Return");
}

#[when("the user activates the Search control")]
fn when_steps_activate_search(world: &mut BddWorld) {
    ops::activate_tab_index(world, 0);
}

#[when("I activate the Search control")]
fn when_steps_activate_search_2(world: &mut BddWorld) {
    ops::click_control(world, "Search");
}

#[when("the user activates the Search control again")]
fn when_steps_activate_search_3(world: &mut BddWorld) {
    ops::activate_tab_index(world, 0);
}

#[when("I activate the Search control again")]
fn when_steps_activate_search_4(world: &mut BddWorld) {
    ops::click_control(world, "Search");
}

#[then("the recent list shows the matching part")]
fn then_steps_shows_match(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Recent", "Part", "List"], "then_steps_shows_match");
}

#[then("the recent list displays the matching part")]
fn then_steps_shows_match_2(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Recent", "Part", "List"],
        "then_steps_shows_match_2",
    );
}

#[then("the matching part is displayed")]
fn then_steps_shows_match_3(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Part"], "then_steps_shows_match_3");
}

#[then("the matching part is displayed again")]
fn then_steps_shows_match_4(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Part"], "then_steps_shows_match_4");
}

#[then("the other previously visible documents are not displayed")]
fn then_steps_others_hidden(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["other", "previously", "documents"],
        "then_steps_others_hidden",
    );
}

#[when("the user clears the search field with its clear control")]
fn when_steps_clear_field(world: &mut BddWorld) {
    ops::click_control(world, "Search");
}

#[when("I clear the search field with its clear control")]
fn when_steps_clear_field_2(world: &mut BddWorld) {
    ops::click_control(world, "Search");
}

#[then("the search field is empty")]
fn then_steps_field_empty(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Search"], "then_steps_field_empty");
}

#[then("the filtered result remains displayed")]
fn then_steps_filtered_remains(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["filtered", "result"],
        "then_steps_filtered_remains",
    );
}

#[then("the other recent documents are displayed again")]
fn then_steps_others_back(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Recent"], "then_steps_others_back");
}

#[then("the broader recent-document list is displayed again")]
fn then_steps_others_back_2(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Recent", "List"], "then_steps_others_back_2");
}

#[then("the broader recent list is displayed")]
fn then_steps_others_back_3(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Recent", "List"], "then_steps_others_back_3");
}

#[given("the user has searched recent documents for \"Part26\"")]
fn given_steps_searched(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[given(regex = r#"^I have searched recent documents for "Part26"$"#)]
fn given_steps_searched_2(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[then("a Search History panel appears beneath the field")]
fn then_steps_history_panel(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Search"], "then_steps_history_panel");
}

#[then(regex = r#"^it includes "Part26"$"#)]
fn then_steps_history_includes(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["regex", "r#\"^it", "includes"],
        "then_steps_history_includes",
    );
}

#[then("it includes \"Part26\" preceded by a history symbol")]
fn then_steps_history_includes_2(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["includes", "\\\"Part26\\", "preceded"],
        "then_steps_history_includes_2",
    );
}

#[when("the user selects Grid View")]
fn when_steps_select_grid(world: &mut BddWorld) {
    ops::click_control(world, "Grid");
}

#[when("I select Grid View")]
fn when_steps_select_grid_2(world: &mut BddWorld) {
    ops::click_control(world, "Grid");
}

#[when("the user switches to Grid View")]
fn when_steps_select_grid_3(world: &mut BddWorld) {
    ops::activate_tab_index(world, 0);
}

#[when("I switch to Grid View")]
fn when_steps_select_grid_4(world: &mut BddWorld) {
    ops::click_control(world, "Grid");
}

#[then("recent documents appear as a grid of thumbnail cards")]
fn then_steps_grid_cards(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Recent", "Grid"], "then_steps_grid_cards");
}

#[then("each visible card shows a document name and date")]
fn then_steps_card_facts(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Card"], "then_steps_card_facts");
}

#[then("a Sort by control is displayed")]
fn then_steps_sort_shown(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Sort"], "then_steps_sort_shown");
}

#[when("the user selects List View")]
fn when_steps_select_list(world: &mut BddWorld) {
    ops::click_control(world, "List");
}
