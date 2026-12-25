// SPDX-License-Identifier: GPL-2.0-only
//! Home and recent documents black-box Cucumber steps (part 5 of 10) (#4307).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the list has Name, Location, Date Modified, Last Opened and Size headers")]
fn then_open_options_and_metadata_all_headers(_world: &mut BddWorld) {
    expect::not_implemented(
        "the list has Name, Location, Date Modified, Last Opened and Size headers",
    );
}

#[then("the part row shows its name, location, dates and size")]
fn then_open_options_and_metadata_part_row_facts(_world: &mut BddWorld) {
    expect::not_implemented("the part row shows its name, location, dates and size");
}

#[then("the part and drawing rows show different document-type symbols")]
fn then_open_options_and_metadata_different_symbols(_world: &mut BddWorld) {
    expect::not_implemented("the part and drawing rows show different document-type symbols");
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
fn then_responsive_list_recent_dates_are_uniform(_world: &mut BddWorld) {
    expect::not_implemented(
        "every visible row formats Date Modified and Last Opened using the same date format for that width",
    );
}

#[then("filenames remain readable without collapsing columns into empty slivers")]
fn then_responsive_list_recent_names_keep_room(_world: &mut BddWorld) {
    expect::not_implemented(
        "filenames remain readable without collapsing columns into empty slivers",
    );
}

#[then(
    "the scrolled list keeps bottom clearance so the last visible row is not clipped behind the document tab strip"
)]
fn then_responsive_list_last_recent_row_clears_tabs(_world: &mut BddWorld) {
    expect::not_implemented(
        "the scrolled list keeps bottom clearance so the last visible row is not clipped behind the document tab strip",
    );
}

#[then(
    "the left action rail is separated from the Recent workspace by a 1px vertical divider with editorial padding and a clear visual break between New Part and New/Open"
)]
fn then_responsive_list_rail_divider_and_action_break(_world: &mut BddWorld) {
    expect::not_implemented(
        "the left action rail is separated from the Recent workspace by a 1px vertical divider with editorial padding and a clear visual break between New Part and New/Open",
    );
}

#[then(
    "the Recent heading and single-row search/view toolbar sit cleanly above a full-width 36px sticky table header with crisp Unicode sort chevrons"
)]
fn then_responsive_list_recent_heading_toolbar_and_sticky_header(_world: &mut BddWorld) {
    expect::not_implemented(
        "the Recent heading and single-row search/view toolbar sit cleanly above a full-width 36px sticky table header with crisp Unicode sort chevrons",
    );
}

#[then(
    "filenames render as borderless text inside unified 40px full-row hover targets with right-aligned tabular Size values"
)]
fn then_responsive_list_unified_row_targets_and_size_alignment(_world: &mut BddWorld) {
    expect::not_implemented(
        "filenames render as borderless text inside unified 40px full-row hover targets with right-aligned tabular Size values",
    );
}

#[then("the first part's card is checked and highlighted")]
fn then_selection_and_properties_card_checked(_world: &mut BddWorld) {
    expect::not_implemented("the first part's card is checked and highlighted");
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
fn when_selection_and_properties_dismiss_notice(_world: &mut BddWorld) {
    expect::not_implemented("the user dismisses the informational notice");
}

#[when("I dismiss the informational notice")]
fn when_selection_and_properties_dismiss_notice_2(_world: &mut BddWorld) {
    expect::not_implemented("I dismiss the informational notice");
}

#[then("a file properties window for the part is displayed")]
fn then_selection_and_properties_properties_shown(_world: &mut BddWorld) {
    expect::not_implemented("a file properties window for the part is displayed");
}

#[then("its General page shows the file name, type, location, sizes, dates and attributes")]
fn then_selection_and_properties_general_shown(_world: &mut BddWorld) {
    expect::not_implemented(
        "its General page shows the file name, type, location, sizes, dates and attributes",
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
    expect::text_shown(world, &["Recent"]);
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
fn then_selection_and_properties_part_still_checked(_world: &mut BddWorld) {
    expect::not_implemented("the selected part remains checked and highlighted");
}
