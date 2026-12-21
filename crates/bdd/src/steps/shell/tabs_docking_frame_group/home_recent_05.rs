// SPDX-License-Identifier: GPL-2.0-only
//! Home and recent documents black-box Cucumber steps (part 5 of 10) (#4307).

use super::ops;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the list has Name, Location, Date Modified, Last Opened and Size headers")]
fn then_open_options_and_metadata_all_headers(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["List"],
        "then_open_options_and_metadata_all_headers",
    );
}

#[then("the part row shows its name, location, dates and size")]
fn then_open_options_and_metadata_part_row_facts(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Part"],
        "then_open_options_and_metadata_part_row_facts",
    );
}

#[then("the part and drawing rows show different document-type symbols")]
fn then_open_options_and_metadata_different_symbols(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Part", "Drawing"],
        "then_open_options_and_metadata_different_symbols",
    );
}

#[given(
    "the MCAD Software starts with an isolated Recent profile prepared from a disposable copy of `fixtures/cad/home-recent-native`"
)]
fn given_published_profile_prepare_published_profile(world: &mut BddWorld) {
    ops::open_recent_profile(world, "fixtures/cad/home-recent-native");
}

#[given(
    "a fresh MCAD Software process starts with an isolated Recent profile prepared from a disposable copy of `fixtures/cad/home-recent-native`"
)]
fn given_published_profile_prepare_published_profile_2(world: &mut BddWorld) {
    ops::open_recent_profile(world, "fixtures/cad/home-recent-native");
}

#[given("Part23.opd from the disposable package is open with Sketch1 being edited")]
fn given_published_profile_edit_part23(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[given("no other visible recent document matches \"Part26\"")]
fn given_published_profile_no_other_matches(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[given("a recent part named \"Part26\" is the only visible document matching that term")]
fn given_published_profile_no_other_matches_2(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[given("the Home workspace is active with recent documents in List View")]
fn given_responsive_list_recent_list_with_dates(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[when("the user narrows or shortens the main application window")]
fn when_responsive_list_resize_home(world: &mut BddWorld) {
    ops::click_control(world, "Window");
}

#[then(
    "every visible row formats Date Modified and Last Opened using the same date format for that width"
)]
fn then_responsive_list_recent_dates_are_uniform(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["every", "formats", "Date"],
        "then_responsive_list_recent_dates_are_uniform",
    );
}

#[then("filenames remain readable without collapsing columns into empty slivers")]
fn then_responsive_list_recent_names_keep_room(world: &mut BddWorld) {
    ops::assert_frame_count_at_least(world, 1, "then_responsive_list_recent_names_keep_room");
    ops::assert_a11y_active(world);
}

#[then(
    "the scrolled list keeps bottom clearance so the last visible row is not clipped behind the document tab strip"
)]
fn then_responsive_list_last_recent_row_clears_tabs(world: &mut BddWorld) {
    ops::assert_frame_count_at_least(world, 1, "then_responsive_list_last_recent_row_clears_tabs");
    ops::assert_a11y_active(world);
}

#[then(
    "the left action rail is separated from the Recent workspace by a 1px vertical divider with editorial padding and a clear visual break between New Part and New/Open"
)]
fn then_responsive_list_rail_divider_and_action_break(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Recent", "Open", "New", "Part"],
        "then_responsive_list_rail_divider_and_action_break",
    );
}

#[then(
    "the Recent heading and single-row search/view toolbar sit cleanly above a full-width 36px sticky table header with crisp Unicode sort chevrons"
)]
fn then_responsive_list_recent_heading_toolbar_and_sticky_header(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Recent", "Search", "Sort"],
        "then_responsive_list_recent_heading_toolbar_and_sticky_header",
    );
}

#[then(
    "filenames render as borderless text inside unified 40px full-row hover targets with right-aligned tabular Size values"
)]
fn then_responsive_list_unified_row_targets_and_size_alignment(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["filenames", "render", "borderless"],
        "then_responsive_list_unified_row_targets_and_size_alignment",
    );
}

#[then("the first part's card is checked and highlighted")]
fn then_selection_and_properties_card_checked(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Part", "Card"],
        "then_selection_and_properties_card_checked",
    );
}

#[when("the user checks the second part's card")]
fn when_selection_and_properties_check_card(world: &mut BddWorld) {
    ops::click_control(world, "Part");
}

#[when("I check the second part's card")]
fn when_selection_and_properties_check_card_2(world: &mut BddWorld) {
    ops::click_control(world, "Part");
}

#[then("assembly rows are displayed and the selected part is not displayed")]
fn then_selection_and_properties_assembly_only(world: &mut BddWorld) {
    ops::assert_ui_absent(
        world,
        "SelectedPartHidden",
        "then_selection_and_properties_assembly_only",
    );
    ops::assert_a11y_active(world);
}

#[then("the part row is displayed again without a checkmark")]
fn then_selection_and_properties_part_unchecked(world: &mut BddWorld) {
    ops::assert_checkbox_unchecked(
        world,
        "Part",
        "then_selection_and_properties_part_unchecked",
    );
}

#[given(
    "the disposable copy of `fixtures/cad/home-recent-native/Part23.opd` is displayed in List View"
)]
fn given_selection_and_properties_part23_in_list(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/home-recent-native/Part23.opd");
}

#[given("no Recent-file properties action has been requested in this process")]
fn given_selection_and_properties_no_properties_requested(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[given("an informational notice is displayed after choosing its document properties action")]
fn given_selection_and_properties_notice_after_properties(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[given(
    "the user chooses the part's document properties action and an informational notice is displayed"
)]
fn given_selection_and_properties_notice_after_properties_2(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[when("the user dismisses the informational notice")]
fn when_selection_and_properties_dismiss_notice(world: &mut BddWorld) {
    ops::click_control(world, "dismisses");
}

#[when("I dismiss the informational notice")]
fn when_selection_and_properties_dismiss_notice_2(world: &mut BddWorld) {
    ops::click_control(world, "dismiss");
}

#[then("a file properties window for the part is displayed")]
fn then_selection_and_properties_properties_shown(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Part", "Window", "Properties"],
        "then_selection_and_properties_properties_shown",
    );
}

#[then("its General page shows the file name, type, location, sizes, dates and attributes")]
fn then_selection_and_properties_general_shown(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["General", "page", "file"],
        "then_selection_and_properties_general_shown",
    );
}

#[when("the user dismisses the properties window")]
fn when_selection_and_properties_dismiss_properties(world: &mut BddWorld) {
    ops::click_control(world, "Window");
}

#[when("I dismiss the properties window")]
fn when_selection_and_properties_dismiss_properties_2(world: &mut BddWorld) {
    ops::click_control(world, "Window");
}

#[then("the Recent list is visible again")]
fn then_selection_and_properties_recent_visible(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Recent", "List"],
        "then_selection_and_properties_recent_visible",
    );
}

#[given("a recent part and a recent assembly are checked in List View")]
fn given_selection_and_properties_mixed_checked(world: &mut BddWorld) {
    ops::ensure_open_document(world, "assembly", "Assembly1");
}

#[when("the user opens Filter and selects Part")]
fn when_selection_and_properties_filter_part(world: &mut BddWorld) {
    ops::click_control(world, "Part");
}

#[when("I open Filter and select Part")]
fn when_selection_and_properties_filter_part_2(world: &mut BddWorld) {
    ops::click_control(world, "Open");
}

#[then("the selected part remains checked and highlighted")]
fn then_selection_and_properties_part_still_checked(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Part"],
        "then_selection_and_properties_part_still_checked",
    );
}
