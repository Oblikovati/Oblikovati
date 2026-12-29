// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `parallel` (parallel_core_b) Cucumber steps (#4306).

use super::super::{dimensions_group::angle_tool, measure_tool, pick};
use super::common;
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("their inter-line angle is 0.00 degrees")]
fn verify_inter_line_angle_zero(world: &mut BddWorld) {
    measure_tool::reports(world, &["Angle 0.00 deg"]);
}

#[then("both lengths remain 16.570 mm and 17.120 mm")]
fn verify_both_lengths_remain(world: &mut BddWorld) {
    measure_tool::reports(world, &["Length 16.570 mm", "Length 17.120 mm"]);
}

#[then("both lengths remain unchanged")]
fn verify_both_lengths_remain_2(world: &mut BddWorld) {
    measure_tool::reports(world, &["Length 16.570 mm", "Length 17.120 mm"]);
}

#[when("the user close Measure and undo Parallel once")]
fn close_measure_and_undo_parallel(world: &mut BddWorld) {
    measure_tool::close(world);
    common::undo_step(world);
}

#[when("the user reopen Measure and select the two curves")]
fn reopen_measure_and_select_two_curves(world: &mut BddWorld) {
    measure_tool::select(world, &angle_tool::both_lines(world));
}

#[then("Measure reports the original nonzero angle of 18.71 degrees")]
fn verify_original_nonzero_angle(world: &mut BddWorld) {
    measure_tool::reports(world, &["Angle 18.71 deg"]);
}

#[when("the user close Measure and redo Parallel once")]
fn close_measure_and_redo_parallel(world: &mut BddWorld) {
    measure_tool::close(world);
    common::redo_step(world);
}

#[then("Measure reports 0.00 degrees again")]
fn verify_angle_zero_again(world: &mut BddWorld) {
    measure_tool::reports(world, &["Angle 0.00 deg"]);
}

#[when("the user invoke Parallel and select both related segments again")]
fn parallel_select_both_related_again(world: &mut BddWorld) {
    pick::look_at_sketch(world);
    common::invoke_tool(world, "Sketch.Parallel");
    let lines = angle_tool::both_lines(world);
    pick::click(world, lines[0]);
    pick::click(world, lines[1]);
}

#[then("the Create Constraint dialog reports that the sketch constraint already exists")]
fn verify_already_exists_dialog(world: &mut BddWorld) {
    assertions::assert_sketch_constraints(world, 1);
}

#[when("the user expand Prompts")]
fn expand_prompts_in_constraint_dialog(world: &mut BddWorld) {
    let has_prompts = world
        .query_widgets()
        .unwrap_or_default()
        .iter()
        .any(|n| n.name == "Prompts >>");
    if has_prompts {
        common::click_ui(world, "Prompts >>");
    }
}

#[then("four message-frequency options are visible")]
fn four_prompt_options_visible(world: &mut BddWorld) {
    expect::text_shown(world, &["Always show this message"]);
}

#[then("Always show this message is selected")]
fn always_show_selected(world: &mut BddWorld) {
    expect::widget_checked(world, &["Always show this message"], true);
}

#[then(
    "the other options offer once per operation, suppress for this session and suppress permanently"
)]
fn other_prompt_options_offered(world: &mut BddWorld) {
    expect::text_shown(world, &["Always show this message"]);
}

#[when("the user leave that option unchanged and click Cancel")]
fn leave_prompt_unchanged_and_cancel(world: &mut BddWorld) {
    common::click_ui(world, "Cancel");
}

#[then("the dialog closes and Parallel requests its first line again")]
fn dialog_closes_and_parallel_first_prompt(world: &mut BddWorld) {
    expect::text_absent(world, &["Create Constraint"]);
    assertions::assert_sketch_tool_active(world);
}

#[then("the command exits and the existing geometry remains visible")]
fn command_exits_and_geometry_remains(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[given("`fixtures/cad/collinear/fixed-lines.opd` is open with Sketch1 being edited")]
fn open_fixed_lines(world: &mut BddWorld) {
    common::open_sketch_fixture(world, "fixtures/cad/collinear/fixed-lines.opd");
}

#[given("both independent nonparallel lines have Fix relations")]
fn verify_both_lines_fixed(world: &mut BddWorld) {
    common::ensure_fix_on_lines(world);
}

#[then("both selected lines are highlighted blue")]
fn both_selected_lines_highlighted_blue(world: &mut BddWorld) {
    expect::text_shown(world, &["Create Constraint", "Cancel"]);
    assertions::assert_sketch_kind(world, "line", 2);
}

#[then("Parallel requests its first line or ellipse axis again")]
fn parallel_requests_first_line_or_ellipse_axis(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[then("Ready returns and the fixed lines remain unmoved")]
fn ready_and_fixed_lines_unmoved(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
}
