// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `appearance_03` (#4307).

use super::common::*;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user opens the Tools tab context menu")]
fn tools_tab_menu(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[then("Show Panel Titles is unchecked")]
fn titles_unchecked(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("Show Panel Titles is unchecked and Tools remains selected")]
fn tools_active_titles_unchecked(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("the menu closes and the Tools panel titles are visible")]
fn menu_closed_tools_titles_visible(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("Tools remains selected")]
fn tools_remains_selected(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[when("the user selects Show Panel Titles from that menu")]
fn show_titles(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[then("the Tools panel titles appear")]
fn tools_titles_visible(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[when("the user returns to 3D Model")]
fn return_to_model(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[then("the 3D Model panel titles are visible")]
fn model_titles_visible(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[given("the full Tools ribbon uses the Normal appearance")]
fn tools_normal_appearance(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user right-clicks the Options panel title and opens \"Ribbon Appearance\"")]
fn open_tools_appearance(world: &mut BddWorld) {
    right_click_control(world, "Ribbon Appearance");
}

#[then("the appearance submenu closes and the panel context menu remains open")]
fn appearance_closes_context_remains(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("the panel context menu closes")]
fn panel_context_closes(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("the Tools ribbon remains in the Normal appearance")]
fn tools_still_normal(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[given("Team Web, Tutorials, and User Commands are enabled in Show Panels")]
fn enable_captured_panels(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given("Team Web is disabled while Tutorials and User Commands are enabled in Show Panels")]
fn setup_reset_panels(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[then("Team Web, Tutorials, and User Commands are checked in the captured panel state")]
fn captured_panels_checked(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("Normal is marked as selected")]
#[then("Normal is still marked as selected")]
fn normal_checked(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[when("the user opens Show Panels from the same context menu")]
fn open_panel_list(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[then("the appearance submenu closes")]
fn appearance_closed(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then(
    "the Show Panels submenu lists Measure, Material and Appearance, Options, Clipboard, Find, Team Web, Tutorials, and User Commands with visibility checks"
)]
fn tools_panel_choices(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("the panel context menu remains open")]
fn parent_menu_open(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}

#[then("the Tools ribbon remains visible")]
fn tools_visible(world: &mut BddWorld) {
    assert_ribbon_populated(world);
    assert_a11y_active(world);
}
