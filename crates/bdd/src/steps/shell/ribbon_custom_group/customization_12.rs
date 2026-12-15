// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `customization_12` (#4307).

use crate::{
    steps::shell::helpers::{step_check, step_op},
    world::BddWorld,
};
use cucumber::{given, then, when};
#[when("the user selects the Part Manage target")]
#[when("the user selects \"Part | Manage\" as the target")]
#[when("the user selects the Part | Manage target")]
#[when("the user selects Part Manage as the target")]
fn select_manage(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "select_manage");
}
#[then("the target command list is empty")]
#[then("the Part Tools target is empty")]
#[then("the Part | Manage target list is empty")]
#[then("the Part | Tools custom target remains empty")]
#[then("the Part | Tools target remains empty")]
#[then("its target list is empty")]
fn empty_target_list(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "empty_target_list");
}
#[given("the Part | Tools custom target is empty")]
fn empty_tools_panel(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "empty_tools_panel");
}
#[when("the user selects the Part Tools target")]
#[when("the user returns to the Part Tools target")]
#[when("the user returns to the Part | Tools target")]
fn select_tools(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "select_tools");
}
#[when("the user adds \"2D Sketches\" to the Part Tools custom panel")]
#[when("the user adds \"2D Sketches\" to the Part | Tools target without applying")]
#[when("the user adds \"2D Sketches\" to Part Tools")]
fn add_sketches_to_tools(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "add_sketches_to_tools");
}
#[when("the user adds \"2D Sketches\" to the Part Manage custom panel")]
fn add_sketches_to_manage(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "add_sketches_to_manage");
}
#[when("the user adds \"3D Annotations\" to its custom panel")]
fn add_annotations(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "add_annotations");
}
#[then("\"2D Sketches\" appears in the Part Tools custom panel list")]
#[then("\"2D Sketches\" appears in the Part Manage custom panel list")]
#[then("\"2D Sketches\" remains in its custom panel list")]
#[then("its staged 2D Sketches command remains present")]
#[then("\"2D Sketches\" is absent from the visible available commands list")]
fn sketches_in_selected_target(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "sketches_in_selected_target");
}
#[then("the Part Tools target still has a pending-change marker")]
#[then("the Part Tools target retains its pending-change marker")]
#[then("the target still shows a pending-change marker")]
fn tools_stays_pending(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "tools_stays_pending");
}
#[then("the customization dialog remains open on the Part Manage target")]
fn stays_on_manage(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "stays_on_manage");
}
#[then("its list contains \"3D Annotations\" without a pending-change marker")]
fn annotations_applied(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "annotations_applied");
}
#[then("its list contains \"2D Sketches\" without a pending-change marker")]
fn sketches_applied(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "sketches_applied");
}
#[then("the Tools ribbon displays a User Commands panel")]
#[then("the User Commands panel appears on the Tools ribbon")]
#[then("the User Commands panel remains visible")]
fn tools_panel_visible(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "tools_panel_visible");
}
#[given("the Part Tools custom panel is initially empty")]
fn tools_panel_starts_empty(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "tools_panel_starts_empty");
}
#[given("the ribbon customization dialog is open")]
fn tools_dialog_open(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "tools_dialog_open");
}
#[when("the user adds \"2D Sketches\" to the custom panel and clicks \"Apply\"")]
fn apply_sketches(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "apply_sketches");
}
#[when("the user adds \"3D Annotations\" to the custom panel and clicks \"Cancel\"")]
fn discard_annotations(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "discard_annotations");
}
#[then("the Part Tools custom panel contains \"2D Sketches\"")]
fn tools_has_sketches(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "tools_has_sketches");
}
#[then("\"3D Annotations\" is available in the source list")]
#[then("3D Annotations is available in the source list")]
fn annotations_available(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "annotations_available");
}
#[given("\"2D Sketches\" is selected in the available commands list")]
fn select_sketches(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "select_sketches");
}
#[when("the user right-clicks \"2D Sketches\" in the available commands list")]
fn secondary_sketches(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "secondary_sketches");
}
#[when("the user right-clicks \"3D Annotations\" in the available commands list")]
fn secondary_annotations(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "secondary_annotations");
}
#[then("\"3D Annotations\" is highlighted instead of \"2D Sketches\"")]
fn only_annotations_selected(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "only_annotations_selected");
}
#[given("\"2D Sketches\" has been staged in the target list")]
#[given("2D Sketches has been staged in the target list")]
#[given("\"2D Sketches\" is staged in the target list")]
#[given("the user has staged \"2D Sketches\" as the only command")]
fn sketches_staged(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "sketches_staged");
}
#[when("the user right-clicks the \"2D Sketches\" name in the target list")]
fn secondary_target_sketches(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "secondary_target_sketches");
}
#[then("the target row is highlighted")]
fn target_row_selected(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "target_row_selected");
}
#[given("the ribbon customization dialog has an empty Part Tools target")]
fn empty_target(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "empty_target");
}
#[given("the command source is All Commands")]
#[then("the command source is \"All Commands\"")]
fn all_commands(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "all_commands");
}
#[when("the user double-clicks 2D Sketches in the source list")]
#[when("the user double-clicks 2D Sketches in the target")]
fn double_click_command(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "double_click_command");
}
#[then("2D Sketches appears in the target and is absent from the visible source list")]
#[then("2D Sketches remains in the target and is absent from the visible View Tab source list")]
fn command_only_in_target(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "command_only_in_target");
}
#[when("the user selects View Tab as the command source")]
#[when("the user selects \"View Tab\" as the command source")]
fn select_view_source(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "select_view_source");
}
#[then("the available command list shows View Tab commands")]
fn view_source_commands(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "view_source_commands");
}
#[then("the target is empty")]
#[then("2D Sketches appears in the View Tab source list")]
fn command_only_in_source(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "command_only_in_source");
}
#[then("the target remains marked as changed")]
fn target_remains_changed(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "target_remains_changed");
}
#[when("the user cancels customization")]
fn cancel(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "cancel");
}
