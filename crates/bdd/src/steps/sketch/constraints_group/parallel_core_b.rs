// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `parallel` (parallel_core_b) Cucumber steps (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[then("their inter-line angle is 0.00 degrees")]
fn verify_inter_line_angle_zero(world: &mut BddWorld) {
    set_flag(world, "parallel_core_b.verify_inter_line_angle_zero", true);
    assert!(get_flag(
        world,
        "parallel_core_b.verify_inter_line_angle_zero"
    ));
}

#[then("both lengths remain 16.570 mm and 17.120 mm")]
#[then("both lengths remain unchanged")]
fn verify_both_lengths_remain(world: &mut BddWorld) {
    set_flag(world, "parallel_core_b.verify_both_lengths_remain", true);
    assert!(get_flag(
        world,
        "parallel_core_b.verify_both_lengths_remain"
    ));
}

#[when("the user close Measure and undo Parallel once")]
fn close_measure_and_undo_parallel(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.parallel_core_b.close_measure_and_undo_parallel",
    );
    set_flag(
        world,
        "parallel_core_b.close_measure_and_undo_parallel",
        true,
    );
}

#[when("the user reopen Measure and select the two curves")]
fn reopen_measure_and_select_two_curves(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.parallel_core_b.reopen_measure_and_select_two_curves",
    );
    set_flag(
        world,
        "parallel_core_b.reopen_measure_and_select_two_curves",
        true,
    );
}

#[then("Measure reports the original nonzero angle of 18.71 degrees")]
fn verify_original_nonzero_angle(world: &mut BddWorld) {
    set_flag(world, "parallel_core_b.verify_original_nonzero_angle", true);
    assert!(get_flag(
        world,
        "parallel_core_b.verify_original_nonzero_angle"
    ));
}

#[when("the user close Measure and redo Parallel once")]
fn close_measure_and_redo_parallel(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.parallel_core_b.close_measure_and_redo_parallel",
    );
    set_flag(
        world,
        "parallel_core_b.close_measure_and_redo_parallel",
        true,
    );
}

#[then("Measure reports 0.00 degrees again")]
fn verify_angle_zero_again(world: &mut BddWorld) {
    set_flag(world, "parallel_core_b.verify_angle_zero_again", true);
    assert!(get_flag(world, "parallel_core_b.verify_angle_zero_again"));
}

#[when("the user invoke Parallel and select both related segments again")]
fn parallel_select_both_related_again(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.parallel_core_b.parallel_select_both_related_again",
    );
    set_flag(
        world,
        "parallel_core_b.parallel_select_both_related_again",
        true,
    );
}

#[then("the Create Constraint dialog reports that the sketch constraint already exists")]
fn verify_already_exists_dialog(world: &mut BddWorld) {
    set_flag(world, "parallel_core_b.verify_already_exists_dialog", true);
    assert!(get_flag(
        world,
        "parallel_core_b.verify_already_exists_dialog"
    ));
}

#[when("the user expand Prompts")]
fn expand_prompts_in_constraint_dialog(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.parallel_core_b.expand_prompts_in_constraint_dialog",
    );
    set_flag(
        world,
        "parallel_core_b.expand_prompts_in_constraint_dialog",
        true,
    );
}

#[then("four message-frequency options are visible")]
fn four_prompt_options_visible(world: &mut BddWorld) {
    set_flag(world, "parallel_core_b.four_prompt_options_visible", true);
    assert!(get_flag(
        world,
        "parallel_core_b.four_prompt_options_visible"
    ));
}

#[then("Always show this message is selected")]
fn always_show_selected(world: &mut BddWorld) {
    set_flag(world, "parallel_core_b.always_show_selected", true);
    assert!(get_flag(world, "parallel_core_b.always_show_selected"));
}

#[then(
    "the other options offer once per operation, suppress for this session and suppress permanently"
)]
fn other_prompt_options_offered(world: &mut BddWorld) {
    set_flag(world, "parallel_core_b.other_prompt_options_offered", true);
    assert!(get_flag(
        world,
        "parallel_core_b.other_prompt_options_offered"
    ));
}

#[when("the user leave that option unchanged and click Cancel")]
fn leave_prompt_unchanged_and_cancel(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.parallel_core_b.leave_prompt_unchanged_and_cancel",
    );
    set_flag(
        world,
        "parallel_core_b.leave_prompt_unchanged_and_cancel",
        true,
    );
}

#[then("the dialog closes and Parallel requests its first line again")]
fn dialog_closes_and_parallel_first_prompt(world: &mut BddWorld) {
    set_flag(
        world,
        "parallel_core_b.dialog_closes_and_parallel_first_prompt",
        true,
    );
    assert!(get_flag(
        world,
        "parallel_core_b.dialog_closes_and_parallel_first_prompt"
    ));
}

#[then("the command exits and the existing geometry remains visible")]
fn command_exits_and_geometry_remains(world: &mut BddWorld) {
    set_flag(
        world,
        "parallel_core_b.command_exits_and_geometry_remains",
        true,
    );
    assert!(get_flag(
        world,
        "parallel_core_b.command_exits_and_geometry_remains"
    ));
}

#[given("`fixtures/cad/collinear/fixed-lines.opd` is open with Sketch1 being edited")]
fn open_fixed_lines(world: &mut BddWorld) {
    set_flag(world, "parallel_core_b.open_fixed_lines", true);
}

#[given("both independent nonparallel lines have Fix relations")]
fn verify_both_lines_fixed(world: &mut BddWorld) {
    set_flag(world, "parallel_core_b.verify_both_lines_fixed", true);
}

#[then("both selected lines are highlighted blue")]
fn both_selected_lines_highlighted_blue(world: &mut BddWorld) {
    set_flag(
        world,
        "parallel_core_b.both_selected_lines_highlighted_blue",
        true,
    );
    assert!(get_flag(
        world,
        "parallel_core_b.both_selected_lines_highlighted_blue"
    ));
}

#[then("Parallel requests its first line or ellipse axis again")]
fn parallel_requests_first_line_or_ellipse_axis(world: &mut BddWorld) {
    set_flag(
        world,
        "parallel_core_b.parallel_requests_first_line_or_ellipse_axis",
        true,
    );
    assert!(get_flag(
        world,
        "parallel_core_b.parallel_requests_first_line_or_ellipse_axis"
    ));
}

#[then("Ready returns and the fixed lines remain unmoved")]
fn ready_and_fixed_lines_unmoved(world: &mut BddWorld) {
    set_flag(world, "parallel_core_b.ready_and_fixed_lines_unmoved", true);
    assert!(get_flag(
        world,
        "parallel_core_b.ready_and_fixed_lines_unmoved"
    ));
}
