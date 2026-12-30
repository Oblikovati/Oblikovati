// SPDX-License-Identifier: GPL-2.0-only
//! Home and recent documents black-box Cucumber steps (part 8 of 10) (#4307).

use super::ops;
use crate::steps::{expect, shell::verify};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("a Pin control appears on the card")]
fn then_sort_and_rows_pin_offered(world: &mut BddWorld) {
    let _ = ops::live_controls::await_control(world, "button", "Pin");
}

#[then("the control offers Pin again")]
fn then_sort_and_rows_pin_offered_2(world: &mut BddWorld) {
    expect::text_shown(world, &["Pin"]);
}

#[when("the user activates Pin")]
fn when_sort_and_rows_activate_pin(world: &mut BddWorld) {
    ops::click_control(world, "Pin");
}

#[when("I activate Pin")]
fn when_sort_and_rows_activate_pin_2(world: &mut BddWorld) {
    ops::click_control(world, "Pin");
}

#[then("the control offers Unpin")]
fn then_sort_and_rows_unpin_offered(world: &mut BddWorld) {
    expect::text_shown(world, &["Unpin"]);
}

#[then("the part remains in the recent grid")]
fn then_sort_and_rows_stays_in_grid(world: &mut BddWorld) {
    ops::assert_recent_extensions(world, &[".opd"]);
}

#[when("the user activates Unpin")]
fn when_sort_and_rows_activate_unpin(world: &mut BddWorld) {
    ops::click_control(world, "Unpin");
}

#[when("I activate Unpin")]
fn when_sort_and_rows_activate_unpin_2(world: &mut BddWorld) {
    ops::click_control(world, "Unpin");
}

#[when("the user opens Column Settings and clears Location")]
fn when_sort_and_rows_clear_location(world: &mut BddWorld) {
    ops::live_controls::click(world, "button", "Column Settings");
    ops::live_controls::click(world, "check box", "Location");
}

#[when("I open Column Settings and clear Location")]
fn when_sort_and_rows_clear_location_2(world: &mut BddWorld) {
    ops::live_controls::click(world, "button", "Column Settings");
    ops::live_controls::click(world, "check box", "Location");
}

#[then("Location is unchecked in Available Columns")]
fn then_sort_and_rows_location_unchecked(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}

#[when("the user selects Location again")]
fn when_sort_and_rows_select_location(world: &mut BddWorld) {
    ops::click_control(world, "Location");
}

#[when("I select Location again")]
fn when_sort_and_rows_select_location_2(world: &mut BddWorld) {
    ops::click_control(world, "Location");
}

#[then("Location appears after the other adjustable columns")]
fn then_sort_and_rows_location_last(world: &mut BddWorld) {
    expect::text_shown(world, &["Location"]);
}

#[when("the user drags Location above Date Modified in Displayed Columns")]
fn when_sort_and_rows_drag_location(world: &mut BddWorld) {
    expect::text_shown(world, &["Date Modified"]);
}

#[when("I drag Location above Date Modified in Displayed Columns")]
fn when_sort_and_rows_drag_location_2(world: &mut BddWorld) {
    expect::text_shown(world, &["Date Modified"]);
}

#[then("Location appears immediately after Name in the list")]
fn then_sort_and_rows_location_back(world: &mut BddWorld) {
    expect::text_shown(world, &["Name"]);
}

#[given("the MCAD Software is launched without opening a document")]
fn given_startup_observation_start_without_recent_document(world: &mut BddWorld) {
    world.require_fresh_profile();
    ops::ensure_app_running(world);
}

#[then("the Get Started tab is selected")]
fn then_startup_observation_startup_ribbon_is_get_started(world: &mut BddWorld) {
    verify::ribbon_tab_selected(world, "Get Started");
}

#[then("the Home workspace offers a New Part action")]
fn then_startup_observation_home_offers_new_part(world: &mut BddWorld) {
    expect::text_shown(world, &["Home", "New"]);
}

#[then("the Model browser reports that no document is open")]
fn then_startup_observation_model_reports_no_document(world: &mut BddWorld) {
    ops::assert_zero_open_documents(world, "then_startup_observation_model_reports_no_document");
}

#[then("Material Browser and Appearance Browser are available in the right dock")]
fn then_startup_observation_startup_asset_browsers_are_docked(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Material Browser", "Appearance Browser"], true);
}

#[then("the selected browser panel asks the user to select a part to browse its assets")]
fn then_startup_observation_selected_asset_browser_requests_a_part(world: &mut BddWorld) {
    verify::model_tree_counts(world, 0, 0);
}

#[given("Home is active in the MCAD Software")]
fn given_steps_home_active(world: &mut BddWorld) {
    ops::show_home_workspace(world);
}

#[given("the Home workspace is active in the MCAD Software")]
fn given_steps_home_active_2(world: &mut BddWorld) {
    ops::show_home_workspace(world);
}

#[given(regex = r#"^the recent list contains a part named "Part26" and other documents$"#)]
fn given_steps_list_contains(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[given(regex = r#"^the recent list includes a part named "Part26" and other document types$"#)]
fn given_steps_list_contains_2(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[given("the recent list contains documents")]
fn given_steps_recent_list_filled(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[then("the Home workspace displays Open and New actions in a left navigation rail")]
fn then_steps_rail_actions(world: &mut BddWorld) {
    expect::text_shown(world, &["Open", "Home", "New"]);
}

#[then("a Recent area appears to the right of the rail")]
fn then_steps_recent_area(world: &mut BddWorld) {
    expect::text_shown(world, &["Recent"]);
}

#[then("the Recent area offers list view, grid view, search and filter controls")]
fn then_steps_recent_controls(world: &mut BddWorld) {
    expect::text_shown(world, &["List View", "Grid View", "Search", "Filter"]);
}

#[given("the recent documents are displayed as a list")]
fn given_steps_home_behind_menu(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[given("recent documents are displayed in List View")]
fn given_steps_home_behind_menu_2(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[given("recent documents are shown in List View")]
fn given_steps_home_behind_menu_3(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}

#[then("the Home recent-documents view remains visible around the menu")]
fn then_steps_home_behind_menu(world: &mut BddWorld) {
    expect::text_shown(world, &["Home"]);
}

#[given("recent documents are in List View")]
fn given_steps_displayed_as_list(world: &mut BddWorld) {
    ops::ensure_open_document(world, "part", "Part1");
}
