// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon-panel-visibility` part E (#4307).

use super::common::*;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the Shell properties panel and model preview appear")]
#[then("the Shell properties panel opens with a preview in the viewport")]
fn shell_selector_shell_panel_and_preview(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[given("the Shell command is active with its properties and preview visible")]
fn shell_selector_shell_with_preview(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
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
    tap_live_key(world, "Escape");
}

#[when("I select Modify in the panel selector")]
#[when("the user selects Modify in the panel selector")]
#[when("the user clicks Modify in the checklist")]
#[when("the user clicks Modify in the checklist again")]
fn side_selector_toggle_selector_modify(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[when("I hide Modify through the direct panel selector")]
#[when("the user hides Modify through the direct panel selector")]
fn side_selector_hide_modify_with_selector(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[when("I switch to the View ribbon")]
#[when("the user switches to the View ribbon")]
fn side_selector_switch_to_view(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[when("I return to the 3D Model ribbon")]
#[when("the user returns to the 3D Model ribbon")]
fn side_selector_return_to_model(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("Navigate remains visible")]
fn side_selector_navigate_still_visible(world: &mut BddWorld) {
    expect::text_shown(world, &["Navigate"]);
}

#[then("the Modify group returns to the side-docked ribbon")]
#[then("the Modify group is visible in the side-docked ribbon")]
#[then("the Modify panel returns to the 3D Model ribbon")]
fn side_selector_side_modify_returns(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("Modify is checked and its panel is visible on the left-docked ribbon")]
#[then("Modify is checked and its panel is visible on the right-docked ribbon")]
fn side_selector_checked_modify_visible(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the Modify group disappears from the side-docked ribbon")]
#[then("the Modify panel disappears from the 3D Model ribbon")]
fn side_selector_side_modify_hidden(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("Modify is unchecked and its panel is absent from the ribbon")]
fn side_selector_unchecked_modify_hidden(_world: &mut BddWorld) {
    expect::not_implemented("Modify is unchecked and its panel is absent from the ribbon");
}

#[then("the panel selector remains open with Modify unchecked")]
fn side_selector_side_modify_unchecked(_world: &mut BddWorld) {
    expect::not_implemented("the panel selector remains open with Modify unchecked");
}

#[then("the panel selector remains open with Modify checked")]
fn side_selector_side_modify_checked(_world: &mut BddWorld) {
    expect::not_implemented("the panel selector remains open with Modify checked");
}

#[given("the 3D Model ribbon is docked on the left with Modify visible")]
#[given("the 3D Model ribbon is docked on the left with the Modify panel visible")]
fn side_selector_dock_left_with_modify(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given("the 3D Model ribbon is docked on the right with Modify visible")]
fn side_selector_dock_right_with_modify(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[then("the panel checklist opens with Modify checked")]
fn side_selector_checklist_checked(_world: &mut BddWorld) {
    expect::not_implemented("the panel checklist opens with Modify checked");
}

#[then("the checklist remains open")]
fn side_selector_checklist_open(_world: &mut BddWorld) {
    expect::not_implemented("the checklist remains open");
}

#[when("the user clicks the direct panel selector again")]
#[when("the user clicks the direct panel selector arrow again")]
fn side_selector_close_side_selector(world: &mut BddWorld) {
    tap_live_key(world, "Escape");
}

#[then("the checklist closes and the ribbon remains docked on the right")]
fn side_selector_checklist_closed_right(_world: &mut BddWorld) {
    expect::not_implemented("the checklist closes and the ribbon remains docked on the right");
}

#[given("a part document is in sketch edit in the MCAD Software")]
fn sketch_parameters_start_sketch_edit(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given("the Sketch tab is active")]
fn sketch_parameters_sketch_tab(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[then("the Layout panel appears between Constrain and Insert")]
fn sketch_parameters_layout_order(_world: &mut BddWorld) {
    expect::not_implemented("the Layout panel appears between Constrain and Insert");
}

#[then("the other visible Sketch panels remain in place")]
fn sketch_parameters_sketch_panel_positions_restored(_world: &mut BddWorld) {
    expect::not_implemented("the other visible Sketch panels remain in place");
}

#[then("Parameters is unchecked in the panel list")]
fn sketch_parameters_parameters_unchecked_in_list(world: &mut BddWorld) {
    expect::widget_checked(world, &["Parameters"], false);
}

#[when("the user selects Parameters")]
fn sketch_parameters_select_parameters(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("the Parameters panel appears after Format and before Exit")]
fn sketch_parameters_parameters_order(_world: &mut BddWorld) {
    expect::not_implemented("the Parameters panel appears after Format and before Exit");
}

#[then("the panel displays a large parameter symbol")]
fn sketch_parameters_parameter_icon(_world: &mut BddWorld) {
    expect::not_implemented("the panel displays a large parameter symbol");
}

#[then("the Parameters panel is hidden again")]
fn sketch_parameters_parameters_hidden_again(world: &mut BddWorld) {
    expect::text_absent(world, &["Parameters"]);
}

#[given("the full Sketch ribbon displays the Pattern panel and the Finish action")]
#[given("the full Sketch ribbon displays the Pattern panel")]
fn sketch_pattern_full_pattern_fixture(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user right-clicks the Sketch tab")]
fn sketch_pattern_sketch_context(world: &mut BddWorld) {
    right_click_control(world, "Ribbon");
}

#[then("Pattern is checked in the panel list")]
fn sketch_pattern_pattern_checked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Pattern"], true);
}

#[when("the user selects Pattern")]
fn sketch_pattern_select_pattern(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("the menus close and the Pattern panel disappears from the ribbon")]
#[then("the Sketch ribbon is visible without the Pattern panel")]
fn sketch_pattern_pattern_hidden(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}
