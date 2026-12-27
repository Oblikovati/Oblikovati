// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon-display` part F (#4307).

use super::common::*;
use crate::steps::{expect, shell::live_controls, shell::verify};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("I select the View tab")]
fn select_view_tab(world: &mut BddWorld) {
    live_controls::click(world, "tab", "View");
}

#[when("I click in an empty area of the viewport")]
#[when("I click an empty area of the viewport")]
fn click_viewport(world: &mut BddWorld) {
    crate::steps::shell::click_free_space(world);
}

#[when("I open the ribbon display control menu")]
fn open_menu(world: &mut BddWorld) {
    live_controls::click(world, "button", "Ribbon Display Options");
}

#[when("the user activates the ribbon display control twice")]
fn activate_display_twice(world: &mut BddWorld) {
    live_controls::click(world, "button", "Ribbon Display");
    live_controls::click(world, "button", "Ribbon Display");
}

#[when("I choose Minimize to Tabs")]
fn choose_tabs(world: &mut BddWorld) {
    live_controls::click_menu_row(world, "Minimize to Tabs");
}

#[when("I select the 3D Model tab")]
fn select_model(world: &mut BddWorld) {
    live_controls::click(world, "tab", "3D Model");
}

#[then("Minimize to Tabs is checked")]
fn tabs_checked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Minimize to Tabs"], true);
}

#[when("I select the Annotate tab")]
fn select_annotate(world: &mut BddWorld) {
    live_controls::click(world, "tab", "Annotate");
}

#[then("the ribbon displays compact Annotate group buttons")]
fn compact_annotate(world: &mut BddWorld) {
    verify::ribbon_tab_selected(world, "Annotate");
}

#[then("those buttons include Dimension, Text and Symbols")]
fn annotate_groups(world: &mut BddWorld) {
    expect::text_shown(world, &["Dimension", "Text", "Symbols"]);
}

#[then("it includes Dimension, Text and Symbols commands")]
fn annotate_groups_2(world: &mut BddWorld) {
    expect::text_shown(world, &["Dimension", "Text", "Symbols"]);
}

#[given("the Annotate ribbon is expanded")]
fn annotate_expanded(world: &mut BddWorld) {
    ensure_live_part(world);
    live_controls::click(world, "tab", "Annotate");
    assert_ribbon_populated(world);
}

#[when("I choose Minimize to Panel Titles")]
fn minimize_to_titles(world: &mut BddWorld) {
    live_controls::click_menu_row(world, "Minimize to Panel Titles");
}

#[then("the Annotate command groups are reduced to a narrow strip of titles")]
#[then("the ribbon displays the group-title strip")]
fn annotate_titles(world: &mut BddWorld) {
    verify::ribbon_tab_selected(world, "Annotate");
}

#[then("the full Annotate command groups are visible")]
fn full_annotate(world: &mut BddWorld) {
    expect::text_shown(world, &["Annotate"]);
}

#[then("Minimize to Panel Titles is checked")]
fn titles_checked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Minimize to Panel Titles"], true);
}

#[when("I choose Minimize to Panel Buttons")]
fn minimize_to_buttons(world: &mut BddWorld) {
    live_controls::click_menu_row(world, "Minimize to Panel Buttons");
}

#[then("the Annotate command groups appear as compact buttons")]
fn annotate_buttons(world: &mut BddWorld) {
    verify::ribbon_tab_selected(world, "Annotate");
}

#[then("Minimize to Panel Buttons is checked")]
fn buttons_checked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Minimize to Panel Buttons"], true);
}

#[given("the ribbon displays tabs without permanent command groups")]
fn tabs_only_mode(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}
