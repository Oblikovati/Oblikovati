// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon-panel-visibility` part E (#4307).

use crate::{
    steps::shell::helpers::{step_check, step_op},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[then("the Shell properties panel and model preview appear")]
#[then("the Shell properties panel opens with a preview in the viewport")]
fn shell_selector_shell_panel_and_preview(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "shell_selector_shell_panel_and_preview",
    );
}

#[given("the Shell command is active with its properties and preview visible")]
fn shell_selector_shell_with_preview(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_panel_visibility",
        "shell_selector_shell_with_preview",
    );
}

#[when("I open the direct panel selector")]
#[when("the user clicks the direct panel selector at the bottom of the ribbon")]
#[when("the user clicks the direct panel selector arrow")]
#[when("the user clicks the direct panel selector")]
#[when("the user opens the direct panel selector")]
#[when("the user opens the direct panel visibility list")]
#[when("the user opens the direct ribbon panel selector")]
#[given("the direct panel selector is open")]
#[given("the direct panel visibility list is open")]
#[given("the ribbon panel selector is open")]
fn side_selector_open_side_selector(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_panel_visibility",
        "side_selector_open_side_selector",
    );
}

#[when("I select Modify in the panel selector")]
#[when("the user selects Modify in the panel selector")]
#[when("the user clicks Modify in the checklist")]
#[when("the user clicks Modify in the checklist again")]
fn side_selector_toggle_selector_modify(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_panel_visibility",
        "side_selector_toggle_selector_modify",
    );
}

#[when("I hide Modify through the direct panel selector")]
#[when("the user hides Modify through the direct panel selector")]
fn side_selector_hide_modify_with_selector(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_panel_visibility",
        "side_selector_hide_modify_with_selector",
    );
}

#[when("I switch to the View ribbon")]
#[when("the user switches to the View ribbon")]
fn side_selector_switch_to_view(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_panel_visibility",
        "side_selector_switch_to_view",
    );
}

#[when("I return to the 3D Model ribbon")]
#[when("the user returns to the 3D Model ribbon")]
fn side_selector_return_to_model(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_panel_visibility",
        "side_selector_return_to_model",
    );
}

#[then("Navigate remains visible")]
fn side_selector_navigate_still_visible(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "side_selector_navigate_still_visible",
    );
}

#[then("the Modify group returns to the side-docked ribbon")]
#[then("the Modify group is visible in the side-docked ribbon")]
#[then("the Modify panel returns to the 3D Model ribbon")]
fn side_selector_side_modify_returns(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "side_selector_side_modify_returns",
    );
}

#[then("Modify is checked and its panel is visible on the left-docked ribbon")]
#[then("Modify is checked and its panel is visible on the right-docked ribbon")]
fn side_selector_checked_modify_visible(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "side_selector_checked_modify_visible",
    );
}

#[then("the Modify group disappears from the side-docked ribbon")]
#[then("the Modify panel disappears from the 3D Model ribbon")]
fn side_selector_side_modify_hidden(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "side_selector_side_modify_hidden",
    );
}

#[then("Modify is unchecked and its panel is absent from the ribbon")]
fn side_selector_unchecked_modify_hidden(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "side_selector_unchecked_modify_hidden",
    );
}

#[then("the panel selector remains open with Modify unchecked")]
fn side_selector_side_modify_unchecked(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "side_selector_side_modify_unchecked",
    );
}

#[then("the panel selector remains open with Modify checked")]
fn side_selector_side_modify_checked(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "side_selector_side_modify_checked",
    );
}

#[given("the 3D Model ribbon is docked on the left with Modify visible")]
#[given("the 3D Model ribbon is docked on the left with the Modify panel visible")]
fn side_selector_dock_left_with_modify(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_panel_visibility",
        "side_selector_dock_left_with_modify",
    );
}

#[given("the 3D Model ribbon is docked on the right with Modify visible")]
fn side_selector_dock_right_with_modify(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_panel_visibility",
        "side_selector_dock_right_with_modify",
    );
}

#[then("the panel checklist opens with Modify checked")]
fn side_selector_checklist_checked(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "side_selector_checklist_checked",
    );
}

#[then("the checklist remains open")]
fn side_selector_checklist_open(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "side_selector_checklist_open",
    );
}

#[when("the user clicks the direct panel selector again")]
#[when("the user clicks the direct panel selector arrow again")]
fn side_selector_close_side_selector(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_panel_visibility",
        "side_selector_close_side_selector",
    );
}

#[then("the checklist closes and the ribbon remains docked on the right")]
fn side_selector_checklist_closed_right(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "side_selector_checklist_closed_right",
    );
}

#[given("a part document is in sketch edit in the MCAD Software")]
fn sketch_parameters_start_sketch_edit(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_panel_visibility",
        "sketch_parameters_start_sketch_edit",
    );
}

#[given("the Sketch tab is active")]
fn sketch_parameters_sketch_tab(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_panel_visibility",
        "sketch_parameters_sketch_tab",
    );
}

#[then("the Layout panel appears between Constrain and Insert")]
fn sketch_parameters_layout_order(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "sketch_parameters_layout_order",
    );
}

#[then("the other visible Sketch panels remain in place")]
fn sketch_parameters_sketch_panel_positions_restored(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "sketch_parameters_sketch_panel_positions_restored",
    );
}

#[then("Parameters is unchecked in the panel list")]
fn sketch_parameters_parameters_unchecked_in_list(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "sketch_parameters_parameters_unchecked_in_list",
    );
}

#[when("the user selects Parameters")]
fn sketch_parameters_select_parameters(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_panel_visibility",
        "sketch_parameters_select_parameters",
    );
}

#[then("the Parameters panel appears after Format and before Exit")]
fn sketch_parameters_parameters_order(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "sketch_parameters_parameters_order",
    );
}

#[then("the panel displays a large parameter symbol")]
fn sketch_parameters_parameter_icon(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "sketch_parameters_parameter_icon",
    );
}

#[then("the Parameters panel is hidden again")]
fn sketch_parameters_parameters_hidden_again(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "sketch_parameters_parameters_hidden_again",
    );
}

#[given("the full Sketch ribbon displays the Pattern panel and the Finish action")]
#[given("the full Sketch ribbon displays the Pattern panel")]
fn sketch_pattern_full_pattern_fixture(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_panel_visibility",
        "sketch_pattern_full_pattern_fixture",
    );
}

#[when("the user right-clicks the Sketch tab")]
fn sketch_pattern_sketch_context(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_panel_visibility",
        "sketch_pattern_sketch_context",
    );
}

#[then("Pattern is checked in the panel list")]
fn sketch_pattern_pattern_checked(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "sketch_pattern_pattern_checked",
    );
}

#[when("the user selects Pattern")]
fn sketch_pattern_select_pattern(world: &mut BddWorld) {
    step_op(
        world,
        "ribbon_panel_visibility",
        "sketch_pattern_select_pattern",
    );
}

#[then("the menus close and the Pattern panel disappears from the ribbon")]
#[then("the Sketch ribbon is visible without the Pattern panel")]
fn sketch_pattern_pattern_hidden(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_panel_visibility",
        "sketch_pattern_pattern_hidden",
    );
}
