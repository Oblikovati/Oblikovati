// SPDX-License-Identifier: GPL-2.0-only
//! Home and recent documents black-box Cucumber steps (part 5 of 10) (#4307).

use crate::steps::shell::helpers::{set_flag, step_check, step_op};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the list has Name, Location, Date Modified, Last Opened and Size headers")]
fn then_open_options_and_metadata_all_headers(world: &mut BddWorld) {
    step_check(
        world,
        "home_recent",
        "then_open_options_and_metadata_all_headers",
    );
}

#[then("the part row shows its name, location, dates and size")]
fn then_open_options_and_metadata_part_row_facts(world: &mut BddWorld) {
    step_check(
        world,
        "home_recent",
        "then_open_options_and_metadata_part_row_facts",
    );
}

#[then("the part and drawing rows show different document-type symbols")]
fn then_open_options_and_metadata_different_symbols(world: &mut BddWorld) {
    step_check(
        world,
        "home_recent",
        "then_open_options_and_metadata_different_symbols",
    );
}

#[given(
    "the MCAD Software starts with an isolated Recent profile prepared from a disposable copy of `fixtures/cad/home-recent-native`"
)]
fn given_published_profile_prepare_published_profile(world: &mut BddWorld) {
    set_flag(
        world,
        "home_recent.given_published_profile_prepare_published_profile",
        true,
    );
}

#[given(
    "a fresh MCAD Software process starts with an isolated Recent profile prepared from a disposable copy of `fixtures/cad/home-recent-native`"
)]
fn given_published_profile_prepare_published_profile_2(world: &mut BddWorld) {
    set_flag(
        world,
        "home_recent.given_published_profile_prepare_published_profile_2",
        true,
    );
}

#[given("Part23.opd from the disposable package is open with Sketch1 being edited")]
fn given_published_profile_edit_part23(world: &mut BddWorld) {
    set_flag(
        world,
        "home_recent.given_published_profile_edit_part23",
        true,
    );
}

#[given("no other visible recent document matches \"Part26\"")]
fn given_published_profile_no_other_matches(world: &mut BddWorld) {
    set_flag(
        world,
        "home_recent.given_published_profile_no_other_matches",
        true,
    );
}

#[given("a recent part named \"Part26\" is the only visible document matching that term")]
fn given_published_profile_no_other_matches_2(world: &mut BddWorld) {
    set_flag(
        world,
        "home_recent.given_published_profile_no_other_matches_2",
        true,
    );
}

#[given("the Home workspace is active with recent documents in List View")]
fn given_responsive_list_recent_list_with_dates(world: &mut BddWorld) {
    set_flag(
        world,
        "home_recent.given_responsive_list_recent_list_with_dates",
        true,
    );
}

#[when("the user narrows or shortens the main application window")]
fn when_responsive_list_resize_home(world: &mut BddWorld) {
    step_op(world, "home_recent", "when_responsive_list_resize_home");
}

#[then(
    "every visible row formats Date Modified and Last Opened using the same date format for that width"
)]
fn then_responsive_list_recent_dates_are_uniform(world: &mut BddWorld) {
    step_check(
        world,
        "home_recent",
        "then_responsive_list_recent_dates_are_uniform",
    );
}

#[then("filenames remain readable without collapsing columns into empty slivers")]
fn then_responsive_list_recent_names_keep_room(world: &mut BddWorld) {
    step_check(
        world,
        "home_recent",
        "then_responsive_list_recent_names_keep_room",
    );
}

#[then(
    "the scrolled list keeps bottom clearance so the last visible row is not clipped behind the document tab strip"
)]
fn then_responsive_list_last_recent_row_clears_tabs(world: &mut BddWorld) {
    step_check(
        world,
        "home_recent",
        "then_responsive_list_last_recent_row_clears_tabs",
    );
}

#[then(
    "the left action rail is separated from the Recent workspace by a 1px vertical divider with editorial padding and a clear visual break between New Part and New/Open"
)]
fn then_responsive_list_rail_divider_and_action_break(world: &mut BddWorld) {
    step_check(
        world,
        "home_recent",
        "then_responsive_list_rail_divider_and_action_break",
    );
}

#[then(
    "the Recent heading and single-row search/view toolbar sit cleanly above a full-width 36px sticky table header with crisp Unicode sort chevrons"
)]
fn then_responsive_list_recent_heading_toolbar_and_sticky_header(world: &mut BddWorld) {
    step_check(
        world,
        "home_recent",
        "then_responsive_list_recent_heading_toolbar_and_sticky_header",
    );
}

#[then(
    "filenames render as borderless text inside unified 40px full-row hover targets with right-aligned tabular Size values"
)]
fn then_responsive_list_unified_row_targets_and_size_alignment(world: &mut BddWorld) {
    step_check(
        world,
        "home_recent",
        "then_responsive_list_unified_row_targets_and_size_alignment",
    );
}

#[then("the first part's card is checked and highlighted")]
fn then_selection_and_properties_card_checked(world: &mut BddWorld) {
    step_check(
        world,
        "home_recent",
        "then_selection_and_properties_card_checked",
    );
}

#[when("the user checks the second part's card")]
fn when_selection_and_properties_check_card(world: &mut BddWorld) {
    step_op(
        world,
        "home_recent",
        "when_selection_and_properties_check_card",
    );
}

#[when("I check the second part's card")]
fn when_selection_and_properties_check_card_2(world: &mut BddWorld) {
    step_op(
        world,
        "home_recent",
        "when_selection_and_properties_check_card_2",
    );
}

#[then("assembly rows are displayed and the selected part is not displayed")]
fn then_selection_and_properties_assembly_only(world: &mut BddWorld) {
    step_check(
        world,
        "home_recent",
        "then_selection_and_properties_assembly_only",
    );
}

#[then("the part row is displayed again without a checkmark")]
fn then_selection_and_properties_part_unchecked(world: &mut BddWorld) {
    step_check(
        world,
        "home_recent",
        "then_selection_and_properties_part_unchecked",
    );
}

#[given(
    "the disposable copy of `fixtures/cad/home-recent-native/Part23.opd` is displayed in List View"
)]
fn given_selection_and_properties_part23_in_list(world: &mut BddWorld) {
    set_flag(
        world,
        "home_recent.given_selection_and_properties_part23_in_list",
        true,
    );
}

#[given("no Recent-file properties action has been requested in this process")]
fn given_selection_and_properties_no_properties_requested(world: &mut BddWorld) {
    set_flag(
        world,
        "home_recent.given_selection_and_properties_no_properties_requested",
        true,
    );
}

#[given("an informational notice is displayed after choosing its document properties action")]
fn given_selection_and_properties_notice_after_properties(world: &mut BddWorld) {
    set_flag(
        world,
        "home_recent.given_selection_and_properties_notice_after_properties",
        true,
    );
}

#[given(
    "the user chooses the part's document properties action and an informational notice is displayed"
)]
fn given_selection_and_properties_notice_after_properties_2(world: &mut BddWorld) {
    set_flag(
        world,
        "home_recent.given_selection_and_properties_notice_after_properties_2",
        true,
    );
}

#[when("the user dismisses the informational notice")]
fn when_selection_and_properties_dismiss_notice(world: &mut BddWorld) {
    step_op(
        world,
        "home_recent",
        "when_selection_and_properties_dismiss_notice",
    );
}

#[when("I dismiss the informational notice")]
fn when_selection_and_properties_dismiss_notice_2(world: &mut BddWorld) {
    step_op(
        world,
        "home_recent",
        "when_selection_and_properties_dismiss_notice_2",
    );
}

#[then("a file properties window for the part is displayed")]
fn then_selection_and_properties_properties_shown(world: &mut BddWorld) {
    step_check(
        world,
        "home_recent",
        "then_selection_and_properties_properties_shown",
    );
}

#[then("its General page shows the file name, type, location, sizes, dates and attributes")]
fn then_selection_and_properties_general_shown(world: &mut BddWorld) {
    step_check(
        world,
        "home_recent",
        "then_selection_and_properties_general_shown",
    );
}

#[when("the user dismisses the properties window")]
fn when_selection_and_properties_dismiss_properties(world: &mut BddWorld) {
    step_op(
        world,
        "home_recent",
        "when_selection_and_properties_dismiss_properties",
    );
}

#[when("I dismiss the properties window")]
fn when_selection_and_properties_dismiss_properties_2(world: &mut BddWorld) {
    step_op(
        world,
        "home_recent",
        "when_selection_and_properties_dismiss_properties_2",
    );
}

#[then("the Recent list is visible again")]
fn then_selection_and_properties_recent_visible(world: &mut BddWorld) {
    step_check(
        world,
        "home_recent",
        "then_selection_and_properties_recent_visible",
    );
}

#[given("a recent part and a recent assembly are checked in List View")]
fn given_selection_and_properties_mixed_checked(world: &mut BddWorld) {
    set_flag(
        world,
        "home_recent.given_selection_and_properties_mixed_checked",
        true,
    );
}

#[when("the user opens Filter and selects Part")]
fn when_selection_and_properties_filter_part(world: &mut BddWorld) {
    step_op(
        world,
        "home_recent",
        "when_selection_and_properties_filter_part",
    );
}

#[when("I open Filter and select Part")]
fn when_selection_and_properties_filter_part_2(world: &mut BddWorld) {
    step_op(
        world,
        "home_recent",
        "when_selection_and_properties_filter_part_2",
    );
}

#[then("the selected part remains checked and highlighted")]
fn then_selection_and_properties_part_still_checked(world: &mut BddWorld) {
    step_check(
        world,
        "home_recent",
        "then_selection_and_properties_part_still_checked",
    );
}
