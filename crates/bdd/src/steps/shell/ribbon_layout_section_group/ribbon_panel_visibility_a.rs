// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon-panel-visibility` part A (#4307).

use super::common::*;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("Modify is visible while Parameters is hidden")]
fn context_visibility_default_model_panels(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[then("Modify remains visible")]
fn context_visibility_modify_still_visible(world: &mut BddWorld) {
    expect::text_shown(world, &["Modify"]);
}

#[when("the user opens the ribbon context menu and expand Show Panels")]
#[when("the user reopens Show Panels from the ribbon context menu")]
#[when("the user opens Show Panels on the left-docked ribbon")]
#[when("the user opens Show Panels on the floating ribbon")]
#[when("the user opens Show Panels on the top ribbon")]
fn context_visibility_show_context_panels(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[when("the user hides Modify through Show Panels")]
fn context_visibility_hide_modify_in_context(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[when("the user docks the ribbon on the left")]
#[when("the user docks the floating ribbon at the left")]
fn context_visibility_dock_ribbon_left(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[when("the user selects Modify in Show Panels")]
fn context_visibility_select_modify_with_reflow(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("the remaining ribbon groups return to their earlier positions")]
fn context_visibility_groups_return_to_their_positions(_world: &mut BddWorld) {
    expect::not_implemented("the remaining ribbon groups return to their earlier positions");
}

#[then(
    "the context menu offers Ribbon Appearance, Show Panels, Customize User Commands, Undock Ribbon and Docking Positions"
)]
fn context_visibility_panel_context_commands(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &[
            "Ribbon Appearance",
            "Show Panels",
            "Customize User Commands",
            "Undock Ribbon",
            "Docking Positions",
        ],
    );
}

#[given("the Create and Modify panels are visible, with Create before Modify")]
fn expansion_reflow_create_before_modify(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user opens the panel selector and clears Create")]
fn expansion_reflow_hide_create(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("Create is unchecked and its panel is hidden")]
fn expansion_reflow_create_hidden(_world: &mut BddWorld) {
    expect::not_implemented("Create is unchecked and its panel is hidden");
}

#[then("the Modify panel shifts left while its additional commands remain open")]
fn expansion_reflow_modify_shifts_left(_world: &mut BddWorld) {
    expect::not_implemented(
        "the Modify panel shifts left while its additional commands remain open",
    );
}

#[when("the user selects Create in the panel selector")]
fn expansion_reflow_show_create(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("Create is checked and returns before Modify")]
fn expansion_reflow_create_restored(_world: &mut BddWorld) {
    expect::not_implemented("Create is checked and returns before Modify");
}

#[then("the Modify panel and its open additional commands return to their earlier position")]
#[then("Modify and its open additional command area return to their earlier position")]
fn expansion_reflow_modify_positions_restored(
    _world: &mut BddWorld,
    step: &cucumber::gherkin::Step,
) {
    expect::not_implemented(&step.value);
}

#[given("Primitives is hidden and Create and Modify are visible")]
fn expansion_reflow_primitives_before_create_hidden(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user opens the panel selector and selects Primitives")]
fn expansion_reflow_show_primitives(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[when("the user clears Primitives in the panel selector")]
fn expansion_reflow_hide_primitives(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("Primitives is checked and appears before Create")]
fn expansion_reflow_primitives_precedes_create(_world: &mut BddWorld) {
    expect::not_implemented("Primitives is checked and appears before Create");
}

#[then("Modify and its open additional command area shift to the right")]
fn expansion_reflow_modify_shifts_right(_world: &mut BddWorld) {
    expect::not_implemented("Modify and its open additional command area shift to the right");
}

#[given(
    "`fixtures/cad/docking-visible-solid-current.opd` is open with a visible solid in the MCAD Software"
)]
#[given(
    "`fixtures/cad/docking-visible-solid-current.opd` is open with its solid block in the MCAD Software"
)]
fn face_selector_visible_named_solid(world: &mut BddWorld) {
    open_fixture(world, "fixtures/cad/docking-visible-solid-current.opd");
}

#[given("the full Tools ribbon and its panel selector are open")]
fn face_selector_visible_tools_selector(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user right-clicks a visible solid face outside the selector")]
fn face_selector_right_click_face(world: &mut BddWorld) {
    right_click_control(world, "Ribbon");
}

#[then("no face context menu is visible in the captured state")]
fn face_selector_no_face_context(_world: &mut BddWorld) {
    expect::not_implemented("no face context menu is visible in the captured state");
}

#[then("a small face-selection control appears near the pointer")]
fn face_selector_toolbar_appears_near_pick(_world: &mut BddWorld) {
    expect::not_implemented("a small face-selection control appears near the pointer");
}

#[given("the Modify panel is visible with its additional command area open and unpinned")]
fn hidden_expansion_modify_unpinned(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[then("the selector and the Modify additional commands are visible together")]
fn hidden_expansion_full_expansion_with_selector(_world: &mut BddWorld) {
    expect::not_implemented("the selector and the Modify additional commands are visible together");
}

#[when("the user opens the panel selector and clears Modify")]
fn hidden_expansion_open_selector_and_hide_modify(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[when("the user clears Modify in the panel selector")]
fn hidden_expansion_clear_modify(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("Modify is unchecked and its main panel and additional commands are hidden")]
fn hidden_expansion_unchecked_modify_without_commands(_world: &mut BddWorld) {
    expect::not_implemented(
        "Modify is unchecked and its main panel and additional commands are hidden",
    );
}

#[then("the Modify main panel and additional commands are hidden")]
fn hidden_expansion_no_modify_commands(_world: &mut BddWorld) {
    expect::not_implemented("the Modify main panel and additional commands are hidden");
}

#[then("the Modify panel remains hidden")]
fn hidden_expansion_no_modify_commands_2(world: &mut BddWorld) {
    expect::text_absent(world, &["Modify"]);
}

#[then("a small Modify title strip remains beneath the ribbon")]
#[then("a small Modify title strip with a pin remains visible beneath the ribbon")]
fn hidden_expansion_hidden_title_strip(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("Modify is checked and its main panel and additional commands are visible again")]
fn hidden_expansion_modify_and_expansion_restored(_world: &mut BddWorld) {
    expect::not_implemented(
        "Modify is checked and its main panel and additional commands are visible again",
    );
}

#[when("the user clicks the remaining Modify title strip")]
fn hidden_expansion_dismiss_title(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("the title strip and panel selector close")]
fn hidden_expansion_strip_and_selector_close(_world: &mut BddWorld) {
    expect::not_implemented("the title strip and panel selector close");
}
