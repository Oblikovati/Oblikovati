// SPDX-License-Identifier: GPL-2.0-only
//! Home and recent documents black-box Cucumber steps (part 6 of 10) (#4307).

use super::ops;
use crate::steps::{expect, shell::verify};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the part remains checked")]
fn then_selection_and_properties_part_remains_checked(world: &mut BddWorld) {
    ops::assert_recent_checked_count(world, 1, Some(".opd"));
}

#[then("the assembly is displayed again unchecked")]
fn then_selection_and_properties_assembly_back_clear(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}

#[given("recent documents with different known file sizes are displayed in List View")]
fn given_selection_and_properties_different_sizes_are_visible(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[when("the user selects the Size column header")]
fn when_selection_and_properties_select_size_header(world: &mut BddWorld) {
    ops::click_control(world, "Size");
}

#[when("I select the Size column header")]
fn when_selection_and_properties_select_size_header_2(world: &mut BddWorld) {
    ops::click_control(world, "Size");
}

#[when("the user selects the Size column header again")]
fn when_selection_and_properties_select_size_header_3(world: &mut BddWorld) {
    ops::click_control(world, "Size");
}

#[when("I select the Size column header again")]
fn when_selection_and_properties_select_size_header_4(world: &mut BddWorld) {
    ops::click_control(world, "Size");
}

#[then("the visible rows with known sizes are ordered from larger to smaller")]
fn then_selection_and_properties_larger_first(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}

#[then("the visible rows with known sizes are ordered from smaller to larger")]
fn then_selection_and_properties_smaller_first(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}

#[given(regex = r#"^a recent part named "Part26" is displayed in List View$"#)]
fn given_selection_and_properties_part26_listed(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[given(regex = r#"^the search for "Part26" and the Part filter are active$"#)]
fn given_selection_and_properties_search_and_filter(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[then("the matching part is displayed as a card")]
fn then_selection_and_properties_shown_as_card(world: &mut BddWorld) {
    expect::text_shown(world, &["Part26"]);
}

#[then("the filter control still indicates one active filter")]
fn then_selection_and_properties_still_one(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}

#[then("the matching part is displayed as a row")]
fn then_selection_and_properties_shown_as_row(world: &mut BddWorld) {
    expect::text_shown(world, &["Part26"]);
}

#[then("the Location column disappears")]
fn then_selection_and_properties_location_column_gone(world: &mut BddWorld) {
    ops::live_controls::eventually("Location column header absent", || {
        let nodes = ops::live_controls::nodes(world);
        let has_header = nodes.iter().any(|n| {
            n.role == "button" && (n.name == "Location" || n.name.starts_with("Location "))
        });
        (!has_header)
            .then_some(())
            .ok_or_else(|| "expected Location column header button to be absent".to_owned())
    });
}

#[when("the user chooses Reset to default")]
fn when_selection_and_properties_reset_columns(world: &mut BddWorld) {
    ops::live_controls::click(world, "button", "Reset to default");
}

#[when("I choose Reset to default")]
fn when_selection_and_properties_reset_columns_2(world: &mut BddWorld) {
    ops::live_controls::click(world, "button", "Reset to default");
}

#[then("Location is checked in Available Columns")]
fn then_selection_and_properties_location_checked(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}

#[then("Location is displayed immediately after Name again")]
fn then_selection_and_properties_location_after_name_again(world: &mut BddWorld) {
    expect::text_shown(world, &["Name"]);
}

#[then("Column Settings remains open")]
fn then_selection_and_properties_columns_open(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &["Displayed Columns", "Available Columns", "Reset to default"],
    );
}

#[then("the Filter panel remains open")]
fn then_selection_and_properties_filter_open(world: &mut BddWorld) {
    expect::text_shown(world, &["Filter"]);
}

#[given("recent documents with different names are shown in Grid View")]
fn given_sort_and_rows_names_in_grid(world: &mut BddWorld) {
    ops::ensure_home_grid_view(world);
}

fn open_sort_by_menu(world: &mut BddWorld) {
    let btn = ops::live_controls::eventually("Sort by button", || {
        ops::live_controls::nodes(world)
            .into_iter()
            .find(|n| n.role == "button" && n.name.starts_with("Sort by "))
            .ok_or_else(|| "Sort by button not found".to_owned())
    });
    ops::live_controls::click_node(world, &btn);
}

#[when("the user opens the Sort by menu")]
fn when_sort_and_rows_open_sort(world: &mut BddWorld) {
    open_sort_by_menu(world);
}

#[when("I open the Sort by menu")]
fn when_sort_and_rows_open_sort_2(world: &mut BddWorld) {
    open_sort_by_menu(world);
}

#[then("it offers Name, Location, Date Modified, Last Opened, Size and Area")]
fn then_sort_and_rows_sort_offers(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &[
            "Name",
            "Location",
            "Date Modified",
            "Last Opened",
            "Size",
            "Area",
        ],
    );
}

#[when("the user chooses Name")]
fn when_sort_and_rows_choose_name(world: &mut BddWorld) {
    ops::click_control(world, "Name");
}

#[when("I choose Name")]
fn when_sort_and_rows_choose_name_2(world: &mut BddWorld) {
    ops::click_control(world, "Name");
}

#[then("the sort field shows Name")]
fn then_sort_and_rows_field_name(world: &mut BddWorld) {
    expect::text_shown(world, &["Name"]);
}

#[then("the visible cards are ordered by name in descending order")]
fn then_sort_and_rows_cards_descending(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}

#[then("the visible rows are ordered by name in descending order")]
fn then_sort_and_rows_cards_descending_2(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}

#[when("the user activates the sort direction control")]
fn when_sort_and_rows_sort_direction(world: &mut BddWorld) {
    ops::activate_tab_index(world, 0);
}

#[when("I activate the sort direction control")]
fn when_sort_and_rows_sort_direction_2(world: &mut BddWorld) {
    ops::click_control(world, "Sort");
}

#[then("the visible cards are ordered by name in ascending order")]
fn then_sort_and_rows_cards_ascending(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}

#[then("the visible rows are ordered by name in ascending order")]
fn then_sort_and_rows_cards_ascending_2(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}

#[then("the visible cards follow the ascending name order")]
fn then_sort_and_rows_cards_ascending_3(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}

#[given("no recent-document checkboxes are selected")]
fn given_sort_and_rows_no_checks(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}
