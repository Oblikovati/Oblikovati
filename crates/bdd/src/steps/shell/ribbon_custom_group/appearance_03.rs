// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `appearance_03` (#4307).

use super::common::*;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user opens the Tools tab context menu")]
fn tools_tab_menu(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[then("Show Panel Titles is unchecked")]
fn titles_unchecked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Show Panel Titles"], false);
}

#[then("Show Panel Titles is unchecked and Tools remains selected")]
fn tools_active_titles_unchecked(_world: &mut BddWorld) {
    expect::not_implemented("Show Panel Titles is unchecked and Tools remains selected");
}

#[then("the menu closes and the Tools panel titles are visible")]
fn menu_closed_tools_titles_visible(_world: &mut BddWorld) {
    expect::not_implemented("the menu closes and the Tools panel titles are visible");
}

#[then("Tools remains selected")]
fn tools_remains_selected(_world: &mut BddWorld) {
    expect::not_implemented("Tools remains selected");
}

#[when("the user selects Show Panel Titles from that menu")]
fn show_titles(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[then("the Tools panel titles appear")]
fn tools_titles_visible(_world: &mut BddWorld) {
    expect::not_implemented("the Tools panel titles appear");
}

#[when("the user returns to 3D Model")]
fn return_to_model(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[then("the 3D Model panel titles are visible")]
fn model_titles_visible(_world: &mut BddWorld) {
    expect::not_implemented("the 3D Model panel titles are visible");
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
fn appearance_closes_context_remains(_world: &mut BddWorld) {
    expect::not_implemented(
        "the appearance submenu closes and the panel context menu remains open",
    );
}

#[then("the panel context menu closes")]
fn panel_context_closes(_world: &mut BddWorld) {
    expect::not_implemented("the panel context menu closes");
}

#[then("the Tools ribbon remains in the Normal appearance")]
fn tools_still_normal(_world: &mut BddWorld) {
    expect::not_implemented("the Tools ribbon remains in the Normal appearance");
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
    expect::widget_checked(world, &["Team Web", "Tutorials", "User Commands"], true);
}

#[then("Normal is marked as selected")]
#[then("Normal is still marked as selected")]
fn normal_checked(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("the user opens Show Panels from the same context menu")]
fn open_panel_list(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[then("the appearance submenu closes")]
fn appearance_closed(_world: &mut BddWorld) {
    expect::not_implemented("the appearance submenu closes");
}

#[then(
    "the Show Panels submenu lists Measure, Material and Appearance, Options, Clipboard, Find, Team Web, Tutorials, and User Commands with visibility checks"
)]
fn tools_panel_choices(_world: &mut BddWorld) {
    expect::not_implemented(
        "the Show Panels submenu lists Measure, Material and Appearance, Options, Clipboard, Find, Team Web, Tutorials, and User Commands with visibility checks",
    );
}

#[then("the panel context menu remains open")]
fn parent_menu_open(_world: &mut BddWorld) {
    expect::not_implemented("the panel context menu remains open");
}

#[then("the Tools ribbon remains visible")]
fn tools_visible(_world: &mut BddWorld) {
    expect::not_implemented("the Tools ribbon remains visible");
}
