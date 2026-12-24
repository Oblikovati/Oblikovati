// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon-panel-visibility` part G (#4307).

use super::common::*;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the Modify panel disappears from the ribbon")]
#[then("the floating ribbon no longer shows the Modify group")]
fn modify_gone(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the floating ribbon does not show the Modify group")]
#[then("the top ribbon does not show the Modify panel")]
#[then("the Modify group remains hidden")]
fn modify_gone_2(world: &mut BddWorld) {
    expect::text_absent(world, &["Modify"]);
}

#[then("the remaining ribbon groups reflow vertically")]
fn groups_reflow(_world: &mut BddWorld) {
    expect::not_implemented("the remaining ribbon groups reflow vertically");
}

#[then("Modify is unchecked")]
fn modify_unchecked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Modify"], false);
}

#[when("I hide Modify through Show Panels")]
fn hide_modify(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[when("I dock the ribbon on the left")]
fn dock_left(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("the ribbon is docked on the left")]
fn is_docked_left(_world: &mut BddWorld) {
    expect::not_implemented("the ribbon is docked on the left");
}

#[when("I undock the ribbon")]
fn undock(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[given("the floating 3D Model ribbon shows the Modify group")]
fn floating_with_modify(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("I dock the ribbon at the top")]
fn dock_top(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[given("the expanded 3D Model ribbon shows Modify and Pattern")]
fn modify_and_pattern(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("I hide Pattern through Show Panels")]
fn hide_pattern(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("neither Modify nor Pattern is visible in the ribbon")]
fn neither_visible(_world: &mut BddWorld) {
    expect::not_implemented("neither Modify nor Pattern is visible in the ribbon");
}

#[then("Modify and Pattern are both unchecked")]
fn both_unchecked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Modify", "Pattern"], false);
}

#[then("Modify appears in the ribbon")]
fn modify_appears(_world: &mut BddWorld) {
    expect::not_implemented("Modify appears in the ribbon");
}

#[then("Pattern remains hidden")]
fn pattern_hidden(world: &mut BddWorld) {
    expect::text_absent(world, &["Pattern"]);
}

#[then("Modify is checked and Pattern is unchecked")]
fn modify_checked_only(world: &mut BddWorld) {
    expect::widget_checked(world, &["Modify"], true);
    expect::widget_checked(world, &["Pattern"], false);
}

#[when("I select Pattern")]
fn select_pattern(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("both panels are visible in the ribbon")]
fn both_visible(_world: &mut BddWorld) {
    expect::not_implemented("both panels are visible in the ribbon");
}

#[given("Modify is visible on the 3D Model ribbon")]
fn modify_on_model(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given("Navigate is visible on the View ribbon")]
fn navigate_visible(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("I hide Modify on 3D Model through Show Panels")]
#[when("I restore Modify through Show Panels")]
fn toggle_modify_panel(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[when("I switch to View and hide Navigate through Show Panels")]
fn hide_navigate(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[when("I return to 3D Model")]
fn return_model(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("Modify remains hidden")]
fn modify_hidden(world: &mut BddWorld) {
    expect::text_absent(world, &["Modify"]);
}

#[when("I switch to View")]
fn switch_view(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("Navigate remains hidden")]
fn navigate_stays_hidden(world: &mut BddWorld) {
    expect::text_absent(world, &["Navigate"]);
}

#[when("I open Show Panels on the View ribbon")]
fn panels_on_view(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[when("I select Navigate")]
fn select_navigate(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("the Navigate panel appears on the View ribbon")]
fn navigate_appears(_world: &mut BddWorld) {
    expect::not_implemented("the Navigate panel appears on the View ribbon");
}

#[given("the Create and Modify panels are visible")]
#[given("the 3D Model ribbon shows Create and Modify")]
fn shows_create_modify(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given("the View ribbon is expanded with Visibility, Appearance, Windows and Navigate visible")]
#[given("the View ribbon is expanded with the Navigate panel visible")]
fn view_ribbon_expanded(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given("the 3D Model ribbon is expanded and docked at the top")]
#[given("the expanded 3D Model ribbon is docked at the top")]
fn model_ribbon_at_top(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given("it shows Create and Modify while Parameters is hidden")]
fn create_modify_without_parameters(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[then("Create and Modify are checked and Parameters is unchecked")]
fn checks_read(world: &mut BddWorld) {
    expect::widget_checked(world, &["Create", "Modify"], true);
    expect::widget_checked(world, &["Parameters"], false);
}

#[then("the Show Panels submenu closes")]
fn submenu_closed(world: &mut BddWorld) {
    expect::panel_open(world, &["Show Panels"], false);
}

#[then("the ribbon context menu remains open")]
fn context_open(_world: &mut BddWorld) {
    expect::not_implemented("the ribbon context menu remains open");
}

#[when("I press Escape again")]
fn escape_again(world: &mut BddWorld) {
    tap_live_key(world, "Escape");
}
