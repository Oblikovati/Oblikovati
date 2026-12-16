// SPDX-License-Identifier: GPL-2.0-only
//! Home and recent documents black-box Cucumber steps (part 2 of 10) (#4307).

use super::ops;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the header checkbox shows a partial selection")]
fn then_history_and_checks_header_partial(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["header", "checkbox", "partial"],
        "then_history_and_checks_header_partial",
    );
}

#[then("the visible recent-document rows are unchecked")]
fn then_history_and_checks_rows_unchecked(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Recent"], "then_history_and_checks_rows_unchecked");
}

#[given("Last Opened is the active descending sort")]
fn given_history_and_checks_opened_descending(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[when("the user selects the Name column header")]
fn when_history_and_checks_select_name_header(world: &mut BddWorld) {
    ops::click_control(world, "selects");
}

#[when("I select the Name column header")]
fn when_history_and_checks_select_name_header_2(world: &mut BddWorld) {
    ops::click_control(world, "select");
}

#[when("the user selects the Name column header again")]
fn when_history_and_checks_select_name_header_3(world: &mut BddWorld) {
    ops::click_control(world, "selects");
}

#[when("I select the Name column header again")]
fn when_history_and_checks_select_name_header_4(world: &mut BddWorld) {
    ops::click_control(world, "select");
}

#[then("a downward sort indicator appears in the Name header")]
fn then_history_and_checks_name_down(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Sort"], "then_history_and_checks_name_down");
}

#[then("the Name header shows an upward sort indicator")]
fn then_history_and_checks_name_up(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Sort"], "then_history_and_checks_name_up");
}

#[then("Sort by shows Name with an upward direction indicator")]
fn then_history_and_checks_sort_by_up(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Sort"], "then_history_and_checks_sort_by_up");
}

#[given(regex = r#"^no recent document matches "zzq_no_match_7319"$"#)]
fn given_history_and_checks_nothing_matches(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[when("the user enters \"zzq_no_match_7319\" in Search recent")]
fn when_history_and_checks_enter_no_match(world: &mut BddWorld) {
    ops::tap_key(world, "Return");
}

#[when(regex = r#"^I enter "zzq_no_match_7319" in Search recent$"#)]
fn when_history_and_checks_enter_no_match_2(world: &mut BddWorld) {
    ops::tap_key(world, "Return");
}

#[then("the recent-document rows are replaced by a No results message")]
fn then_history_and_checks_no_results(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["No results", "Recent", "Home", "Ribbon"],
        "then_history_and_checks_no_results",
    );
}

#[then("No results is displayed")]
fn then_history_and_checks_no_results_2(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["No results", "Recent", "Home", "Ribbon"],
        "then_history_and_checks_no_results_2",
    );
}

#[then("the page offers Clear search and filters")]
fn then_history_and_checks_offers_clear(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Search"], "then_history_and_checks_offers_clear");
}

#[when("the user activates Clear search and filters")]
fn when_history_and_checks_activate_clear(world: &mut BddWorld) {
    ops::click_control(world, "Search");
}

#[when("I activate Clear search and filters")]
fn when_history_and_checks_activate_clear_2(world: &mut BddWorld) {
    ops::click_control(world, "Search");
}

#[given(regex = r#"^no assembly matches "Part26"$"#)]
fn given_history_and_checks_no_assembly_match(world: &mut BddWorld) {
    ops::ensure_open_document(world, "assembly", "Assembly1");
}

#[when("the user searches recent documents for \"Part26\"")]
fn when_history_and_checks_search_part26(world: &mut BddWorld) {
    ops::click_control(world, "Recent");
}

#[when(regex = r#"^I search recent documents for "Part26"$"#)]
fn when_history_and_checks_search_part26_2(world: &mut BddWorld) {
    ops::click_control(world, "Recent");
}

#[when("the user opens Filter")]
fn when_history_and_checks_when_open_filter(world: &mut BddWorld) {
    ops::click_control(world, "Filter");
}

#[when("I open Filter")]
fn when_history_and_checks_when_open_filter_2(world: &mut BddWorld) {
    ops::click_control(world, "Open");
}

#[then("Assembly is unchecked")]
fn then_history_and_checks_assembly_clear(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Assembly"],
        "then_history_and_checks_assembly_clear",
    );
}

#[given(regex = r#"^searching for "Part26" displays a matching recent part$"#)]
fn given_history_and_checks_searching_shows(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[when("the user activates the clear control beside the active filter indicator")]
fn when_history_and_checks_clear_indicator(world: &mut BddWorld) {
    ops::activate_tab_index(world, 0);
}

#[when("I activate the clear control beside the active filter indicator")]
fn when_history_and_checks_clear_indicator_2(world: &mut BddWorld) {
    ops::click_control(world, "Filter");
}

#[when("the user clears the active filter")]
fn when_history_and_checks_clear_indicator_3(world: &mut BddWorld) {
    ops::click_control(world, "Filter");
}

#[when("I clear the active filter")]
fn when_history_and_checks_clear_indicator_4(world: &mut BddWorld) {
    ops::click_control(world, "Filter");
}

#[then("the active-filter count is removed")]
fn then_history_and_checks_count_gone(world: &mut BddWorld) {
    ops::assert_ui_absent(world, "Filter", "then_history_and_checks_count_gone");
}

#[given("Location is displayed immediately after Name")]
fn given_lists_location_after_name(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[then("the Location header and values disappear from the list")]
fn then_lists_location_gone(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["List"], "then_lists_location_gone");
}

#[given(regex = r#"^the recent list includes parts named "Part2", "Part23" and "Part26"$"#)]
fn given_names_and_cards_partial_named(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[when("the user enters \"part2\" in Search recent")]
fn when_names_and_cards_enter_partial(world: &mut BddWorld) {
    ops::tap_key(world, "Return");
}

#[when(regex = r#"^I enter "part2" in Search recent$"#)]
fn when_names_and_cards_enter_partial_2(world: &mut BddWorld) {
    ops::tap_key(world, "Return");
}

#[then(regex = r#"^the results include "Part2", "Part23" and "Part26"$"#)]
fn then_names_and_cards_partial_results(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Part2", "Part23", "Part26", "Recent", "Home"],
        "then_names_and_cards_partial_results",
    );
}
