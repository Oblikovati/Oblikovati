// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon-docking` part D (#4307).

use crate::{
    steps::shell::helpers::{step_check, step_op},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[then("the 3D Model ribbon is displayed above the viewport")]
fn right_docked_model_top(world: &mut BddWorld) {
    step_check(world, "ribbon_docking", "right_docked_model_top");
}

#[then("the part remains visible")]
fn right_docked_part_remains(world: &mut BddWorld) {
    step_check(world, "ribbon_docking", "right_docked_part_remains");
}

#[given("a part is active in the MCAD Software")]
#[given("a part is active in the MCAD Software with the full 3D Model ribbon selected")]
fn part_active(world: &mut BddWorld) {
    step_op(world, "ribbon_docking", "part_active");
}

#[given("the ribbon is docked at the top with the 3D Model tab selected")]
fn docked_top_on_model_tab(world: &mut BddWorld) {
    step_op(world, "ribbon_docking", "docked_top_on_model_tab");
}

#[given("the ribbon is docked at the top")]
fn docked_top(world: &mut BddWorld) {
    step_op(world, "ribbon_docking", "docked_top");
}

#[when("the user right-clicks the Modify group title")]
#[when("the user right-clicks the Modify panel title")]
fn right_click_modify_title(world: &mut BddWorld) {
    step_op(world, "ribbon_docking", "right_click_modify_title");
}

#[when("I open the ribbon context menu")]
#[when("I open the floating ribbon context menu")]
fn context_menu(world: &mut BddWorld) {
    step_op(world, "ribbon_docking", "context_menu");
}

#[when("I open Docking Positions")]
#[when("opens Docking Positions")]
#[when("the user opens Docking Positions")]
#[when("the user opens \"Docking Positions\"")]
fn docking_positions(world: &mut BddWorld) {
    step_op(world, "ribbon_docking", "docking_positions");
}

#[then("the menu offers Top, Left and Right")]
#[then("the submenu offers Top, Left and Right")]
fn positions_offered(world: &mut BddWorld) {
    step_check(world, "ribbon_docking", "positions_offered");
}

#[then("Top is checked")]
fn top_checked(world: &mut BddWorld) {
    step_check(world, "ribbon_docking", "top_checked");
}

#[then("Left is checked")]
#[then("\"Left\" is checked")]
fn left_checked(world: &mut BddWorld) {
    step_check(world, "ribbon_docking", "left_checked");
}

#[then("Right is checked")]
fn right_checked(world: &mut BddWorld) {
    step_check(world, "ribbon_docking", "right_checked");
}

#[given("the model browser is docked on the left")]
#[then("the model browser is visible on the left of the viewport")]
#[then("the model browser remains visible to the left of the viewport")]
#[then("the model browser remains on the left of the viewport")]
fn browser_left_side(world: &mut BddWorld) {
    step_op(world, "ribbon_docking", "browser_left_side");
}

#[when("I choose Left from the ribbon Docking Positions menu")]
fn choose_left(world: &mut BddWorld) {
    step_op(world, "ribbon_docking", "choose_left");
}

#[when("I choose Right from the ribbon Docking Positions menu")]
#[when("the user chooses Right from the ribbon Docking Positions menu")]
fn choose_right(world: &mut BddWorld) {
    step_op(world, "ribbon_docking", "choose_right");
}

#[when("I choose Top from the ribbon Docking Positions menu")]
#[when("the user chooses Top from the ribbon Docking Positions menu")]
fn choose_top(world: &mut BddWorld) {
    step_op(world, "ribbon_docking", "choose_top");
}

#[when("I open the ribbon Docking Positions menu")]
fn open_positions_menu(world: &mut BddWorld) {
    step_op(world, "ribbon_docking", "open_positions_menu");
}

#[then("the ribbon tabs are arranged vertically along the left edge")]
fn tabs_on_left(world: &mut BddWorld) {
    step_check(world, "ribbon_docking", "tabs_on_left");
}

#[then("the 3D Model command groups are stacked beside the tabs")]
fn groups_beside_tabs(world: &mut BddWorld) {
    step_check(world, "ribbon_docking", "groups_beside_tabs");
}

#[then("the model browser appears to the right of the ribbon")]
fn browser_right_of_ribbon(world: &mut BddWorld) {
    step_check(world, "ribbon_docking", "browser_right_of_ribbon");
}

#[then("the ribbon tabs and command groups are arranged vertically on the right")]
fn ribbon_on_right(world: &mut BddWorld) {
    step_check(world, "ribbon_docking", "ribbon_on_right");
}

#[then("the ribbon tabs and command groups are arranged horizontally above the viewport")]
#[then("the ribbon returns to a horizontal position above the viewport")]
#[then("the ribbon returns to the top dock")]
fn ribbon_on_top(world: &mut BddWorld) {
    step_check(world, "ribbon_docking", "ribbon_on_top");
}

#[when("I choose Undock Ribbon")]
#[when("the user selects Undock Ribbon")]
fn choose_undock(world: &mut BddWorld) {
    step_op(world, "ribbon_docking", "choose_undock");
}

#[then("the ribbon floats over the workspace")]
#[then("the ribbon floats over the workspace in a vertical panel")]
#[then("the ribbon remains floating")]
#[then("the ribbon floats vertically over the workspace")]
fn ribbon_floats(world: &mut BddWorld) {
    step_check(world, "ribbon_docking", "ribbon_floats");
}

#[then("the ribbon floats over the workspace with vertical tabs and command groups")]
fn floating_with_groups(world: &mut BddWorld) {
    step_check(world, "ribbon_docking", "floating_with_groups");
}

#[then("its tabs and 3D Model group buttons remain visible")]
fn floating_contents(world: &mut BddWorld) {
    step_check(world, "ribbon_docking", "floating_contents");
}

#[then("Undock Ribbon is unavailable")]
fn undock_muted(world: &mut BddWorld) {
    step_check(world, "ribbon_docking", "undock_muted");
}

#[when("I choose Top from Docking Positions")]
fn top_from_positions(world: &mut BddWorld) {
    step_op(world, "ribbon_docking", "top_from_positions");
}

#[given("the ribbon is floating with the 3D Model tab selected")]
#[given("the floating ribbon shows the 3D Model groups at the top of its scroll area")]
fn floating_on_model(world: &mut BddWorld) {
    step_op(world, "ribbon_docking", "floating_on_model");
}

#[then("a temporary panel opens beside the ribbon")]
#[then("a temporary Create command panel opens beside the ribbon")]
fn panel_beside(world: &mut BddWorld) {
    step_check(world, "ribbon_docking", "panel_beside");
}

#[then("the panel displays Create commands including Extrude and Revolve")]
#[then("the panel includes Extrude and Revolve")]
fn create_commands(world: &mut BddWorld) {
    step_check(world, "ribbon_docking", "create_commands");
}

#[when("I click an empty area of the viewport outside the panel")]
fn click_outside_panel(world: &mut BddWorld) {
    step_op(world, "ribbon_docking", "click_outside_panel");
}

#[then("the temporary panel closes")]
fn panel_closed(world: &mut BddWorld) {
    step_check(world, "ribbon_docking", "panel_closed");
}

#[given("the ribbon is docked on the left with the 3D Model tab selected")]
#[given("the 3D Model ribbon is docked on the left with Modify as a compact group")]
#[given("the 3D Model ribbon is docked on the left")]
fn docked_left_on_model(world: &mut BddWorld) {
    step_op(world, "ribbon_docking", "docked_left_on_model");
}
