// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon-display` part F (#4307).

use crate::{
    steps::shell::helpers::{step_check, step_op},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the View ribbon displays its group titles")]
fn title_state(world: &mut BddWorld) {
    step_op(world, "ribbon_display", "title_state");
}

#[then("the tabs remain visible without a permanent group strip")]
#[then("the ribbon shows its tabs without the group strip")]
fn tabs_only(world: &mut BddWorld) {
    step_check(world, "ribbon_display", "tabs_only");
}

#[when("I select the View tab")]
fn select_view_tab(world: &mut BddWorld) {
    step_op(world, "ribbon_display", "select_view_tab");
}

#[then("its commands appear in a temporary panel")]
#[then("the View commands appear in a temporary panel below the tabs")]
fn view_commands_below(world: &mut BddWorld) {
    step_check(world, "ribbon_display", "view_commands_below");
}

#[when("I click in an empty area of the viewport")]
#[when("the user clicks in an empty area of the viewport")]
#[when("I click an empty area of the viewport")]
fn click_viewport(world: &mut BddWorld) {
    step_op(world, "ribbon_display", "click_viewport");
}

#[then("the expanded View ribbon remains visible")]
#[then("the expanded View ribbon is restored")]
#[then("the full View ribbon remains visible")]
#[then("the full View ribbon is restored")]
fn expanded_remains(world: &mut BddWorld) {
    step_check(world, "ribbon_display", "expanded_remains");
}

#[when("the user dismisses the menu with Escape")]
fn dismiss_display_menu(world: &mut BddWorld) {
    step_op(world, "ribbon_display", "dismiss_display_menu");
}

#[then("the temporary Windows panel closes")]
fn windows_panel_closed(world: &mut BddWorld) {
    step_check(world, "ribbon_display", "windows_panel_closed");
}

#[when("I open the ribbon display control menu")]
#[when("the user opens the ribbon display control menu")]
#[when("the user opens the ribbon display menu")]
#[when("the user opens the ribbon display menu again")]
fn open_menu(world: &mut BddWorld) {
    step_op(world, "ribbon_display", "open_menu");
}

#[when("the user chooses Minimize to Panel Buttons from the ribbon display menu")]
fn choose_panel_buttons_from_menu(world: &mut BddWorld) {
    step_op(world, "ribbon_display", "choose_panel_buttons_from_menu");
}

#[when("the user activates the ribbon display control twice")]
fn activate_display_twice(world: &mut BddWorld) {
    step_op(world, "ribbon_display", "activate_display_twice");
}

#[then("the menu offers minimization to tabs, panel titles and panel buttons")]
fn menu_choices(world: &mut BddWorld) {
    step_check(world, "ribbon_display", "menu_choices");
}

#[then("it offers a cycle-through-all choice")]
fn cycle_choice(world: &mut BddWorld) {
    step_check(world, "ribbon_display", "cycle_choice");
}

#[when("I choose Minimize to Tabs")]
#[when("the user chooses Minimize to Tabs")]
fn choose_tabs(world: &mut BddWorld) {
    step_op(world, "ribbon_display", "choose_tabs");
}

#[then("the command groups are hidden and the ribbon tabs remain visible")]
fn groups_hidden(world: &mut BddWorld) {
    step_check(world, "ribbon_display", "groups_hidden");
}

#[when("I select the 3D Model tab")]
#[when("the user selects the 3D Model tab")]
fn select_model(world: &mut BddWorld) {
    step_op(world, "ribbon_display", "select_model");
}

#[then("its command groups appear temporarily below the tabs")]
fn model_commands(world: &mut BddWorld) {
    step_check(world, "ribbon_display", "model_commands");
}

#[then("the temporary command groups close")]
fn groups_closed(world: &mut BddWorld) {
    step_check(world, "ribbon_display", "groups_closed");
}

#[then("the 3D Model tab remains selected")]
fn model_selected(world: &mut BddWorld) {
    step_check(world, "ribbon_display", "model_selected");
}

#[then("Minimize to Tabs is checked")]
fn tabs_checked(world: &mut BddWorld) {
    step_check(world, "ribbon_display", "tabs_checked");
}

#[when("I select the Annotate tab")]
#[when("the user selects the Annotate tab")]
fn select_annotate(world: &mut BddWorld) {
    step_op(world, "ribbon_display", "select_annotate");
}

#[then("the temporary Create panel closes")]
fn temporary_create_closed(world: &mut BddWorld) {
    step_check(world, "ribbon_display", "temporary_create_closed");
}

#[then("the ribbon displays compact Annotate group buttons")]
fn compact_annotate(world: &mut BddWorld) {
    step_check(world, "ribbon_display", "compact_annotate");
}

#[then("those buttons include Dimension, Text and Symbols")]
#[then("it includes Dimension, Text and Symbols commands")]
fn annotate_groups(world: &mut BddWorld) {
    step_check(world, "ribbon_display", "annotate_groups");
}

#[then("the drawing remains active")]
fn drawing_stays(world: &mut BddWorld) {
    step_check(world, "ribbon_display", "drawing_stays");
}

#[given("the Annotate ribbon is expanded")]
fn annotate_expanded(world: &mut BddWorld) {
    step_op(world, "ribbon_display", "annotate_expanded");
}

#[when("I choose Minimize to Panel Titles")]
#[when("the user chooses Minimize to Panel Titles")]
#[when("the user selects Minimize to Panel Titles")]
fn minimize_to_titles(world: &mut BddWorld) {
    step_op(world, "ribbon_display", "minimize_to_titles");
}

#[then("the Annotate command groups are reduced to a narrow strip of titles")]
#[then("the ribbon displays the group-title strip")]
fn annotate_titles(world: &mut BddWorld) {
    step_check(world, "ribbon_display", "annotate_titles");
}

#[then("the full Annotate command groups are visible")]
#[then("the full Annotate ribbon is visible")]
fn full_annotate(world: &mut BddWorld) {
    step_check(world, "ribbon_display", "full_annotate");
}

#[then("Minimize to Panel Titles is checked")]
#[then("Minimize to Panel Titles is selected")]
fn titles_checked(world: &mut BddWorld) {
    step_check(world, "ribbon_display", "titles_checked");
}

#[when("I choose Minimize to Panel Buttons")]
#[when("the user chooses Minimize to Panel Buttons")]
#[when("the user selects Minimize to Panel Buttons")]
fn minimize_to_buttons(world: &mut BddWorld) {
    step_op(world, "ribbon_display", "minimize_to_buttons");
}

#[then("the Annotate command groups appear as compact buttons")]
fn annotate_buttons(world: &mut BddWorld) {
    step_check(world, "ribbon_display", "annotate_buttons");
}

#[then("Minimize to Panel Buttons is checked")]
#[then("Minimize to Panel Buttons is selected")]
fn buttons_checked(world: &mut BddWorld) {
    step_check(world, "ribbon_display", "buttons_checked");
}

#[given("the ribbon displays tabs without permanent command groups")]
#[given("Minimize to Tabs is the selected ribbon display mode")]
fn tabs_only_mode(world: &mut BddWorld) {
    step_op(world, "ribbon_display", "tabs_only_mode");
}
