// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `appearance_03` (#4307).

use crate::{
    steps::shell::helpers::{step_check, step_op},
    world::BddWorld,
};
use cucumber::{given, then, when};
#[when("the user opens the Tools tab context menu")]
fn tools_tab_menu(world: &mut BddWorld) {
    step_op(world, "ribbon_appearance", "tools_tab_menu");
}
#[then("Show Panel Titles is unchecked")]
fn titles_unchecked(world: &mut BddWorld) {
    step_check(world, "ribbon_appearance", "titles_unchecked");
}
#[then("Show Panel Titles is unchecked and Tools remains selected")]
fn tools_active_titles_unchecked(world: &mut BddWorld) {
    step_check(world, "ribbon_appearance", "tools_active_titles_unchecked");
}
#[then("the menu closes and the Tools panel titles are visible")]
fn menu_closed_tools_titles_visible(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_appearance",
        "menu_closed_tools_titles_visible",
    );
}
#[then("Tools remains selected")]
fn tools_remains_selected(world: &mut BddWorld) {
    step_check(world, "ribbon_appearance", "tools_remains_selected");
}
#[when("the user selects Show Panel Titles from that menu")]
fn show_titles(world: &mut BddWorld) {
    step_op(world, "ribbon_appearance", "show_titles");
}
#[then("the Tools panel titles appear")]
fn tools_titles_visible(world: &mut BddWorld) {
    step_check(world, "ribbon_appearance", "tools_titles_visible");
}
#[when("the user returns to 3D Model")]
fn return_to_model(world: &mut BddWorld) {
    step_op(world, "ribbon_appearance", "return_to_model");
}
#[then("the 3D Model panel titles are visible")]
fn model_titles_visible(world: &mut BddWorld) {
    step_check(world, "ribbon_appearance", "model_titles_visible");
}
#[given("the full Tools ribbon uses the Normal appearance")]
fn tools_normal_appearance(world: &mut BddWorld) {
    step_op(world, "ribbon_appearance", "tools_normal_appearance");
}
#[when("the user right-clicks the Options panel title and opens \"Ribbon Appearance\"")]
fn open_tools_appearance(world: &mut BddWorld) {
    step_op(world, "ribbon_appearance", "open_tools_appearance");
}
#[then("the appearance submenu closes and the panel context menu remains open")]
fn appearance_closes_context_remains(world: &mut BddWorld) {
    step_check(
        world,
        "ribbon_appearance",
        "appearance_closes_context_remains",
    );
}
#[then("the panel context menu closes")]
fn panel_context_closes(world: &mut BddWorld) {
    step_check(world, "ribbon_appearance", "panel_context_closes");
}
#[then("the Tools ribbon remains in the Normal appearance")]
fn tools_still_normal(world: &mut BddWorld) {
    step_check(world, "ribbon_appearance", "tools_still_normal");
}
#[given("Team Web, Tutorials, and User Commands are enabled in Show Panels")]
fn enable_captured_panels(world: &mut BddWorld) {
    step_op(world, "ribbon_appearance", "enable_captured_panels");
}
#[given("Team Web is disabled while Tutorials and User Commands are enabled in Show Panels")]
fn setup_reset_panels(world: &mut BddWorld) {
    step_op(world, "ribbon_appearance", "setup_reset_panels");
}
#[then("Team Web, Tutorials, and User Commands are checked in the captured panel state")]
fn captured_panels_checked(world: &mut BddWorld) {
    step_check(world, "ribbon_appearance", "captured_panels_checked");
}
#[then("Normal is marked as selected")]
#[then("Normal is still marked as selected")]
fn normal_checked(world: &mut BddWorld) {
    step_check(world, "ribbon_appearance", "normal_checked");
}
#[when("the user opens Show Panels from the same context menu")]
fn open_panel_list(world: &mut BddWorld) {
    step_op(world, "ribbon_appearance", "open_panel_list");
}
#[then("the appearance submenu closes")]
fn appearance_closed(world: &mut BddWorld) {
    step_check(world, "ribbon_appearance", "appearance_closed");
}
#[then(
    "the Show Panels submenu lists Measure, Material and Appearance, Options, Clipboard, Find, Team Web, Tutorials, and User Commands with visibility checks"
)]
fn tools_panel_choices(world: &mut BddWorld) {
    step_check(world, "ribbon_appearance", "tools_panel_choices");
}
#[then("the panel context menu remains open")]
fn parent_menu_open(world: &mut BddWorld) {
    step_check(world, "ribbon_appearance", "parent_menu_open");
}
#[then("the Tools ribbon remains visible")]
fn tools_visible(world: &mut BddWorld) {
    step_check(world, "ribbon_appearance", "tools_visible");
}
