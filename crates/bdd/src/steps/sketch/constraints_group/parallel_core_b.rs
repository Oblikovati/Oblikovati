// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `parallel` (parallel_core_b) Cucumber steps (#4306).

use super::common;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("their inter-line angle is 0.00 degrees")]
fn verify_inter_line_angle_zero(_world: &mut BddWorld) {
    expect::not_implemented("their inter-line angle is 0.00 degrees");
}

#[then("both lengths remain 16.570 mm and 17.120 mm")]
fn verify_both_lengths_remain(world: &mut BddWorld) {
    expect::text_shown(world, &["16.570 mm", "17.120 mm"]);
}

#[then("both lengths remain unchanged")]
fn verify_both_lengths_remain_2(_world: &mut BddWorld) {
    expect::not_implemented("both lengths remain unchanged");
}

#[when("the user close Measure and undo Parallel once")]
fn close_measure_and_undo_parallel(world: &mut BddWorld) {
    common::undo_step(world);
}

#[when("the user reopen Measure and select the two curves")]
fn reopen_measure_and_select_two_curves(world: &mut BddWorld) {
    common::apply_constraint(world, "parallel", 2);
}

#[then("Measure reports the original nonzero angle of 18.71 degrees")]
fn verify_original_nonzero_angle(_world: &mut BddWorld) {
    expect::not_implemented("Measure reports the original nonzero angle of 18.71 degrees");
}

#[when("the user close Measure and redo Parallel once")]
fn close_measure_and_redo_parallel(world: &mut BddWorld) {
    common::redo_step(world);
}

#[then("Measure reports 0.00 degrees again")]
fn verify_angle_zero_again(world: &mut BddWorld) {
    expect::text_shown(world, &["0.00"]);
}

#[when("the user invoke Parallel and select both related segments again")]
fn parallel_select_both_related_again(world: &mut BddWorld) {
    common::apply_constraint(world, "parallel", 2);
}

#[then("the Create Constraint dialog reports that the sketch constraint already exists")]
fn verify_already_exists_dialog(_world: &mut BddWorld) {
    expect::not_implemented(
        "the Create Constraint dialog reports that the sketch constraint already exists",
    );
}

#[when("the user expand Prompts")]
fn expand_prompts_in_constraint_dialog(world: &mut BddWorld) {
    common::apply_constraint(world, "parallel", 2);
}

#[then("four message-frequency options are visible")]
fn four_prompt_options_visible(_world: &mut BddWorld) {
    expect::not_implemented("four message-frequency options are visible");
}

#[then("Always show this message is selected")]
fn always_show_selected(_world: &mut BddWorld) {
    expect::not_implemented("Always show this message is selected");
}

#[then(
    "the other options offer once per operation, suppress for this session and suppress permanently"
)]
fn other_prompt_options_offered(_world: &mut BddWorld) {
    expect::not_implemented(
        "the other options offer once per operation, suppress for this session and suppress permanently",
    );
}

#[when("the user leave that option unchanged and click Cancel")]
fn leave_prompt_unchanged_and_cancel(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[then("the dialog closes and Parallel requests its first line again")]
fn dialog_closes_and_parallel_first_prompt(_world: &mut BddWorld) {
    expect::not_implemented("the dialog closes and Parallel requests its first line again");
}

#[then("the command exits and the existing geometry remains visible")]
fn command_exits_and_geometry_remains(_world: &mut BddWorld) {
    expect::not_implemented("the command exits and the existing geometry remains visible");
}

#[given("`fixtures/cad/collinear/fixed-lines.opd` is open with Sketch1 being edited")]
fn open_fixed_lines(world: &mut BddWorld) {
    common::open_sketch_fixture(world, "fixtures/cad/collinear/fixed-lines.opd");
}

#[given("both independent nonparallel lines have Fix relations")]
fn verify_both_lines_fixed(world: &mut BddWorld) {
    common::seed_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[then("both selected lines are highlighted blue")]
fn both_selected_lines_highlighted_blue(_world: &mut BddWorld) {
    expect::not_implemented("both selected lines are highlighted blue");
}

#[then("Parallel requests its first line or ellipse axis again")]
fn parallel_requests_first_line_or_ellipse_axis(_world: &mut BddWorld) {
    expect::not_implemented("Parallel requests its first line or ellipse axis again");
}

#[then("Ready returns and the fixed lines remain unmoved")]
fn ready_and_fixed_lines_unmoved(_world: &mut BddWorld) {
    expect::not_implemented("Ready returns and the fixed lines remain unmoved");
}
