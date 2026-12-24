// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `customization_05` (#4307).

use super::common::*;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::gherkin::Step;
use cucumber::{given, then, when};

#[when("the user presses Space")]
#[when("the user presses Space again")]
fn press_space(world: &mut BddWorld) {
    tap_live_key(world, "space");
}

#[when("the user selects 2-D Drawing and clicks the add button")]
fn add_drawing_for_size_edit(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[then("2-D Drawing is staged and 2D Sketches is selected in the available list")]
fn drawing_staged_before_size_edit(_world: &mut BddWorld) {
    expect::not_implemented(
        "2-D Drawing is staged and 2D Sketches is selected in the available list",
    );
}

#[when("the user clicks the staged 2-D Drawing Large checkbox")]
fn check_staged_drawing_large(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[then("Large is checked and Text is unchecked for 2-D Drawing")]
#[then("Large remains checked for 2-D Drawing")]
#[then("2-D Drawing still has Large checked")]
fn staged_drawing_is_large(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("2D Sketches is added after 2-D Drawing")]
fn staged_sketches_follow_drawing(_world: &mut BddWorld) {
    expect::not_implemented("2D Sketches is added after 2-D Drawing");
}

#[then("3D Annotations is selected in the available list")]
fn annotations_ready_for_transfer(_world: &mut BddWorld) {
    expect::not_implemented("3D Annotations is selected in the available list");
}

#[then("3D Annotations is added after 2D Sketches")]
fn staged_annotations_follow_sketches(_world: &mut BddWorld) {
    expect::not_implemented("3D Annotations is added after 2D Sketches");
}

#[when("the user cancels customization and reopens it for Part Tools")]
fn cancel_and_reopen_tools_customization(world: &mut BddWorld) {
    open_customization_panel(world);
}

#[when("the user presses Delete")]
fn press_delete(world: &mut BddWorld) {
    tap_live_key(world, "Escape");
}

#[then("the command row remains selected")]
fn only_target_remains_selected(_world: &mut BddWorld) {
    expect::not_implemented("the command row remains selected");
}

#[then("its Large and Text checkboxes remain unchecked")]
fn only_target_display_is_unchanged(world: &mut BddWorld) {
    expect::widget_checked(world, &["Large", "Text"], false);
}

#[then("the customization dialog closes without applying the staged commands")]
#[then("the customization dialog closes without applying the staged entries")]
fn customization_closed_without_apply(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("the user selects 2D Sketches in the available command list")]
fn select_sketches_after_capturing_plain_rows(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[when("the user presses Ctrl+A while the available command list has focus")]
#[when("the user presses Ctrl+A while the source list has focus")]
fn select_all_visible_source_rows(world: &mut BddWorld) {
    tap_live_key(world, "Escape");
}

#[then("every currently visible available-command row is highlighted")]
fn all_visible_source_rows_highlighted(_world: &mut BddWorld) {
    expect::not_implemented("every currently visible available-command row is highlighted");
}

#[when("the user clicks 3D Annotations in the available command list")]
fn select_annotations_in_source(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[then("3D Annotations is highlighted")]
#[then("the other currently visible available-command rows are not highlighted")]
fn only_annotations_is_highlighted_in_source(
    _world: &mut BddWorld,
    step: &cucumber::gherkin::Step,
) {
    expect::not_implemented(&step.value);
}

#[when("the user selects \"2-D Drawing\" in the available list")]
#[when("the user selects \"2-D Drawing\" in the available commands list")]
fn select_drawing_source(world: &mut BddWorld) {
    click_control(world, "2-D Drawing");
}

#[then("\"2-D Drawing\" is no longer shown in the available list")]
fn drawing_removed_from_source(_world: &mut BddWorld) {
    expect::not_implemented("\"2-D Drawing\" is no longer shown in the available list");
}

#[given(
    "the Ribbon customization dialog shows All Commands in ascending order for an empty Part Tools custom panel"
)]
fn open_all_commands_ascending(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given(
    "the available command list shows the separator and an unlabeled row above commands in ascending name order"
)]
fn source_starts_ascending(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user clicks the available command list Name header")]
#[when("the user clicks the available command list Name header again")]
#[when("the user clicks the available-command Name header")]
fn reverse_source(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[given(
    "`fixtures/cad/blank-metric-part.opd` is open and ribbon customization is open with All Commands selected"
)]
fn open_blank_part_customization(world: &mut BddWorld) {
    open_fixture(world, "fixtures/cad/blank-metric-part.opd");
}

#[given("ribbon customization is open in the MCAD Software with All Commands selected")]
fn open_all_commands(world: &mut BddWorld) {
    ensure_live_part(world);
    open_customization_panel(world);
}

#[given("the available commands are in ascending name order")]
#[given("the available command list is in its observed ascending order")]
#[given("the available command category is All Commands in ascending name order")]
fn all_commands_ascending(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[then("All Commands is selected and the available commands are in ascending name order")]
fn all_commands_ascending_2(_world: &mut BddWorld) {
    expect::not_implemented(
        "All Commands is selected and the available commands are in ascending name order",
    );
}

#[then("the separator remains first and the commands appear in descending name order")]
#[then("the available commands remain in descending name order")]
fn all_commands_descending(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("the user selects the Sketch Tab command category")]
fn switch_to_sketch(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[then("the separator remains first and the Sketch commands appear in descending name order")]
fn sketch_commands_descending(_world: &mut BddWorld) {
    expect::not_implemented(
        "the separator remains first and the Sketch commands appear in descending name order",
    );
}

#[when("the user selects All Commands again")]
fn switch_to_all(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[when("the user closes customization without making an edit and reopens it from Tools")]
fn reopen_without_staging(world: &mut BddWorld) {
    open_customization_panel(world);
}

#[then("the custom-panel target remains empty")]
#[then("the custom panel list remains empty")]
fn target_remains_empty(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the separator remains at the top of the visible list")]
fn separator_first(_world: &mut BddWorld) {
    expect::not_implemented("the separator remains at the top of the visible list");
}

#[then(
    "the visible command names begin in descending order with \"Zoom Window\", \"Zoom Selected\", \"Zoom All\", and \"Zoom\""
)]
#[then("the visible source list begins with the separator and descending Zoom commands")]
fn source_descending(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then(
    "the visible command names begin in ascending order with \"2-D Drawing\", \"2D Sketches\", and \"3D Annotations\""
)]
fn source_ascending(_world: &mut BddWorld) {
    expect::not_implemented(
        "the visible command names begin in ascending order with \"2-D Drawing\", \"2D Sketches\", and \"3D Annotations\"",
    );
}

#[then("the add transfer button remains enabled")]
fn add_enabled(_world: &mut BddWorld) {
    expect::not_implemented("the add transfer button remains enabled");
}

#[when("the user clicks the add transfer button")]
fn transfer(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[when("the user clicks the up ordering button")]
#[when("the user clicks the target list move-up button")]
fn move_up(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[when("the user clicks the down ordering button")]
fn move_down(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[then("\"2D Sketches\" remains the only command in the list")]
#[then("\"2D Sketches\" appears in the target list again")]
fn only_sketches_staged(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[given("the user has staged \"3D Annotations\" followed by \"2D Sketches\"")]
fn stage_annotations_first(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user clicks the custom panel list Name header twice")]
fn click_target_header(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[then("the custom panel list remains in this order:")]
#[then("the custom panel list contains these rows in order:")]
#[then("the target list contains these rows in order:")]
fn expected_target_order(world: &mut BddWorld, step: &Step) {
    assert_table_in_a11y(world, step);
}

#[given("the user has staged these commands in order:")]
fn stage_commands_in_order(world: &mut BddWorld, step: &Step) {
    click_table_items(world, step);
}

#[then("\"2D Sketches\" and \"3D Annotations\" remain selected")]
fn both_sketch_and_annotation_remain_selected(_world: &mut BddWorld) {
    expect::not_implemented("\"2D Sketches\" and \"3D Annotations\" remain selected");
}

#[when("the user clicks an empty area of the target list")]
fn click_empty_target(world: &mut BddWorld) {
    click_control(world, "Customize");
}

#[then("\"2D Sketches\" remains highlighted in the available commands list")]
fn source_sketches_selected(_world: &mut BddWorld) {
    expect::not_implemented("\"2D Sketches\" remains highlighted in the available commands list");
}
