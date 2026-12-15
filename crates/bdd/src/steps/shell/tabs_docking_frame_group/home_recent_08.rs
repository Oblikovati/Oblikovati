// SPDX-License-Identifier: GPL-2.0-only
//! Home and recent documents black-box Cucumber steps (part 8 of 10) (#4307).

use crate::steps::shell::helpers::{set_flag, step_check, step_op};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("a Pin control appears on the card")]
fn then_sort_and_rows_pin_offered(world: &mut BddWorld) {
    step_check(world, "home_recent", "then_sort_and_rows_pin_offered");
}

#[then("the control offers Pin again")]
fn then_sort_and_rows_pin_offered_2(world: &mut BddWorld) {
    step_check(world, "home_recent", "then_sort_and_rows_pin_offered_2");
}

#[when("the user activates Pin")]
fn when_sort_and_rows_activate_pin(world: &mut BddWorld) {
    step_op(world, "home_recent", "when_sort_and_rows_activate_pin");
}

#[when("I activate Pin")]
fn when_sort_and_rows_activate_pin_2(world: &mut BddWorld) {
    step_op(world, "home_recent", "when_sort_and_rows_activate_pin_2");
}

#[then("the control offers Unpin")]
fn then_sort_and_rows_unpin_offered(world: &mut BddWorld) {
    step_check(world, "home_recent", "then_sort_and_rows_unpin_offered");
}

#[then("the part remains in the recent grid")]
fn then_sort_and_rows_stays_in_grid(world: &mut BddWorld) {
    step_check(world, "home_recent", "then_sort_and_rows_stays_in_grid");
}

#[when("the user activates Unpin")]
fn when_sort_and_rows_activate_unpin(world: &mut BddWorld) {
    step_op(world, "home_recent", "when_sort_and_rows_activate_unpin");
}

#[when("I activate Unpin")]
fn when_sort_and_rows_activate_unpin_2(world: &mut BddWorld) {
    step_op(world, "home_recent", "when_sort_and_rows_activate_unpin_2");
}

#[when("the user opens Column Settings and clears Location")]
fn when_sort_and_rows_clear_location(world: &mut BddWorld) {
    step_op(world, "home_recent", "when_sort_and_rows_clear_location");
}

#[when("I open Column Settings and clear Location")]
fn when_sort_and_rows_clear_location_2(world: &mut BddWorld) {
    step_op(world, "home_recent", "when_sort_and_rows_clear_location_2");
}

#[then("Location is unchecked in Available Columns")]
fn then_sort_and_rows_location_unchecked(world: &mut BddWorld) {
    step_check(
        world,
        "home_recent",
        "then_sort_and_rows_location_unchecked",
    );
}

#[when("the user selects Location again")]
fn when_sort_and_rows_select_location(world: &mut BddWorld) {
    step_op(world, "home_recent", "when_sort_and_rows_select_location");
}

#[when("I select Location again")]
fn when_sort_and_rows_select_location_2(world: &mut BddWorld) {
    step_op(world, "home_recent", "when_sort_and_rows_select_location_2");
}

#[then("Location appears after the other adjustable columns")]
fn then_sort_and_rows_location_last(world: &mut BddWorld) {
    step_check(world, "home_recent", "then_sort_and_rows_location_last");
}

#[when("the user drags Location above Date Modified in Displayed Columns")]
fn when_sort_and_rows_drag_location(world: &mut BddWorld) {
    step_op(world, "home_recent", "when_sort_and_rows_drag_location");
}

#[when("I drag Location above Date Modified in Displayed Columns")]
fn when_sort_and_rows_drag_location_2(world: &mut BddWorld) {
    step_op(world, "home_recent", "when_sort_and_rows_drag_location_2");
}

#[then("Location appears immediately after Name in the list")]
fn then_sort_and_rows_location_back(world: &mut BddWorld) {
    step_check(world, "home_recent", "then_sort_and_rows_location_back");
}

#[given("the MCAD Software is launched without opening a document")]
fn given_startup_observation_start_without_recent_document(world: &mut BddWorld) {
    set_flag(
        world,
        "home_recent.given_startup_observation_start_without_recent_document",
        true,
    );
}

#[then("the Get Started tab is selected")]
fn then_startup_observation_startup_ribbon_is_get_started(world: &mut BddWorld) {
    step_check(
        world,
        "home_recent",
        "then_startup_observation_startup_ribbon_is_get_started",
    );
}

#[then("the Home workspace offers a New Part action")]
fn then_startup_observation_home_offers_new_part(world: &mut BddWorld) {
    step_check(
        world,
        "home_recent",
        "then_startup_observation_home_offers_new_part",
    );
}

#[then("the Model browser reports that no document is open")]
fn then_startup_observation_model_reports_no_document(world: &mut BddWorld) {
    step_check(
        world,
        "home_recent",
        "then_startup_observation_model_reports_no_document",
    );
}

#[then("Material Browser and Appearance Browser are available in the right dock")]
fn then_startup_observation_startup_asset_browsers_are_docked(world: &mut BddWorld) {
    step_check(
        world,
        "home_recent",
        "then_startup_observation_startup_asset_browsers_are_docked",
    );
}

#[then("the selected browser panel asks the user to select a part to browse its assets")]
fn then_startup_observation_selected_asset_browser_requests_a_part(world: &mut BddWorld) {
    step_check(
        world,
        "home_recent",
        "then_startup_observation_selected_asset_browser_requests_a_part",
    );
}

#[given("Home is active in the MCAD Software")]
fn given_steps_home_active(world: &mut BddWorld) {
    set_flag(world, "home_recent.given_steps_home_active", true);
}

#[given("the Home workspace is active in the MCAD Software")]
fn given_steps_home_active_2(world: &mut BddWorld) {
    set_flag(world, "home_recent.given_steps_home_active_2", true);
}

#[given(regex = r#"^the recent list contains a part named "Part26" and other documents$"#)]
fn given_steps_list_contains(world: &mut BddWorld) {
    set_flag(world, "home_recent.given_steps_list_contains", true);
}

#[given(regex = r#"^the recent list includes a part named "Part26" and other document types$"#)]
fn given_steps_list_contains_2(world: &mut BddWorld) {
    set_flag(world, "home_recent.given_steps_list_contains_2", true);
}

#[given("the recent list contains documents")]
fn given_steps_recent_list_filled(world: &mut BddWorld) {
    set_flag(world, "home_recent.given_steps_recent_list_filled", true);
}

#[then("the Home workspace displays Open and New actions in a left navigation rail")]
fn then_steps_rail_actions(world: &mut BddWorld) {
    step_check(world, "home_recent", "then_steps_rail_actions");
}

#[then("a Recent area appears to the right of the rail")]
fn then_steps_recent_area(world: &mut BddWorld) {
    step_check(world, "home_recent", "then_steps_recent_area");
}

#[then("the Recent area offers list view, grid view, search and filter controls")]
fn then_steps_recent_controls(world: &mut BddWorld) {
    step_check(world, "home_recent", "then_steps_recent_controls");
}

#[given("the recent documents are displayed as a list")]
fn given_steps_home_behind_menu(world: &mut BddWorld) {
    set_flag(world, "home_recent.given_steps_home_behind_menu", true);
}

#[given("recent documents are displayed in List View")]
fn given_steps_home_behind_menu_2(world: &mut BddWorld) {
    set_flag(world, "home_recent.given_steps_home_behind_menu_2", true);
}

#[given("recent documents are shown in List View")]
fn given_steps_home_behind_menu_3(world: &mut BddWorld) {
    set_flag(world, "home_recent.given_steps_home_behind_menu_3", true);
}

#[then("the Home recent-documents view remains visible around the menu")]
fn then_steps_home_behind_menu(world: &mut BddWorld) {
    step_check(world, "home_recent", "then_steps_home_behind_menu");
}

#[given("recent documents are in List View")]
fn given_steps_displayed_as_list(world: &mut BddWorld) {
    set_flag(world, "home_recent.given_steps_displayed_as_list", true);
}
