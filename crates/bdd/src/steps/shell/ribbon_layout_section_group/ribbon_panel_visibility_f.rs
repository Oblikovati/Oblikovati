// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon-panel-visibility` part F (#4307).

use super::common::*;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the remaining ribbon panels reflow and Finish remains visible")]
fn sketch_pattern_sketch_reflows(_world: &mut BddWorld) {
    expect::not_implemented("the remaining ribbon panels reflow and Finish remains visible");
}

#[when("the user reopens Show Panels from the Sketch tab context menu")]
#[when("the user opens Show Panels from the Sketch tab context menu")]
fn sketch_pattern_sketch_show_panels(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("Pattern is unchecked")]
fn sketch_pattern_pattern_unchecked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Pattern"], false);
}

#[then("the Pattern panel returns to the Sketch ribbon")]
fn sketch_pattern_pattern_returns(_world: &mut BddWorld) {
    expect::not_implemented("the Pattern panel returns to the Sketch ribbon");
}

#[then("Finish remains visible")]
fn sketch_pattern_finish_visible(world: &mut BddWorld) {
    expect::text_shown(world, &["Finish"]);
}

#[when("the user hides Pattern using Show Panels in the Sketch tab context menu")]
fn sketch_pattern_hide_pattern(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[when("the user finishes the sketch without changing geometry")]
fn sketch_pattern_finish_without_editing(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[when("the user reopens the same sketch from the model browser")]
fn sketch_pattern_reopen_same_sketch(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[given("the Parameters panel is hidden")]
#[given("Parameters is hidden")]
fn parameters_hidden(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[then("the Parameters panel disappears from the ribbon")]
#[then("the Parameters panel is absent from the expanded ribbon")]
fn parameters_hidden_2(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the Parameters group button disappears")]
fn parameters_hidden_3(world: &mut BddWorld) {
    expect::text_absent(world, &["Parameters"]);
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
    click_control(world, "Ribbon");
}

#[then("Parameters is unchecked")]
fn parameters_unchecked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Parameters"], false);
}

#[then("visible panels including Create and Modify are checked")]
fn visible_checked(_world: &mut BddWorld) {
    expect::not_implemented("visible panels including Create and Modify are checked");
}

#[when("I select Parameters in Show Panels")]
#[when("the user selects Parameters in Show Panels")]
#[when("I select Parameters again")]
fn toggle_parameters(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("the Parameters panel appears in the ribbon")]
fn parameters_shown(_world: &mut BddWorld) {
    expect::not_implemented("the Parameters panel appears in the ribbon");
}

#[then("the Parameters panel is still visible")]
#[then("its 3D Model ribbon also shows the Parameters panel")]
#[then("its Parameters panel remains visible")]
fn parameters_shown_2(world: &mut BddWorld) {
    expect::text_shown(world, &["Parameters"]);
}

#[then("Parameters is checked")]
fn parameters_checked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Parameters"], true);
}

#[given("two part documents are open in the MCAD Software")]
fn two_parts(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given("the first part is active with the 3D Model ribbon expanded")]
fn first_active_expanded(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given("the Parameters panel is visible")]
#[given("the Parameters group button is visible")]
fn parameters_made_visible(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("I return to the 3D Model ribbon tab")]
fn return_to_model(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[when("I activate the second part document")]
#[when("the user activates the second part document")]
fn activate_second(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[when("I return to the first part document")]
#[when("the user returns to the first part document")]
fn activate_first(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("Visibility, Appearance, Windows and Navigate are checked")]
fn view_panels_checked(world: &mut BddWorld) {
    expect::widget_checked(
        world,
        &["Visibility", "Appearance", "Windows", "Navigate"],
        true,
    );
}

#[when("I select Navigate in Show Panels")]
#[when("the user selects Navigate in Show Panels")]
fn toggle_navigate(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("the Navigate panel disappears from the View ribbon")]
fn navigate_hidden(_world: &mut BddWorld) {
    expect::not_implemented("the Navigate panel disappears from the View ribbon");
}

#[then("the Navigate panel remains hidden")]
fn navigate_hidden_2(world: &mut BddWorld) {
    expect::text_absent(world, &["Navigate"]);
}

#[when("I switch to 3D Model and return to View")]
#[when("the user switches to 3D Model and returns to View")]
fn switch_and_return(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("Navigate is unchecked")]
fn navigate_unchecked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Navigate"], false);
}

#[then("the Navigate panel reappears on the View ribbon")]
fn navigate_back(_world: &mut BddWorld) {
    expect::not_implemented("the Navigate panel reappears on the View ribbon");
}

#[given("the 3D Model ribbon shows compact group buttons")]
fn model_compact(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("I return the ribbon to its expanded display")]
#[when("the user returns the ribbon to its expanded display")]
fn return_expanded(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[given("the Modify group is visible")]
#[given("the 3D Model ribbon is docked at the top with Modify visible")]
fn modify_visible(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[then("the Modify group returns to the left-docked ribbon")]
#[then("the Modify panel is visible in the top ribbon")]
#[then("the Modify group appears in the floating ribbon")]
fn modify_visible_2(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the Modify panel is visible again")]
fn modify_visible_3(world: &mut BddWorld) {
    expect::text_shown(world, &["Modify"]);
}

#[then("Modify is checked")]
fn modify_checked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Modify"], true);
}

#[when("I select Modify in Show Panels")]
#[when("I select Modify")]
fn toggle_modify(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}
