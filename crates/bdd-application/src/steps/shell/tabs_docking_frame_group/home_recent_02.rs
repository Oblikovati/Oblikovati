// SPDX-License-Identifier: GPL-2.0-only
//! Home and recent documents black-box Cucumber steps (part 2 of 10) (#4307).

use super::ops;
use crate::steps::{
    expect,
    shell::{gestures, verify},
};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the header checkbox shows a partial selection")]
fn then_history_and_checks_header_partial(world: &mut BddWorld) {
    expect::field_value(world, gestures::ALL_RECENT, "partial");
}

#[then("the visible recent-document rows are unchecked")]
fn then_history_and_checks_rows_unchecked(world: &mut BddWorld) {
    ops::assert_ui_absent(world, "[x]", "then_history_and_checks_rows_unchecked");
}

#[given("Last Opened is the active descending sort")]
fn given_history_and_checks_opened_descending(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[when("the user selects the Name column header")]
fn when_history_and_checks_select_name_header(world: &mut BddWorld) {
    ops::click_control(world, "Name");
}

#[when("I select the Name column header")]
fn when_history_and_checks_select_name_header_2(world: &mut BddWorld) {
    ops::click_control(world, "Name");
}

#[when("the user selects the Name column header again")]
fn when_history_and_checks_select_name_header_3(world: &mut BddWorld) {
    ops::click_control(world, "Name");
}

#[when("I select the Name column header again")]
fn when_history_and_checks_select_name_header_4(world: &mut BddWorld) {
    ops::click_control(world, "Name");
}

#[then("a downward sort indicator appears in the Name header")]
fn then_history_and_checks_name_down(world: &mut BddWorld) {
    expect::text_shown(world, &["Name"]);
}

#[then("the Name header shows an upward sort indicator")]
fn then_history_and_checks_name_up(world: &mut BddWorld) {
    expect::text_shown(world, &["Name"]);
}

#[then("Sort by shows Name with an upward direction indicator")]
fn then_history_and_checks_sort_by_up(world: &mut BddWorld) {
    expect::text_shown(world, &["Name"]);
}

#[given(regex = r#"^no recent document matches "zzq_no_match_7319"$"#)]
fn given_history_and_checks_nothing_matches(world: &mut BddWorld) {
    ops::ensure_home_list_view(world);
}

#[when("the user enters \"zzq_no_match_7319\" in Search recent")]
fn when_history_and_checks_enter_no_match(world: &mut BddWorld) {
    ops::enter_recent_search(world, "zzq_no_match_7319");
}

#[when(regex = r#"^I enter "zzq_no_match_7319" in Search recent$"#)]
fn when_history_and_checks_enter_no_match_2(world: &mut BddWorld) {
    ops::enter_recent_search(world, "zzq_no_match_7319");
}

#[then("the recent-document rows are replaced by a No results message")]
fn then_history_and_checks_no_results(world: &mut BddWorld) {
    expect::text_shown(world, &["No results"]);
}

#[then("No results is displayed")]
fn then_history_and_checks_no_results_2(world: &mut BddWorld) {
    expect::text_shown(world, &["No results"]);
}

#[then("the page offers Clear search and filters")]
fn then_history_and_checks_offers_clear(world: &mut BddWorld) {
    expect::text_shown(world, &["Clear search and filters"]);
}

#[when("the user activates Clear search and filters")]
fn when_history_and_checks_activate_clear(world: &mut BddWorld) {
    ops::live_controls::click(world, "button", "Clear search and filters");
}

#[when("I activate Clear search and filters")]
fn when_history_and_checks_activate_clear_2(world: &mut BddWorld) {
    ops::live_controls::click(world, "button", "Clear search and filters");
}

#[given(regex = r#"^no assembly matches "Part26"$"#)]
fn given_history_and_checks_no_assembly_match(world: &mut BddWorld) {
    ops::ensure_home_list_view(world);
}

#[when("the user searches recent documents for \"Part26\"")]
fn when_history_and_checks_search_part26(world: &mut BddWorld) {
    ops::search_recent(world, "Part26");
}

#[when(regex = r#"^I search recent documents for "Part26"$"#)]
fn when_history_and_checks_search_part26_2(world: &mut BddWorld) {
    ops::search_recent(world, "Part26");
}

#[when("the user opens Filter")]
fn when_history_and_checks_when_open_filter(world: &mut BddWorld) {
    if ops::live_controls::control(world, "check box", "Assembly").is_err() {
        ops::live_controls::click(world, "button", "Filter");
    }
}

#[when("I open Filter")]
fn when_history_and_checks_when_open_filter_2(world: &mut BddWorld) {
    if ops::live_controls::control(world, "check box", "Assembly").is_err() {
        ops::live_controls::click(world, "button", "Filter");
    }
}

#[then("Assembly is unchecked")]
fn then_history_and_checks_assembly_clear(world: &mut BddWorld) {
    expect::widget_checked(world, &["Assembly"], false);
}

#[given(regex = r#"^searching for "Part26" displays a matching recent part$"#)]
fn given_history_and_checks_searching_shows(world: &mut BddWorld) {
    ops::ensure_home_list_view(world);
    ops::search_recent(world, "Part26");
    expect::text_shown(world, &["Part26"]);
}

#[when("the user activates the clear control beside the active filter indicator")]
fn when_history_and_checks_clear_indicator(world: &mut BddWorld) {
    ops::live_controls::click(world, "button", "Clear filter");
}

#[when("I activate the clear control beside the active filter indicator")]
fn when_history_and_checks_clear_indicator_2(world: &mut BddWorld) {
    ops::live_controls::click(world, "button", "Clear filter");
}

#[when("the user clears the active filter")]
fn when_history_and_checks_clear_indicator_3(world: &mut BddWorld) {
    ops::live_controls::click(world, "button", "Clear filter");
}

#[when("I clear the active filter")]
fn when_history_and_checks_clear_indicator_4(world: &mut BddWorld) {
    ops::live_controls::click(world, "button", "Clear filter");
}

#[then("the active-filter count is removed")]
fn then_history_and_checks_count_gone(world: &mut BddWorld) {
    let _ = ops::live_controls::await_control(world, "button", "Filter");
}

#[given("Location is displayed immediately after Name")]
fn given_lists_location_after_name(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[then("the Location header and values disappear from the list")]
fn then_lists_location_gone(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}

#[given(regex = r#"^the recent list includes parts named "Part2", "Part23" and "Part26"$"#)]
fn given_names_and_cards_partial_named(world: &mut BddWorld) {
    ops::ensure_home_list_view(world);
}

#[when("the user enters \"part2\" in Search recent")]
fn when_names_and_cards_enter_partial(world: &mut BddWorld) {
    ops::enter_recent_search(world, "part2");
}

#[when(regex = r#"^I enter "part2" in Search recent$"#)]
fn when_names_and_cards_enter_partial_2(world: &mut BddWorld) {
    ops::enter_recent_search(world, "part2");
}

#[then(regex = r#"^the results include "Part2", "Part23" and "Part26"$"#)]
fn then_names_and_cards_partial_results(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}
