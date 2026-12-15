// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `customization_10` (#4307).

use crate::{
    steps::shell::helpers::{close_dialog, step_check, step_op},
    world::BddWorld,
};
use cucumber::{given, then, when};
#[then("both commands return to the available list")]
fn both_rows_in_source(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "both_rows_in_source");
}
#[given("the user has staged \"2D Sketches\" followed by \"3D Annotations\"")]
#[given("2D Sketches and 3D Annotations are staged on Part Tools in that order")]
fn stage_two_commands(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "stage_two_commands");
}
#[given("the Large option is clear for both commands")]
fn both_large_clear(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "both_large_clear");
}
#[given("both commands have Large and Text unchecked")]
#[then("both commands still have Large and Text unchecked")]
fn both_options_clear(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "both_options_clear");
}
#[then("both staged command rows are highlighted")]
fn staged_rows_selected(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "staged_rows_selected");
}
#[then("Part Tools remains marked as having pending changes")]
fn tools_remains_pending(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "tools_remains_pending");
}
#[when("the user selects \"2D Sketches\" and presses Shift+Down")]
fn select_two_rows(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "select_two_rows");
}
#[when("the user checks Large on the \"2D Sketches\" row")]
fn check_sketches_large(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "check_sketches_large");
}
#[then("Large is checked for \"2D Sketches\"")]
fn sketches_large_checked(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "sketches_large_checked");
}
#[then("Large remains clear for \"3D Annotations\"")]
fn annotations_large_clear(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "annotations_large_clear");
}
#[then("both rows remain selected")]
fn both_target_rows_selected(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "both_target_rows_selected");
}
#[given("the customization dialog is open on Ribbon for an empty Part Tools custom panel")]
fn empty_ribbon(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "empty_ribbon");
}
#[when("the user selects the Marking Menu customization tab")]
#[when("the user selects the \"Marking Menu\" tab")]
fn select_marking_menu(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "select_marking_menu");
}
#[then("the marking menu customization controls are displayed")]
fn marking_controls(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "marking_controls");
}
#[then("Apply and cancels remain available")]
fn pending_edit_controls(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "pending_edit_controls");
}
#[when("the user returns to the Ribbon customization tab")]
fn select_ribbon(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "select_ribbon");
}
#[when("the user cancels the customization dialog")]
fn cancel_staged_dialog(world: &mut BddWorld) {
    close_dialog(world);
}
#[given("the customization dialog is open on the Marking Menu tab with no pending edits")]
fn marking_menu_open(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "marking_menu_open");
}
#[given("the customization dialog is open on the Marking Menu tab in the MCAD Software")]
fn marking_menu_open_for_part(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "marking_menu_open_for_part");
}
#[when("the user reopens customization on the Marking Menu tab")]
fn open_marking_menu_tab(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "open_marking_menu_tab");
}
#[given("\"Use Classic Context Menu\" is unchecked")]
#[then("\"Use Classic Context Menu\" is unchecked")]
fn classic_unchecked(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "classic_unchecked");
}
#[when("the user checks \"Use Classic Context Menu\"")]
fn stage_classic_menu(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "stage_classic_menu");
}
#[then("the option is checked")]
fn staged_classic_checked(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "staged_classic_checked");
}
#[then("\"OK\", \"Cancel\" and \"Apply\" are available")]
fn marking_actions_enabled(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "marking_actions_enabled");
}
#[given("a part with an active sketch is open in The MCAD Software")]
#[given("a part with an active sketch is open in the MCAD Software")]
#[given("a part with an active sketch is displayed in the MCAD Software")]
fn sketch_is_active(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "sketch_is_active");
}
#[given("this is the same application session in which Marking Menu was previously selected")]
fn same_session(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "same_session");
}
#[when("the user selects the \"Keyboard\" tab")]
fn select_keyboard(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "select_keyboard");
}
#[when("the user closes the customization dialog without making changes")]
#[when("the user closes customization without changes")]
#[when("the user closes the customization dialog")]
fn close_customization(world: &mut BddWorld) {
    close_dialog(world);
}
#[when("the user opens Customize again from the Tools Options panel")]
fn reopen_customization(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "reopen_customization");
}
#[then("the customization dialog opens on the \"Keyboard\" tab")]
fn keyboard_visible(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "keyboard_visible");
}
#[then("the customization dialog opens on the Marking Menu tab")]
fn marking_visible(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "marking_visible");
}
#[then("Environment remains \"2D Sketch\"")]
fn environment_unchanged(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "environment_unchanged");
}
#[then("Sub-Environment remains \"None Selected\"")]
#[then("Sub-Environment is \"None Selected\"")]
#[given("Sub-Environment is \"None Selected\"")]
fn sub_environment_unchanged(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "sub_environment_unchanged");
}
#[then("no keyboard or ribbon changes are pending")]
#[then("no customization change is pending")]
#[given("no customization change is pending")]
fn no_pending(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "no_pending");
}
#[then("the active sketch remains unchanged")]
#[then("the editable sketch remains active and unchanged")]
#[then("the part and editable sketch remain active and unchanged")]
#[then("sketch editing remains active and unchanged")]
fn sketch_unchanged(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "sketch_unchanged");
}
#[given(
    "the ribbon customization dialog has staged \"2D Sketches\" followed by \"3D Annotations\""
)]
fn stage_model_pair(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "stage_model_pair");
}
#[when("the user selects \"3D Annotations\" and clicks the up arrow")]
fn move_annotations_up(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "move_annotations_up");
}
#[then("\"3D Annotations\" appears above \"2D Sketches\"")]
fn annotations_precede_sketches(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "annotations_precede_sketches");
}
#[when("the user selects the \"Large\" checkbox for \"3D Annotations\"")]
fn select_annotations_large(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "select_annotations_large");
}
#[then("its \"Large\" checkbox is checked")]
fn annotations_large_is_checked(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "annotations_large_is_checked");
}
#[when("the user removes \"3D Annotations\" with the left transfer button")]
fn remove_annotations(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "remove_annotations");
}
#[then("\"3D Annotations\" returns to the available commands list")]
fn annotations_return_to_source(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "annotations_return_to_source");
}
#[then("\"2D Sketches\" remains in the custom panel list")]
fn sketches_are_the_only_target_row(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "sketches_are_the_only_target_row");
}
#[when("the user adds \"Circle (Center Point)\" and a separator to the custom panel list")]
fn add_circle_and_separator(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "add_circle_and_separator");
}
#[then("the custom panel list contains the circle command followed by a separator")]
fn circle_before_separator(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "circle_before_separator");
}
#[when("the user removes the separator and the circle command from the custom panel list")]
fn remove_separator_and_circle(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "remove_separator_and_circle");
}
#[then("the \"User Commands\" panel appears on the active ribbon")]
fn user_panel_is_visible(world: &mut BddWorld) {
    step_check(world, "ribbon_custom", "user_panel_is_visible");
}
#[given(
    "the ribbon customization dialog has empty custom panel lists for \"Part | Sketch\" and \"Part | Annotate\""
)]
fn empty_sketch_and_annotate(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "empty_sketch_and_annotate");
}
#[when("the user selects \"Part | Sketch\" as the target")]
#[when("the user returns to the \"Part | Sketch\" target")]
fn select_sketch_target(world: &mut BddWorld) {
    step_op(world, "ribbon_custom", "select_sketch_target");
}
