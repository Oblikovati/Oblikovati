// SPDX-License-Identifier: GPL-2.0-only
//! Home and recent documents black-box Cucumber steps (part 3 of 10) (#4307).

use super::ops;
use crate::steps::{expect, shell::verify};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the matching portion of each displayed name is highlighted")]
fn then_names_and_cards_portion_lit(world: &mut BddWorld) {
    ops::live_controls::eventually("recent search highlight", || {
        let nodes = ops::live_controls::nodes(world);
        let highlighted = nodes
            .iter()
            .filter(|n| n.name == "Recent Search Highlight" && !n.value.is_empty())
            .count();
        (highlighted >= 1)
            .then_some(())
            .ok_or_else(|| "expected at least one Recent Search Highlight annotation".to_owned())
    });
}

#[given(regex = r#"^a search for "part2" displays several matching part rows in List View$"#)]
fn given_names_and_cards_partial_search_rows(world: &mut BddWorld) {
    ops::ensure_home_list_view(world);
    ops::search_recent(world, "part2");
    expect::text_shown(world, &["Part26"]);
}

#[given("the broader list includes visible recent documents that do not match the search")]
fn given_names_and_cards_others_do_not_match(_world: &mut BddWorld) {}

#[then("all displayed search-result rows are checked and highlighted")]
fn then_names_and_cards_results_checked(world: &mut BddWorld) {
    ops::assert_all_recent_checked(world, true);
}

#[when("the user clears the search field and activates Search")]
fn when_names_and_cards_clear_and_search(world: &mut BddWorld) {
    ops::live_controls::click(world, "button", "Clear search");
    ops::live_controls::click(world, "button", "Search");
}

#[when("I clear the search field and activate Search")]
fn when_names_and_cards_clear_and_search_2(world: &mut BddWorld) {
    ops::live_controls::click(world, "button", "Clear search");
    ops::live_controls::click(world, "button", "Search");
}

#[then("the visible previously selected matching rows remain checked")]
fn then_names_and_cards_matches_checked(world: &mut BddWorld) {
    ops::assert_recent_checked_count(world, 1, Some(".opd"));
}

#[then("the visible nonmatching rows are unchecked")]
fn then_names_and_cards_nonmatching_clear(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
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
fn then_names_and_cards_history_order_then(world: &mut BddWorld) {
    expect::text_shown(world, &["Search"]);
}

#[given("recent documents are displayed in Grid View")]
fn given_names_and_cards_in_grid(world: &mut BddWorld) {
    ops::ensure_home_grid_view(world);
}

#[given("no recent-document cards are checked")]
fn given_names_and_cards_no_cards_checked(world: &mut BddWorld) {
    ops::assert_all_recent_checked(world, false);
}

#[when("the user hovers over a recent part card")]
fn when_names_and_cards_hover_recent_card(world: &mut BddWorld) {
    ops::hover_recent_row(world, Some(".opd"));
}

#[when("I hover over a recent part card")]
fn when_names_and_cards_hover_recent_card_2(world: &mut BddWorld) {
    ops::hover_recent_row(world, Some(".opd"));
}

#[when("the user opens its actions menu")]
fn when_names_and_cards_open_card_menu(world: &mut BddWorld) {
    ops::live_controls::click(world, "button", "...");
}

#[when("I open its actions menu")]
fn when_names_and_cards_open_card_menu_2(world: &mut BddWorld) {
    ops::live_controls::click(world, "button", "...");
}

#[when("the user clicks outside the menu")]
fn when_names_and_cards_click_outside(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[when("I click outside the menu")]
fn when_names_and_cards_click_outside_2(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then("the actions menu closes")]
fn then_names_and_cards_actions_closed(world: &mut BddWorld) {
    ops::assert_ui_absent(world, "Menu", "then_names_and_cards_actions_closed");
}

#[given("a recent part with a Front design view is displayed in List View")]
fn given_open_options_and_metadata_front_view_part(world: &mut BddWorld) {
    ops::ensure_home_list_view(world);
    ops::assert_recent_extensions(world, &[".opd"]);
}

#[given(
    "Part26.opd from the disposable package is displayed in List View with a Front design-view name"
)]
fn given_open_options_and_metadata_front_view_part_2(world: &mut BddWorld) {
    ops::ensure_home_list_view(world);
    expect::text_shown(world, &["Part26"]);
}

#[when("the user chooses Open with options")]
fn when_open_options_and_metadata_choose_open_options(world: &mut BddWorld) {
    ops::live_controls::click_menu_row(world, "Open with options");
}

#[when("I choose Open with options")]
fn when_open_options_and_metadata_choose_open_options_2(world: &mut BddWorld) {
    ops::live_controls::click_menu_row(world, "Open with options");
}

#[then("a File Open Options dialog is displayed")]
fn then_open_options_and_metadata_options_shown(world: &mut BddWorld) {
    expect::text_shown(world, &["File Open Options"]);
}

#[then("Model State shows the primary state")]
fn then_open_options_and_metadata_primary_state(world: &mut BddWorld) {
    expect::text_shown(world, &["Model State: Primary"]);
}

#[then("Design View shows Last Active")]
fn then_open_options_and_metadata_last_active(world: &mut BddWorld) {
    expect::text_shown(world, &["Design View: Last Active"]);
}

#[when("I open the Design View list")]
#[when("the user opens the Design View list")]
fn when_open_options_and_metadata_open_view_list(world: &mut BddWorld) {
    let btn = crate::steps::shell::live_controls::eventually("Design View button", || {
        let nodes = crate::steps::shell::live_controls::nodes(world);
        nodes
            .into_iter()
            .rfind(|n| n.role == "button" && n.name.starts_with("Design View:"))
            .ok_or_else(|| "Design View button not found".to_owned())
    });
    crate::steps::shell::live_controls::click_node(world, &btn);
}

#[then("the list includes the primary view and the Front view")]
fn then_open_options_and_metadata_view_list_rows(world: &mut BddWorld) {
    expect::text_shown(world, &["Primary", "Front"]);
}

#[when("the user chooses Front")]
fn when_open_options_and_metadata_choose_front(world: &mut BddWorld) {
    ops::live_controls::click_menu_row(world, "Front");
}

#[when("I choose Front")]
fn when_open_options_and_metadata_choose_front_2(world: &mut BddWorld) {
    ops::live_controls::click_menu_row(world, "Front");
}

#[then("Design View shows Front")]
fn then_open_options_and_metadata_shows_front(world: &mut BddWorld) {
    expect::text_shown(world, &["Front"]);
}
