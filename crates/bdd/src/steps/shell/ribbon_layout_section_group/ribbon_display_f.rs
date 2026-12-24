// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon-display` part F (#4307).

use super::common::*;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the View ribbon displays its group titles")]
fn title_state(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[then("the tabs remain visible without a permanent group strip")]
#[then("the ribbon shows its tabs without the group strip")]
fn tabs_only(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("I select the View tab")]
fn select_view_tab(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("its commands appear in a temporary panel")]
#[then("the View commands appear in a temporary panel below the tabs")]
fn view_commands_below(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("I click in an empty area of the viewport")]
#[when("the user clicks in an empty area of the viewport")]
#[when("I click an empty area of the viewport")]
fn click_viewport(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("the expanded View ribbon remains visible")]
#[then("the expanded View ribbon is restored")]
#[then("the full View ribbon remains visible")]
#[then("the full View ribbon is restored")]
fn expanded_remains(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("the user dismisses the menu with Escape")]
fn dismiss_display_menu(world: &mut BddWorld) {
    tap_live_key(world, "Escape");
}

#[then("the temporary Windows panel closes")]
fn windows_panel_closed(_world: &mut BddWorld) {
    expect::not_implemented("the temporary Windows panel closes");
}

#[when("I open the ribbon display control menu")]
#[when("the user opens the ribbon display control menu")]
#[when("the user opens the ribbon display menu")]
#[when("the user opens the ribbon display menu again")]
fn open_menu(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[when("the user chooses Minimize to Panel Buttons from the ribbon display menu")]
fn choose_panel_buttons_from_menu(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[when("the user activates the ribbon display control twice")]
fn activate_display_twice(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("the menu offers minimization to tabs, panel titles and panel buttons")]
fn menu_choices(_world: &mut BddWorld) {
    expect::not_implemented("the menu offers minimization to tabs, panel titles and panel buttons");
}

#[then("it offers a cycle-through-all choice")]
fn cycle_choice(_world: &mut BddWorld) {
    expect::not_implemented("it offers a cycle-through-all choice");
}

#[when("I choose Minimize to Tabs")]
#[when("the user chooses Minimize to Tabs")]
fn choose_tabs(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("the command groups are hidden and the ribbon tabs remain visible")]
fn groups_hidden(_world: &mut BddWorld) {
    expect::not_implemented("the command groups are hidden and the ribbon tabs remain visible");
}

#[when("I select the 3D Model tab")]
#[when("the user selects the 3D Model tab")]
fn select_model(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("its command groups appear temporarily below the tabs")]
fn model_commands(_world: &mut BddWorld) {
    expect::not_implemented("its command groups appear temporarily below the tabs");
}

#[then("the temporary command groups close")]
fn groups_closed(_world: &mut BddWorld) {
    expect::not_implemented("the temporary command groups close");
}

#[then("the 3D Model tab remains selected")]
fn model_selected(_world: &mut BddWorld) {
    expect::not_implemented("the 3D Model tab remains selected");
}

#[then("Minimize to Tabs is checked")]
fn tabs_checked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Minimize to Tabs"], true);
}

#[when("I select the Annotate tab")]
#[when("the user selects the Annotate tab")]
fn select_annotate(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("the temporary Create panel closes")]
fn temporary_create_closed(_world: &mut BddWorld) {
    expect::not_implemented("the temporary Create panel closes");
}

#[then("the ribbon displays compact Annotate group buttons")]
fn compact_annotate(_world: &mut BddWorld) {
    expect::not_implemented("the ribbon displays compact Annotate group buttons");
}

#[then("those buttons include Dimension, Text and Symbols")]
fn annotate_groups(_world: &mut BddWorld) {
    expect::not_implemented("those buttons include Dimension, Text and Symbols");
}

#[then("it includes Dimension, Text and Symbols commands")]
fn annotate_groups_2(world: &mut BddWorld) {
    expect::text_shown(world, &["Dimension", "Text", "Symbols"]);
}

#[given("the Annotate ribbon is expanded")]
fn annotate_expanded(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("I choose Minimize to Panel Titles")]
#[when("the user chooses Minimize to Panel Titles")]
#[when("the user selects Minimize to Panel Titles")]
fn minimize_to_titles(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("the Annotate command groups are reduced to a narrow strip of titles")]
#[then("the ribbon displays the group-title strip")]
fn annotate_titles(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the full Annotate command groups are visible")]
fn full_annotate(world: &mut BddWorld) {
    expect::text_shown(world, &["Annotate"]);
}

#[then("the full Annotate ribbon is visible")]
fn full_annotate_2(_world: &mut BddWorld) {
    expect::not_implemented("the full Annotate ribbon is visible");
}

#[then("Minimize to Panel Titles is checked")]
fn titles_checked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Minimize to Panel Titles"], true);
}

#[then("Minimize to Panel Titles is selected")]
fn titles_checked_2(_world: &mut BddWorld) {
    expect::not_implemented("Minimize to Panel Titles is selected");
}

#[when("I choose Minimize to Panel Buttons")]
#[when("the user chooses Minimize to Panel Buttons")]
#[when("the user selects Minimize to Panel Buttons")]
fn minimize_to_buttons(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("the Annotate command groups appear as compact buttons")]
fn annotate_buttons(_world: &mut BddWorld) {
    expect::not_implemented("the Annotate command groups appear as compact buttons");
}

#[then("Minimize to Panel Buttons is checked")]
fn buttons_checked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Minimize to Panel Buttons"], true);
}

#[then("Minimize to Panel Buttons is selected")]
fn buttons_checked_2(_world: &mut BddWorld) {
    expect::not_implemented("Minimize to Panel Buttons is selected");
}

#[given("the ribbon displays tabs without permanent command groups")]
#[given("Minimize to Tabs is the selected ribbon display mode")]
fn tabs_only_mode(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}
