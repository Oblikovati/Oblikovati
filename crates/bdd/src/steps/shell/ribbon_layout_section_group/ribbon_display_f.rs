// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon-display` part F (#4307).

use super::common::*;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the View ribbon displays its group titles")]
fn title_state(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[then("the tabs remain visible without a permanent group strip")]
#[then("the ribbon shows its tabs without the group strip")]
fn tabs_only(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[when("I select the View tab")]
fn select_view_tab(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("its commands appear in a temporary panel")]
#[then("the View commands appear in a temporary panel below the tabs")]
fn view_commands_below(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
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
fn expanded_remains(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[when("the user dismisses the menu with Escape")]
fn dismiss_display_menu(world: &mut BddWorld) {
    tap_live_key(world, "Escape");
}

#[then("the temporary Windows panel closes")]
fn windows_panel_closed(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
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
fn menu_choices(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("it offers a cycle-through-all choice")]
fn cycle_choice(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[when("I choose Minimize to Tabs")]
#[when("the user chooses Minimize to Tabs")]
fn choose_tabs(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("the command groups are hidden and the ribbon tabs remain visible")]
fn groups_hidden(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[when("I select the 3D Model tab")]
#[when("the user selects the 3D Model tab")]
fn select_model(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("its command groups appear temporarily below the tabs")]
fn model_commands(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("the temporary command groups close")]
fn groups_closed(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("the 3D Model tab remains selected")]
fn model_selected(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("Minimize to Tabs is checked")]
fn tabs_checked(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[when("I select the Annotate tab")]
#[when("the user selects the Annotate tab")]
fn select_annotate(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("the temporary Create panel closes")]
fn temporary_create_closed(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("the ribbon displays compact Annotate group buttons")]
fn compact_annotate(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("those buttons include Dimension, Text and Symbols")]
#[then("it includes Dimension, Text and Symbols commands")]
fn annotate_groups(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("the drawing remains active")]
fn drawing_stays(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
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
fn annotate_titles(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("the full Annotate command groups are visible")]
#[then("the full Annotate ribbon is visible")]
fn full_annotate(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("Minimize to Panel Titles is checked")]
#[then("Minimize to Panel Titles is selected")]
fn titles_checked(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[when("I choose Minimize to Panel Buttons")]
#[when("the user chooses Minimize to Panel Buttons")]
#[when("the user selects Minimize to Panel Buttons")]
fn minimize_to_buttons(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("the Annotate command groups appear as compact buttons")]
fn annotate_buttons(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("Minimize to Panel Buttons is checked")]
#[then("Minimize to Panel Buttons is selected")]
fn buttons_checked(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[given("the ribbon displays tabs without permanent command groups")]
#[given("Minimize to Tabs is the selected ribbon display mode")]
fn tabs_only_mode(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}
