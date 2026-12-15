// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon-panel-visibility` part F (#4307).

use crate::{
    steps::shell::helpers::{step_check, step_op},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[then("the remaining ribbon panels reflow and Finish remains visible")]
fn sketch_pattern_sketch_reflows(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "sketch_pattern_sketch_reflows",
    );
}

#[when("the user reopens Show Panels from the Sketch tab context menu")]
#[when("the user opens Show Panels from the Sketch tab context menu")]
fn sketch_pattern_sketch_show_panels(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_panel_visibility",
        "sketch_pattern_sketch_show_panels",
    );
}

#[then("Pattern is unchecked")]
fn sketch_pattern_pattern_unchecked(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "sketch_pattern_pattern_unchecked",
    );
}

#[then("the Pattern panel returns to the Sketch ribbon")]
fn sketch_pattern_pattern_returns(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "sketch_pattern_pattern_returns",
    );
}

#[then("Finish remains visible")]
fn sketch_pattern_finish_visible(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "sketch_pattern_finish_visible",
    );
}

#[when("the user hides Pattern using Show Panels in the Sketch tab context menu")]
fn sketch_pattern_hide_pattern(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_panel_visibility",
        "sketch_pattern_hide_pattern",
    );
}

#[when("the user finishes the sketch without changing geometry")]
fn sketch_pattern_finish_without_editing(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_panel_visibility",
        "sketch_pattern_finish_without_editing",
    );
}

#[when("the user reopens the same sketch from the model browser")]
fn sketch_pattern_reopen_same_sketch(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_panel_visibility",
        "sketch_pattern_reopen_same_sketch",
    );
}

#[given("the Parameters panel is hidden")]
#[given("Parameters is hidden")]
#[then("the Parameters panel disappears from the ribbon")]
#[then("the Parameters group button disappears")]
#[then("the Parameters panel is absent from the expanded ribbon")]
fn parameters_hidden(world: &mut BddWorld) {
    step_op(world, "ribbon_panel_visibility", "parameters_hidden");
}

#[when("I open the ribbon context menu and expand Show Panels")]
#[when("I open Show Panels on the left-docked ribbon")]
#[when("I open Show Panels on the floating ribbon")]
#[when("I open Show Panels on the top ribbon")]
#[when("I open the compact ribbon context menu and expand Show Panels")]
#[when("the user opens the compact ribbon context menu and expand Show Panels")]
#[when("I reopen Show Panels")]
#[when("I reopen Show Panels from the ribbon context menu")]
#[when("I open the View ribbon context menu and expand Show Panels")]
#[when("the user opens the View ribbon context menu and expand Show Panels")]
#[when("I reopen Show Panels on the View ribbon")]
#[when("the user reopens Show Panels on the View ribbon")]
fn show_panels(world: &mut BddWorld) {
    step_op(world, "ribbon_panel_visibility", "show_panels");
}

#[then("Parameters is unchecked")]
fn parameters_unchecked(world: &mut BddWorld) {
    step_check(world, "ribbon_panel_visibility", "parameters_unchecked");
}

#[then("visible panels including Create and Modify are checked")]
fn visible_checked(world: &mut BddWorld) {
    step_check(world, "ribbon_panel_visibility", "visible_checked");
}

#[when("I select Parameters in Show Panels")]
#[when("the user selects Parameters in Show Panels")]
#[when("I select Parameters again")]
fn toggle_parameters(world: &mut BddWorld) {
    step_op(world, "ribbon_panel_visibility", "toggle_parameters");
}

#[then("the Parameters panel appears in the ribbon")]
#[then("the Parameters panel is still visible")]
#[then("its 3D Model ribbon also shows the Parameters panel")]
#[then("its Parameters panel remains visible")]
fn parameters_shown(world: &mut BddWorld) {
    step_check(world, "ribbon_panel_visibility", "parameters_shown");
}

#[then("Parameters is checked")]
fn parameters_checked(world: &mut BddWorld) {
    step_check(world, "ribbon_panel_visibility", "parameters_checked");
}

#[given("two part documents are open in the MCAD Software")]
fn two_parts(world: &mut BddWorld) {
    step_op(world, "ribbon_panel_visibility", "two_parts");
}

#[given("the first part is active with the 3D Model ribbon expanded")]
fn first_active_expanded(world: &mut BddWorld) {
    step_op(world, "ribbon_panel_visibility", "first_active_expanded");
}

#[given("the Parameters panel is visible")]
#[given("the Parameters group button is visible")]
fn parameters_made_visible(world: &mut BddWorld) {
    step_op(world, "ribbon_panel_visibility", "parameters_made_visible");
}

#[when("I return to the 3D Model ribbon tab")]
fn return_to_model(world: &mut BddWorld) {
    step_op(world, "ribbon_panel_visibility", "return_to_model");
}

#[when("I activate the second part document")]
#[when("the user activates the second part document")]
fn activate_second(world: &mut BddWorld) {
    step_op(world, "ribbon_panel_visibility", "activate_second");
}

#[when("I return to the first part document")]
#[when("the user returns to the first part document")]
fn activate_first(world: &mut BddWorld) {
    step_op(world, "ribbon_panel_visibility", "activate_first");
}

#[then("Visibility, Appearance, Windows and Navigate are checked")]
fn view_panels_checked(world: &mut BddWorld) {
    step_check(world, "ribbon_panel_visibility", "view_panels_checked");
}

#[when("I select Navigate in Show Panels")]
#[when("the user selects Navigate in Show Panels")]
fn toggle_navigate(world: &mut BddWorld) {
    step_op(world, "ribbon_panel_visibility", "toggle_navigate");
}

#[then("the Navigate panel disappears from the View ribbon")]
#[then("the Navigate panel remains hidden")]
fn navigate_hidden(world: &mut BddWorld) {
    step_check(world, "ribbon_panel_visibility", "navigate_hidden");
}

#[when("I switch to 3D Model and return to View")]
#[when("the user switches to 3D Model and returns to View")]
fn switch_and_return(world: &mut BddWorld) {
    step_op(world, "ribbon_panel_visibility", "switch_and_return");
}

#[then("Navigate is unchecked")]
fn navigate_unchecked(world: &mut BddWorld) {
    step_check(world, "ribbon_panel_visibility", "navigate_unchecked");
}

#[then("the Navigate panel reappears on the View ribbon")]
fn navigate_back(world: &mut BddWorld) {
    step_check(world, "ribbon_panel_visibility", "navigate_back");
}

#[given("the 3D Model ribbon shows compact group buttons")]
fn model_compact(world: &mut BddWorld) {
    step_op(world, "ribbon_panel_visibility", "model_compact");
}

#[when("I return the ribbon to its expanded display")]
#[when("the user returns the ribbon to its expanded display")]
fn return_expanded(world: &mut BddWorld) {
    step_op(world, "ribbon_panel_visibility", "return_expanded");
}

#[given("the Modify group is visible")]
#[given("the 3D Model ribbon is docked at the top with Modify visible")]
#[then("the Modify group returns to the left-docked ribbon")]
#[then("the Modify panel is visible in the top ribbon")]
#[then("the Modify group appears in the floating ribbon")]
#[then("the Modify panel is visible again")]
fn modify_visible(world: &mut BddWorld) {
    step_op(world, "ribbon_panel_visibility", "modify_visible");
}

#[then("Modify is checked")]
fn modify_checked(world: &mut BddWorld) {
    step_check(world, "ribbon_panel_visibility", "modify_checked");
}

#[when("I select Modify in Show Panels")]
#[when("I select Modify")]
fn toggle_modify(world: &mut BddWorld) {
    step_op(world, "ribbon_panel_visibility", "toggle_modify");
}
