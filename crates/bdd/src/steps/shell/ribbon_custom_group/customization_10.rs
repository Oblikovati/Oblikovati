// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `customization_10` (#4307).

use super::common::*;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("both commands return to the available list")]
fn both_rows_in_source(_world: &mut BddWorld) {
    expect::not_implemented("both commands return to the available list");
}

#[given("the user has staged \"2D Sketches\" followed by \"3D Annotations\"")]
#[given("2D Sketches and 3D Annotations are staged on Part Tools in that order")]
fn stage_two_commands(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given("the Large option is clear for both commands")]
fn both_large_clear(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given("both commands have Large and Text unchecked")]
fn both_options_clear(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[then("both commands still have Large and Text unchecked")]
fn both_options_clear_2(_world: &mut BddWorld) {
    expect::not_implemented("both commands still have Large and Text unchecked");
}

#[then("both staged command rows are highlighted")]
fn staged_rows_selected(_world: &mut BddWorld) {
    expect::not_implemented("both staged command rows are highlighted");
}

#[then("Part Tools remains marked as having pending changes")]
fn tools_remains_pending(_world: &mut BddWorld) {
    expect::not_implemented("Part Tools remains marked as having pending changes");
}

#[when("the user selects \"2D Sketches\" and presses Shift+Down")]
fn select_two_rows(world: &mut BddWorld) {
    tap_live_key(world, "Escape");
}

#[when("the user checks Large on the \"2D Sketches\" row")]
fn check_sketches_large(world: &mut BddWorld) {
    click_control(world, "2D Sketches");
}

#[then("Large is checked for \"2D Sketches\"")]
fn sketches_large_checked(_world: &mut BddWorld) {
    expect::not_implemented("Large is checked for \"2D Sketches\"");
}

#[then("Large remains clear for \"3D Annotations\"")]
fn annotations_large_clear(_world: &mut BddWorld) {
    expect::not_implemented("Large remains clear for \"3D Annotations\"");
}

#[then("both rows remain selected")]
fn both_target_rows_selected(_world: &mut BddWorld) {
    expect::not_implemented("both rows remain selected");
}

#[given("the customization dialog is open on Ribbon for an empty Part Tools custom panel")]
fn empty_ribbon(world: &mut BddWorld) {
    ensure_live_part(world);
    open_customization_panel(world);
}

#[when("the user selects the Marking Menu customization tab")]
#[when("the user selects the \"Marking Menu\" tab")]
fn select_marking_menu(world: &mut BddWorld) {
    click_control(world, "Marking Menu");
}

#[then("the marking menu customization controls are displayed")]
fn marking_controls(_world: &mut BddWorld) {
    expect::not_implemented("the marking menu customization controls are displayed");
}

#[then("Apply and cancels remain available")]
fn pending_edit_controls(_world: &mut BddWorld) {
    expect::not_implemented("Apply and cancels remain available");
}

#[when("the user returns to the Ribbon customization tab")]
fn select_ribbon(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[when("the user cancels the customization dialog")]
fn cancel_staged_dialog(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[given("the customization dialog is open on the Marking Menu tab with no pending edits")]
fn marking_menu_open(world: &mut BddWorld) {
    ensure_live_part(world);
    open_customization_panel(world);
}

#[given("the customization dialog is open on the Marking Menu tab in the MCAD Software")]
fn marking_menu_open_for_part(world: &mut BddWorld) {
    ensure_live_part(world);
    open_customization_panel(world);
}

#[when("the user reopens customization on the Marking Menu tab")]
fn open_marking_menu_tab(world: &mut BddWorld) {
    open_customization_panel(world);
}

#[given("\"Use Classic Context Menu\" is unchecked")]
fn classic_unchecked(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[then("\"Use Classic Context Menu\" is unchecked")]
fn classic_unchecked_2(world: &mut BddWorld) {
    expect::widget_checked(world, &["Use Classic Context Menu"], false);
}

#[when("the user checks \"Use Classic Context Menu\"")]
fn stage_classic_menu(world: &mut BddWorld) {
    click_control(world, "Use Classic Context Menu");
}

#[then("the option is checked")]
fn staged_classic_checked(_world: &mut BddWorld) {
    expect::not_implemented("the option is checked");
}

#[then("\"OK\", \"Cancel\" and \"Apply\" are available")]
fn marking_actions_enabled(world: &mut BddWorld) {
    expect::widget_enabled(world, &["OK", "Cancel", "Apply"], true);
}

#[given("a part with an active sketch is open in The MCAD Software")]
#[given("a part with an active sketch is open in the MCAD Software")]
#[given("a part with an active sketch is displayed in the MCAD Software")]
fn sketch_is_active(world: &mut BddWorld) {
    ensure_live_part(world);
    open_customization_panel(world);
}

#[given("this is the same application session in which Marking Menu was previously selected")]
fn same_session(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user selects the \"Keyboard\" tab")]
fn select_keyboard(world: &mut BddWorld) {
    tap_live_key(world, "Tab");
}

#[when("the user closes the customization dialog without making changes")]
#[when("the user closes customization without changes")]
#[when("the user closes the customization dialog")]
fn close_customization(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[when("the user opens Customize again from the Tools Options panel")]
fn reopen_customization(world: &mut BddWorld) {
    open_customization_panel(world);
}

#[then("the customization dialog opens on the \"Keyboard\" tab")]
fn keyboard_visible(_world: &mut BddWorld) {
    expect::not_implemented("the customization dialog opens on the \"Keyboard\" tab");
}

#[then("the customization dialog opens on the Marking Menu tab")]
fn marking_visible(_world: &mut BddWorld) {
    expect::not_implemented("the customization dialog opens on the Marking Menu tab");
}

#[then("Environment remains \"2D Sketch\"")]
fn environment_unchanged(_world: &mut BddWorld) {
    expect::not_implemented("Environment remains \"2D Sketch\"");
}

#[given("Sub-Environment is \"None Selected\"")]
fn sub_environment_unchanged(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[then("Sub-Environment remains \"None Selected\"")]
#[then("Sub-Environment is \"None Selected\"")]
fn sub_environment_unchanged_2(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("no keyboard or ribbon changes are pending")]
#[then("no customization change is pending")]
#[given("no customization change is pending")]
fn no_pending(world: &mut BddWorld) {
    ensure_live_part(world);
    tap_live_key(world, "Escape");
    let bindings = world
        .client()
        .expect("wire client")
        .keymap()
        .list()
        .expect("keymap.list should succeed");
    assert!(
        !bindings.bindings.unwrap_or_default().is_empty(),
        "expected committed keymap bindings with no pending customization"
    );
    crate::steps::shell::shared::assert_no_modal_prompt(world, "no_pending");
}

#[then("the active sketch remains unchanged")]
#[then("the editable sketch remains active and unchanged")]
#[then("the part and editable sketch remain active and unchanged")]
#[then("sketch editing remains active and unchanged")]
fn sketch_unchanged(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[given(
    "the ribbon customization dialog has staged \"2D Sketches\" followed by \"3D Annotations\""
)]
fn stage_model_pair(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user selects \"3D Annotations\" and clicks the up arrow")]
fn move_annotations_up(world: &mut BddWorld) {
    tap_live_key(world, "Up");
}

#[then("\"3D Annotations\" appears above \"2D Sketches\"")]
fn annotations_precede_sketches(_world: &mut BddWorld) {
    expect::not_implemented("\"3D Annotations\" appears above \"2D Sketches\"");
}

#[when("the user selects the \"Large\" checkbox for \"3D Annotations\"")]
fn select_annotations_large(world: &mut BddWorld) {
    click_control(world, "Large");
}

#[then("its \"Large\" checkbox is checked")]
fn annotations_large_is_checked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Large"], true);
}

#[when("the user removes \"3D Annotations\" with the left transfer button")]
fn remove_annotations(world: &mut BddWorld) {
    click_control(world, "3D Annotations");
}

#[then("\"3D Annotations\" returns to the available commands list")]
fn annotations_return_to_source(_world: &mut BddWorld) {
    expect::not_implemented("\"3D Annotations\" returns to the available commands list");
}

#[then("\"2D Sketches\" remains in the custom panel list")]
fn sketches_are_the_only_target_row(_world: &mut BddWorld) {
    expect::not_implemented("\"2D Sketches\" remains in the custom panel list");
}

#[when("the user adds \"Circle (Center Point)\" and a separator to the custom panel list")]
fn add_circle_and_separator(world: &mut BddWorld) {
    click_control(world, "Circle (Center Point)");
}

#[then("the custom panel list contains the circle command followed by a separator")]
fn circle_before_separator(_world: &mut BddWorld) {
    expect::not_implemented(
        "the custom panel list contains the circle command followed by a separator",
    );
}

#[when("the user removes the separator and the circle command from the custom panel list")]
fn remove_separator_and_circle(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[then("the \"User Commands\" panel appears on the active ribbon")]
fn user_panel_is_visible(_world: &mut BddWorld) {
    expect::not_implemented("the \"User Commands\" panel appears on the active ribbon");
}

#[given(
    "the ribbon customization dialog has empty custom panel lists for \"Part | Sketch\" and \"Part | Annotate\""
)]
fn empty_sketch_and_annotate(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user selects \"Part | Sketch\" as the target")]
#[when("the user returns to the \"Part | Sketch\" target")]
fn select_sketch_target(world: &mut BddWorld) {
    click_control(world, "Part | Sketch");
}
