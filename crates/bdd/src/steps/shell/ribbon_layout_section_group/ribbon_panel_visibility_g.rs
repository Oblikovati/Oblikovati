// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon-panel-visibility` part G (#4307).

use crate::{
    steps::shell::helpers::{step_check, step_op},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[then("the Modify panel disappears from the ribbon")]
#[then("the floating ribbon does not show the Modify group")]
#[then("the floating ribbon no longer shows the Modify group")]
#[then("the top ribbon does not show the Modify panel")]
#[then("the Modify group remains hidden")]
fn modify_gone(world: &mut BddWorld) {
    step_check(world, "ribbon_panel_visibility", "modify_gone");
}

#[then("the remaining ribbon groups reflow vertically")]
fn groups_reflow(world: &mut BddWorld) {
    step_check(world, "ribbon_panel_visibility", "groups_reflow");
}

#[then("Modify is unchecked")]
fn modify_unchecked(world: &mut BddWorld) {
    step_check(world, "ribbon_panel_visibility", "modify_unchecked");
}

#[when("I hide Modify through Show Panels")]
fn hide_modify(world: &mut BddWorld) {
    step_op(world, "ribbon_panel_visibility", "hide_modify");
}

#[when("I dock the ribbon on the left")]
fn dock_left(world: &mut BddWorld) {
    step_op(world, "ribbon_panel_visibility", "dock_left");
}

#[then("the ribbon is docked on the left")]
fn is_docked_left(world: &mut BddWorld) {
    step_check(world, "ribbon_panel_visibility", "is_docked_left");
}

#[when("I undock the ribbon")]
fn undock(world: &mut BddWorld) {
    step_op(world, "ribbon_panel_visibility", "undock");
}

#[given("the floating 3D Model ribbon shows the Modify group")]
fn floating_with_modify(world: &mut BddWorld) {
    step_op(world, "ribbon_panel_visibility", "floating_with_modify");
}

#[when("I dock the ribbon at the top")]
fn dock_top(world: &mut BddWorld) {
    step_op(world, "ribbon_panel_visibility", "dock_top");
}

#[given("the expanded 3D Model ribbon shows Modify and Pattern")]
fn modify_and_pattern(world: &mut BddWorld) {
    step_op(world, "ribbon_panel_visibility", "modify_and_pattern");
}

#[when("I hide Pattern through Show Panels")]
fn hide_pattern(world: &mut BddWorld) {
    step_op(world, "ribbon_panel_visibility", "hide_pattern");
}

#[then("neither Modify nor Pattern is visible in the ribbon")]
fn neither_visible(world: &mut BddWorld) {
    step_check(world, "ribbon_panel_visibility", "neither_visible");
}

#[then("Modify and Pattern are both unchecked")]
fn both_unchecked(world: &mut BddWorld) {
    step_check(world, "ribbon_panel_visibility", "both_unchecked");
}

#[then("Modify appears in the ribbon")]
fn modify_appears(world: &mut BddWorld) {
    step_check(world, "ribbon_panel_visibility", "modify_appears");
}

#[then("Pattern remains hidden")]
fn pattern_hidden(world: &mut BddWorld) {
    step_check(world, "ribbon_panel_visibility", "pattern_hidden");
}

#[then("Modify is checked and Pattern is unchecked")]
fn modify_checked_only(world: &mut BddWorld) {
    step_check(world, "ribbon_panel_visibility", "modify_checked_only");
}

#[when("I select Pattern")]
fn select_pattern(world: &mut BddWorld) {
    step_op(world, "ribbon_panel_visibility", "select_pattern");
}

#[then("both panels are visible in the ribbon")]
fn both_visible(world: &mut BddWorld) {
    step_check(world, "ribbon_panel_visibility", "both_visible");
}

#[given("Modify is visible on the 3D Model ribbon")]
fn modify_on_model(world: &mut BddWorld) {
    step_op(world, "ribbon_panel_visibility", "modify_on_model");
}

#[given("Navigate is visible on the View ribbon")]
fn navigate_visible(world: &mut BddWorld) {
    step_op(world, "ribbon_panel_visibility", "navigate_visible");
}

#[when("I hide Modify on 3D Model through Show Panels")]
#[when("I restore Modify through Show Panels")]
fn toggle_modify_panel(world: &mut BddWorld) {
    step_op(world, "ribbon_panel_visibility", "toggle_modify_panel");
}

#[when("I switch to View and hide Navigate through Show Panels")]
fn hide_navigate(world: &mut BddWorld) {
    step_op(world, "ribbon_panel_visibility", "hide_navigate");
}

#[when("I return to 3D Model")]
fn return_model(world: &mut BddWorld) {
    step_op(world, "ribbon_panel_visibility", "return_model");
}

#[then("Modify remains hidden")]
fn modify_hidden(world: &mut BddWorld) {
    step_check(world, "ribbon_panel_visibility", "modify_hidden");
}

#[when("I switch to View")]
fn switch_view(world: &mut BddWorld) {
    step_op(world, "ribbon_panel_visibility", "switch_view");
}

#[then("Navigate remains hidden")]
fn navigate_stays_hidden(world: &mut BddWorld) {
    step_check(world, "ribbon_panel_visibility", "navigate_stays_hidden");
}

#[when("I open Show Panels on the View ribbon")]
fn panels_on_view(world: &mut BddWorld) {
    step_op(world, "ribbon_panel_visibility", "panels_on_view");
}

#[when("I select Navigate")]
fn select_navigate(world: &mut BddWorld) {
    step_op(world, "ribbon_panel_visibility", "select_navigate");
}

#[then("the Navigate panel appears on the View ribbon")]
fn navigate_appears(world: &mut BddWorld) {
    step_check(world, "ribbon_panel_visibility", "navigate_appears");
}

#[given("the Create and Modify panels are visible")]
#[given("the 3D Model ribbon shows Create and Modify")]
fn shows_create_modify(world: &mut BddWorld) {
    step_op(world, "ribbon_panel_visibility", "shows_create_modify");
}

#[given("the View ribbon is expanded with Visibility, Appearance, Windows and Navigate visible")]
#[given("the View ribbon is expanded with the Navigate panel visible")]
fn view_ribbon_expanded(world: &mut BddWorld) {
    step_op(world, "ribbon_panel_visibility", "view_ribbon_expanded");
}

#[given("the 3D Model ribbon is expanded and docked at the top")]
#[given("the expanded 3D Model ribbon is docked at the top")]
fn model_ribbon_at_top(world: &mut BddWorld) {
    step_op(world, "ribbon_panel_visibility", "model_ribbon_at_top");
}

#[given("it shows Create and Modify while Parameters is hidden")]
fn create_modify_without_parameters(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_panel_visibility",
        "create_modify_without_parameters",
    );
}

#[then("Create and Modify are checked and Parameters is unchecked")]
fn checks_read(world: &mut BddWorld) {
    step_check(world, "ribbon_panel_visibility", "checks_read");
}

#[then("the Show Panels submenu closes")]
fn submenu_closed(world: &mut BddWorld) {
    step_check(world, "ribbon_panel_visibility", "submenu_closed");
}

#[then("the ribbon context menu remains open")]
fn context_open(world: &mut BddWorld) {
    step_check(world, "ribbon_panel_visibility", "context_open");
}

#[when("I press Escape again")]
fn escape_again(world: &mut BddWorld) {
    step_op(world, "ribbon_panel_visibility", "escape_again");
}
