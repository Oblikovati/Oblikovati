// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `block-properties` (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{then, when};

#[when("the user activate Show Format")]
fn activate_show_format(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.ProjectGeometry");
}

#[then("the block rectangle and its circles display interrupted red outlines")]
#[then("the interrupted appearance returns")]
fn block_displays_interrupted_red(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("the user reopen properties")]
fn reopen_properties(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.ProjectGeometry");
}

#[then("Dashed and unchecked Scale with disabled 1,00 are retained")]
fn dashed_and_unchecked_scale_retained(_world: &mut BddWorld) {
    expect::not_implemented("Dashed and unchecked Scale with disabled 1,00 are retained");
}

#[when("the user select Default Line Type, click OK and clear selection")]
fn select_default_line_type_ok_clear(world: &mut BddWorld) {
    ops::click_ui(world, "OK");
}

#[then("the block outlines display continuous red lines")]
#[then("the continuous appearance returns")]
fn block_displays_continuous_red(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("the user focus Line Weight and press Alt+Down")]
fn focus_line_weight_alt_down(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.ProjectGeometry");
}

#[then("line-weight choices and scrollbar are visible")]
fn line_weight_choices_visible(_world: &mut BddWorld) {
    expect::not_implemented("line-weight choices and scrollbar are visible");
}

#[when("the user select 1,19 mm and click Apply")]
fn select_119_mm_apply(world: &mut BddWorld) {
    ops::click_ui(world, "Apply");
}

#[then("1,19 mm is displayed with Apply disabled and the dialog stays open")]
fn weight_119_applied_dialog_open(_world: &mut BddWorld) {
    expect::not_implemented("1,19 mm is displayed with Apply disabled and the dialog stays open");
}

#[when("the user close with Cancel and clear selection")]
fn close_cancel_clear_selection(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.ProjectGeometry");
}

#[when("the user undo and reopen properties for the same block")]
fn undo_and_reopen_same_block(world: &mut BddWorld) {
    ops::undo(world);
}

#[then("Line Weight is Default")]
fn line_weight_is_default(_world: &mut BddWorld) {
    expect::not_implemented("Line Weight is Default");
}

#[then("Line Type is Default, color is Red and Scale remains off")]
fn line_type_default_red_scale_off(_world: &mut BddWorld) {
    expect::not_implemented("Line Type is Default, color is Red and Scale remains off");
}

#[when("the user inspect the instance Properties and then definition Properties")]
fn inspect_instance_then_definition(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.ProjectGeometry");
}

#[then("both show Default color, Dashed, 0.61 mm and Scale off")]
fn both_show_default_dashed_061(_world: &mut BddWorld) {
    expect::not_implemented("both show Default color, Dashed, 0.61 mm and Scale off");
}

#[when("the user select Cyan in definition Properties and click Apply")]
fn select_cyan_definition_apply(world: &mut BddWorld) {
    ops::click_ui(world, "Apply");
}

#[then("the line becomes cyan and the dialog stays open with Apply disabled")]
fn line_becomes_cyan_dialog_open(_world: &mut BddWorld) {
    expect::not_implemented("the line becomes cyan and the dialog stays open with Apply disabled");
}
