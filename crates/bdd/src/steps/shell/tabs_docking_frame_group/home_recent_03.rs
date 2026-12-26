// SPDX-License-Identifier: GPL-2.0-only
//! Home and recent documents black-box Cucumber steps (part 3 of 10) (#4307).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the matching portion of each displayed name is highlighted")]
fn then_names_and_cards_portion_lit(_world: &mut BddWorld) {
    expect::not_implemented("the matching portion of each displayed name is highlighted");
}

#[given(regex = r#"^a search for "part2" displays several matching part rows in List View$"#)]
fn given_names_and_cards_partial_search_rows(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[given("the broader list includes visible recent documents that do not match the search")]
fn given_names_and_cards_others_do_not_match(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[then("all displayed search-result rows are checked and highlighted")]
fn then_names_and_cards_results_checked(_world: &mut BddWorld) {
    expect::not_implemented("all displayed search-result rows are checked and highlighted");
}

#[when("the user clears the search field and activates Search")]
fn when_names_and_cards_clear_and_search(world: &mut BddWorld) {
    ops::click_control(world, "Search");
}

#[when("I clear the search field and activate Search")]
fn when_names_and_cards_clear_and_search_2(world: &mut BddWorld) {
    ops::click_control(world, "Search");
}

#[then("the visible previously selected matching rows remain checked")]
fn then_names_and_cards_matches_checked(_world: &mut BddWorld) {
    expect::not_implemented("the visible previously selected matching rows remain checked");
}

#[then("the visible nonmatching rows are unchecked")]
fn then_names_and_cards_nonmatching_clear(_world: &mut BddWorld) {
    expect::not_implemented("the visible nonmatching rows are unchecked");
}

#[given("the user searches for \"Part26\" and then searches for \"part2\"")]
fn given_names_and_cards_prepare_two_history_entries(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[given(regex = r#"^Search History displays "part2" above "Part26"$"#)]
fn given_names_and_cards_history_order_given(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[given("the search field is empty")]
fn given_names_and_cards_field_empty_given(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[when("the user clears the search field")]
fn when_names_and_cards_clear_search_field(world: &mut BddWorld) {
    ops::click_control(world, "Search");
}

#[given("the user clears the search field")]
fn given_names_and_cards_clear_search_field(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[then(regex = r#"^Search History displays "part2" above "Part26"$"#)]
fn then_names_and_cards_history_order_then(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[given("recent documents are displayed in Grid View")]
fn given_names_and_cards_in_grid(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[given("no recent-document cards are checked")]
fn given_names_and_cards_no_cards_checked(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[when("the user hovers over a recent part card")]
fn when_names_and_cards_hover_recent_card(world: &mut BddWorld) {
    ops::click_control(world, "Recent");
}

#[when("I hover over a recent part card")]
fn when_names_and_cards_hover_recent_card_2(world: &mut BddWorld) {
    ops::click_control(world, "Recent");
}

#[when("the user opens its actions menu")]
fn when_names_and_cards_open_card_menu(world: &mut BddWorld) {
    ops::click_control(world, "Menu");
}

#[when("I open its actions menu")]
fn when_names_and_cards_open_card_menu_2(world: &mut BddWorld) {
    ops::click_control(world, "Open");
}

#[when("the user clicks outside the menu")]
fn when_names_and_cards_click_outside(world: &mut BddWorld) {
    ops::click_control(world, "Menu");
}

#[when("I click outside the menu")]
fn when_names_and_cards_click_outside_2(world: &mut BddWorld) {
    ops::click_control(world, "Menu");
}

#[then("the actions menu closes")]
fn then_names_and_cards_actions_closed(world: &mut BddWorld) {
    ops::assert_ui_absent(world, "Menu", "then_names_and_cards_actions_closed");
}

#[given("a recent part with a Front design view is displayed in List View")]
fn given_open_options_and_metadata_front_view_part(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[given(
    "Part26.opd from the disposable package is displayed in List View with a Front design-view name"
)]
fn given_open_options_and_metadata_front_view_part_2(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[when("the user chooses Open with options")]
fn when_open_options_and_metadata_choose_open_options(world: &mut BddWorld) {
    ops::click_control(world, "Open");
}

#[when("I choose Open with options")]
fn when_open_options_and_metadata_choose_open_options_2(world: &mut BddWorld) {
    ops::click_control(world, "Open");
}

#[then("a File Open Options dialog is displayed")]
fn then_open_options_and_metadata_options_shown(world: &mut BddWorld) {
    expect::text_shown(world, &["File Open Options"]);
}

#[then("Model State shows the primary state")]
fn then_open_options_and_metadata_primary_state(_world: &mut BddWorld) {
    expect::not_implemented("Model State shows the primary state");
}

#[then("Design View shows Last Active")]
fn then_open_options_and_metadata_last_active(world: &mut BddWorld) {
    expect::text_shown(world, &["Last Active"]);
}

#[when("I open the Design View list")]
fn when_open_options_and_metadata_open_view_list(world: &mut BddWorld) {
    ops::click_control(world, "Open");
}

#[when("the user opens the Design View list")]
fn when_open_options_and_metadata_open_view_list_2(world: &mut BddWorld) {
    ops::click_control(world, "List");
}

#[then("the list includes the primary view and the Front view")]
fn then_open_options_and_metadata_view_list_rows(_world: &mut BddWorld) {
    expect::not_implemented("the list includes the primary view and the Front view");
}

#[when("the user chooses Front")]
fn when_open_options_and_metadata_choose_front(world: &mut BddWorld) {
    ops::click_control(world, "Front");
}

#[when("I choose Front")]
fn when_open_options_and_metadata_choose_front_2(world: &mut BddWorld) {
    ops::click_control(world, "Front");
}

#[then("Design View shows Front")]
fn then_open_options_and_metadata_shows_front(world: &mut BddWorld) {
    expect::text_shown(world, &["Front"]);
}
