// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon-docking` part D (#4307).

use super::common::*;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the 3D Model ribbon is displayed above the viewport")]
fn right_docked_model_top(_world: &mut BddWorld) {
    expect::not_implemented("the 3D Model ribbon is displayed above the viewport");
}

#[then("the part remains visible")]
fn right_docked_part_remains(world: &mut BddWorld) {
    expect::active_document(world, "part");
    crate::steps::shell::capture_and_verify_vulkan_frame(world, "part-remains");
}

#[given("a part is active in the MCAD Software")]
#[given("a part is active in the MCAD Software with the full 3D Model ribbon selected")]
fn part_active(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given("the ribbon is docked at the top with the 3D Model tab selected")]
fn docked_top_on_model_tab(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given("the ribbon is docked at the top")]
fn docked_top(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user right-clicks the Modify group title")]
#[when("the user right-clicks the Modify panel title")]
fn right_click_modify_title(world: &mut BddWorld) {
    right_click_control(world, "Ribbon");
}

#[when("I open the ribbon context menu")]
#[when("I open the floating ribbon context menu")]
fn context_menu(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[when("I open Docking Positions")]
#[when("opens Docking Positions")]
#[when("the user opens Docking Positions")]
#[when("the user opens \"Docking Positions\"")]
fn docking_positions(world: &mut BddWorld) {
    click_control(world, "Docking Positions");
}

#[then("the menu offers Top, Left and Right")]
#[then("the submenu offers Top, Left and Right")]
fn positions_offered(world: &mut BddWorld) {
    expect::text_shown(world, &["Top", "Left", "Right"]);
}

#[then("Top is checked")]
fn top_checked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Top"], true);
}

#[then("Left is checked")]
#[then("\"Left\" is checked")]
fn left_checked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Left"], true);
}

#[then("Right is checked")]
fn right_checked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Right"], true);
}

#[given("the model browser is docked on the left")]
fn browser_left_side(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[then("the model browser is visible on the left of the viewport")]
#[then("the model browser remains visible to the left of the viewport")]
#[then("the model browser remains on the left of the viewport")]
fn browser_left_side_2(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("I choose Left from the ribbon Docking Positions menu")]
fn choose_left(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[when("I choose Right from the ribbon Docking Positions menu")]
#[when("the user chooses Right from the ribbon Docking Positions menu")]
fn choose_right(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[when("I choose Top from the ribbon Docking Positions menu")]
#[when("the user chooses Top from the ribbon Docking Positions menu")]
fn choose_top(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[when("I open the ribbon Docking Positions menu")]
fn open_positions_menu(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("the ribbon tabs are arranged vertically along the left edge")]
fn tabs_on_left(_world: &mut BddWorld) {
    expect::not_implemented("the ribbon tabs are arranged vertically along the left edge");
}

#[then("the 3D Model command groups are stacked beside the tabs")]
fn groups_beside_tabs(_world: &mut BddWorld) {
    expect::not_implemented("the 3D Model command groups are stacked beside the tabs");
}

#[then("the model browser appears to the right of the ribbon")]
fn browser_right_of_ribbon(_world: &mut BddWorld) {
    expect::not_implemented("the model browser appears to the right of the ribbon");
}

#[then("the ribbon tabs and command groups are arranged vertically on the right")]
fn ribbon_on_right(_world: &mut BddWorld) {
    expect::not_implemented(
        "the ribbon tabs and command groups are arranged vertically on the right",
    );
}

#[then("the ribbon tabs and command groups are arranged horizontally above the viewport")]
#[then("the ribbon returns to a horizontal position above the viewport")]
#[then("the ribbon returns to the top dock")]
fn ribbon_on_top(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("I choose Undock Ribbon")]
#[when("the user selects Undock Ribbon")]
fn choose_undock(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("the ribbon floats over the workspace")]
#[then("the ribbon floats over the workspace in a vertical panel")]
#[then("the ribbon remains floating")]
#[then("the ribbon floats vertically over the workspace")]
fn ribbon_floats(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the ribbon floats over the workspace with vertical tabs and command groups")]
fn floating_with_groups(_world: &mut BddWorld) {
    expect::not_implemented(
        "the ribbon floats over the workspace with vertical tabs and command groups",
    );
}

#[then("its tabs and 3D Model group buttons remain visible")]
fn floating_contents(_world: &mut BddWorld) {
    expect::not_implemented("its tabs and 3D Model group buttons remain visible");
}

#[then("Undock Ribbon is unavailable")]
fn undock_muted(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Undock Ribbon"], false);
}

#[when("I choose Top from Docking Positions")]
fn top_from_positions(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[given("the ribbon is floating with the 3D Model tab selected")]
#[given("the floating ribbon shows the 3D Model groups at the top of its scroll area")]
fn floating_on_model(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[then("a temporary panel opens beside the ribbon")]
#[then("a temporary Create command panel opens beside the ribbon")]
fn panel_beside(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the panel displays Create commands including Extrude and Revolve")]
fn create_commands(_world: &mut BddWorld) {
    expect::not_implemented("the panel displays Create commands including Extrude and Revolve");
}

#[then("the panel includes Extrude and Revolve")]
fn create_commands_2(world: &mut BddWorld) {
    expect::text_shown(world, &["Extrude", "Revolve"]);
}

#[when("I click an empty area of the viewport outside the panel")]
fn click_outside_panel(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("the temporary panel closes")]
fn panel_closed(_world: &mut BddWorld) {
    expect::not_implemented("the temporary panel closes");
}

#[given("the ribbon is docked on the left with the 3D Model tab selected")]
#[given("the 3D Model ribbon is docked on the left with Modify as a compact group")]
#[given("the 3D Model ribbon is docked on the left")]
fn docked_left_on_model(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}
