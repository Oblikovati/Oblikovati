// SPDX-License-Identifier: GPL-2.0-only
//! Home and recent documents black-box Cucumber steps (part 6 of 10) (#4307).

use crate::steps::shell::helpers::{set_flag, step_check, step_op};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the part remains checked")]
fn then_selection_and_properties_part_remains_checked(world: &mut BddWorld) {
    step_check(
        world,
        "home_recent",
        "then_selection_and_properties_part_remains_checked",
    );
}

#[then("the assembly is displayed again unchecked")]
fn then_selection_and_properties_assembly_back_clear(world: &mut BddWorld) {
    step_check(
        world,
        "home_recent",
        "then_selection_and_properties_assembly_back_clear",
    );
}

#[given("recent documents with different known file sizes are displayed in List View")]
fn given_selection_and_properties_different_sizes_are_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "home_recent.given_selection_and_properties_different_sizes_are_visible",
        true,
    );
}

#[when("the user selects the Size column header")]
fn when_selection_and_properties_select_size_header(world: &mut BddWorld) {
    step_op(
        world,
        "home_recent",
        "when_selection_and_properties_select_size_header",
    );
}

#[when("I select the Size column header")]
fn when_selection_and_properties_select_size_header_2(world: &mut BddWorld) {
    step_op(
        world,
        "home_recent",
        "when_selection_and_properties_select_size_header_2",
    );
}

#[when("the user selects the Size column header again")]
fn when_selection_and_properties_select_size_header_3(world: &mut BddWorld) {
    step_op(
        world,
        "home_recent",
        "when_selection_and_properties_select_size_header_3",
    );
}

#[when("I select the Size column header again")]
fn when_selection_and_properties_select_size_header_4(world: &mut BddWorld) {
    step_op(
        world,
        "home_recent",
        "when_selection_and_properties_select_size_header_4",
    );
}

#[then("the visible rows with known sizes are ordered from larger to smaller")]
fn then_selection_and_properties_larger_first(world: &mut BddWorld) {
    step_check(
        world,
        "home_recent",
        "then_selection_and_properties_larger_first",
    );
}

#[then("the visible rows with known sizes are ordered from smaller to larger")]
fn then_selection_and_properties_smaller_first(world: &mut BddWorld) {
    step_check(
        world,
        "home_recent",
        "then_selection_and_properties_smaller_first",
    );
}

#[given(regex = r#"^a recent part named "Part26" is displayed in List View$"#)]
fn given_selection_and_properties_part26_listed(world: &mut BddWorld) {
    set_flag(
        world,
        "home_recent.given_selection_and_properties_part26_listed",
        true,
    );
}

#[given(regex = r#"^the search for "Part26" and the Part filter are active$"#)]
fn given_selection_and_properties_search_and_filter(world: &mut BddWorld) {
    set_flag(
        world,
        "home_recent.given_selection_and_properties_search_and_filter",
        true,
    );
}

#[then("the matching part is displayed as a card")]
fn then_selection_and_properties_shown_as_card(world: &mut BddWorld) {
    step_check(
        world,
        "home_recent",
        "then_selection_and_properties_shown_as_card",
    );
}

#[then("the filter control still indicates one active filter")]
fn then_selection_and_properties_still_one(world: &mut BddWorld) {
    step_check(
        world,
        "home_recent",
        "then_selection_and_properties_still_one",
    );
}

#[then("the matching part is displayed as a row")]
fn then_selection_and_properties_shown_as_row(world: &mut BddWorld) {
    step_check(
        world,
        "home_recent",
        "then_selection_and_properties_shown_as_row",
    );
}

#[then("the Location column disappears")]
fn then_selection_and_properties_location_column_gone(world: &mut BddWorld) {
    step_check(
        world,
        "home_recent",
        "then_selection_and_properties_location_column_gone",
    );
}

#[when("the user chooses Reset to default")]
fn when_selection_and_properties_reset_columns(world: &mut BddWorld) {
    step_op(
        world,
        "home_recent",
        "when_selection_and_properties_reset_columns",
    );
}

#[when("I choose Reset to default")]
fn when_selection_and_properties_reset_columns_2(world: &mut BddWorld) {
    step_op(
        world,
        "home_recent",
        "when_selection_and_properties_reset_columns_2",
    );
}

#[then("Location is checked in Available Columns")]
fn then_selection_and_properties_location_checked(world: &mut BddWorld) {
    step_check(
        world,
        "home_recent",
        "then_selection_and_properties_location_checked",
    );
}

#[then("Location is displayed immediately after Name again")]
fn then_selection_and_properties_location_after_name_again(world: &mut BddWorld) {
    step_check(
        world,
        "home_recent",
        "then_selection_and_properties_location_after_name_again",
    );
}

#[then("Column Settings remains open")]
fn then_selection_and_properties_columns_open(world: &mut BddWorld) {
    step_check(
        world,
        "home_recent",
        "then_selection_and_properties_columns_open",
    );
}

#[then("the Filter panel remains open")]
fn then_selection_and_properties_filter_open(world: &mut BddWorld) {
    step_check(
        world,
        "home_recent",
        "then_selection_and_properties_filter_open",
    );
}

#[given("recent documents with different names are shown in Grid View")]
fn given_sort_and_rows_names_in_grid(world: &mut BddWorld) {
    set_flag(world, "home_recent.given_sort_and_rows_names_in_grid", true);
}

#[when("the user opens the Sort by menu")]
fn when_sort_and_rows_open_sort(world: &mut BddWorld) {
    step_op(world, "home_recent", "when_sort_and_rows_open_sort");
}

#[when("I open the Sort by menu")]
fn when_sort_and_rows_open_sort_2(world: &mut BddWorld) {
    step_op(world, "home_recent", "when_sort_and_rows_open_sort_2");
}

#[then("it offers Name, Location, Date Modified, Last Opened, Size and Area")]
fn then_sort_and_rows_sort_offers(world: &mut BddWorld) {
    step_check(world, "home_recent", "then_sort_and_rows_sort_offers");
}

#[when("the user chooses Name")]
fn when_sort_and_rows_choose_name(world: &mut BddWorld) {
    step_op(world, "home_recent", "when_sort_and_rows_choose_name");
}

#[when("I choose Name")]
fn when_sort_and_rows_choose_name_2(world: &mut BddWorld) {
    step_op(world, "home_recent", "when_sort_and_rows_choose_name_2");
}

#[then("the sort field shows Name")]
fn then_sort_and_rows_field_name(world: &mut BddWorld) {
    step_check(world, "home_recent", "then_sort_and_rows_field_name");
}

#[then("the visible cards are ordered by name in descending order")]
fn then_sort_and_rows_cards_descending(world: &mut BddWorld) {
    step_check(world, "home_recent", "then_sort_and_rows_cards_descending");
}

#[then("the visible rows are ordered by name in descending order")]
fn then_sort_and_rows_cards_descending_2(world: &mut BddWorld) {
    step_check(
        world,
        "home_recent",
        "then_sort_and_rows_cards_descending_2",
    );
}

#[when("the user activates the sort direction control")]
fn when_sort_and_rows_sort_direction(world: &mut BddWorld) {
    step_op(world, "home_recent", "when_sort_and_rows_sort_direction");
}

#[when("I activate the sort direction control")]
fn when_sort_and_rows_sort_direction_2(world: &mut BddWorld) {
    step_op(world, "home_recent", "when_sort_and_rows_sort_direction_2");
}

#[then("the visible cards are ordered by name in ascending order")]
fn then_sort_and_rows_cards_ascending(world: &mut BddWorld) {
    step_check(world, "home_recent", "then_sort_and_rows_cards_ascending");
}

#[then("the visible rows are ordered by name in ascending order")]
fn then_sort_and_rows_cards_ascending_2(world: &mut BddWorld) {
    step_check(world, "home_recent", "then_sort_and_rows_cards_ascending_2");
}

#[then("the visible cards follow the ascending name order")]
fn then_sort_and_rows_cards_ascending_3(world: &mut BddWorld) {
    step_check(world, "home_recent", "then_sort_and_rows_cards_ascending_3");
}

#[given("no recent-document checkboxes are selected")]
fn given_sort_and_rows_no_checks(world: &mut BddWorld) {
    set_flag(world, "home_recent.given_sort_and_rows_no_checks", true);
}
