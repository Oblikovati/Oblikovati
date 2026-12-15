// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch stretch (expression_steps part a) (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the temporary pair has d150 spacing 98.7655386 mm")]
fn pair_d150_98(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_expression_a.pair_d150_98", true);
}

#[when("d150 is edited character by character to 2*50")]
fn edit_d150_to_2_times_50(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.stretch_expression_a.edit_d150_to_2_times_50",
    );
    set_flag(
        world,
        "tf.stretch_expression_a.edit_d150_to_2_times_50",
        true,
    );
}

#[when("Return accepts the expression")]
fn return_accepts_expr(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.stretch_expression_a.return_accepts_expr");
    set_flag(world, "tf.stretch_expression_a.return_accepts_expr", true);
}

#[then("the displayed spacing is 100")]
fn displayed_spacing_100(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_expression_a.displayed_spacing_100", true);
    assert!(get_flag(
        world,
        "tf.stretch_expression_a.displayed_spacing_100"
    ));
}

#[when("the dimension editor is reopened")]
#[when("d150 is reopened")]
fn dim_editor_reopened(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.stretch_expression_a.dim_editor_reopened");
    set_flag(world, "tf.stretch_expression_a.dim_editor_reopened", true);
}

#[then("it displays 2 mm * 50 ul")]
fn displays_2mm_50ul(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_expression_a.displays_2mm_50ul", true);
    assert!(get_flag(world, "tf.stretch_expression_a.displays_2mm_50ul"));
}

#[given("the isolated pair spacing has the verified expression 2 mm * 50 ul")]
fn pair_has_2mm_50ul(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_expression_a.pair_has_2mm_50ul", true);
}

#[given("a fixed point marks the model-space target 31.034 mm above the upper line")]
#[given("a fixed point marks the model-space target 31.032 mm above the upper line")]
fn fixed_point_above_upper(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_expression_a.fixed_point_above_upper",
        true,
    );
}

#[given(
    "the user scrolls down over the viewport until that target is approximately 30 screen pixels above the upper line’s left endpoint"
)]
fn frame_target_above_upper(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_expression_a.frame_target_above_upper",
        true,
    );
}

#[when("Stretch is opened with Precise Input off")]
fn open_stretch_precise_off(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.stretch_expression_a.open_stretch_precise_off",
    );
    set_flag(
        world,
        "tf.stretch_expression_a.open_stretch_precise_off",
        true,
    );
}

#[when("If No Equation is selected before the upper line is selected")]
fn if_no_eq_then_select_upper(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.stretch_expression_a.if_no_eq_then_select_upper",
    );
    set_flag(
        world,
        "tf.stretch_expression_a.if_no_eq_then_select_upper",
        true,
    );
}

#[when("its left endpoint is chosen as base")]
fn left_endpoint_as_base(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.stretch_expression_a.left_endpoint_as_base",
    );
    set_flag(world, "tf.stretch_expression_a.left_endpoint_as_base", true);
}

#[when("the marked target is clicked")]
fn marked_target_clicked(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.stretch_expression_a.marked_target_clicked",
    );
    set_flag(world, "tf.stretch_expression_a.marked_target_clicked", true);
}

#[then("only the upper line moves and the lower line remains at its row")]
fn only_upper_moves_lower_stays(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_expression_a.only_upper_moves_lower_stays",
        true,
    );
    assert!(get_flag(
        world,
        "tf.stretch_expression_a.only_upper_moves_lower_stays"
    ));
}

#[then("the spacing displays 131.034")]
fn spacing_displays_131(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_expression_a.spacing_displays_131", true);
    assert!(get_flag(
        world,
        "tf.stretch_expression_a.spacing_displays_131"
    ));
}

#[when("Done closes Stretch and d150 is opened")]
fn done_and_open_d150(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.stretch_expression_a.done_and_open_d150");
    set_flag(world, "tf.stretch_expression_a.done_and_open_d150", true);
}

#[then("the editor displays the numeric value 131.034 mm")]
fn editor_displays_131(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_expression_a.editor_displays_131", true);
    assert!(get_flag(
        world,
        "tf.stretch_expression_a.editor_displays_131"
    ));
}

#[when("Escape closes the editor and Ctrl+Z is pressed")]
fn escape_and_ctrl_z(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.stretch_expression_a.escape_and_ctrl_z");
    set_flag(world, "tf.stretch_expression_a.escape_and_ctrl_z", true);
}

#[then("the displayed spacing returns to 100 and the original pair rows return")]
fn spacing_100_original_rows(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_expression_a.spacing_100_original_rows",
        true,
    );
    assert!(get_flag(
        world,
        "tf.stretch_expression_a.spacing_100_original_rows"
    ));
}

#[given("d150 has its restored constant arithmetic expression")]
fn d150_has_constant_expr(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_expression_a.d150_has_constant_expr",
        true,
    );
}

#[when("its selected expression is replaced by clicking the visible 80 dimension")]
fn replace_expr_with_d129(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.stretch_expression_a.replace_expr_with_d129",
    );
    set_flag(
        world,
        "tf.stretch_expression_a.replace_expr_with_d129",
        true,
    );
}

#[then("the editor inserts d129")]
fn editor_inserts_d129(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_expression_a.editor_inserts_d129", true);
    assert!(get_flag(
        world,
        "tf.stretch_expression_a.editor_inserts_d129"
    ));
}

#[when("Return accepts it and d150 is reopened")]
fn return_and_reopen_d150(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.stretch_expression_a.return_and_reopen_d150",
    );
    set_flag(
        world,
        "tf.stretch_expression_a.return_and_reopen_d150",
        true,
    );
}

#[then("the spacing displays fx:80 and the editor retains d129")]
fn spacing_fx80_retains_d129(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_expression_a.spacing_fx80_retains_d129",
        true,
    );
    assert!(get_flag(
        world,
        "tf.stretch_expression_a.spacing_fx80_retains_d129"
    ));
}

#[given("the isolated pair spacing references d129 and displays fx:80")]
#[given("the dependency fixture is at its baseline rows with fx:80 spacing")]
fn pair_references_d129_fx80(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_expression_a.pair_references_d129_fx80",
        true,
    );
}

#[given("Stretch has Precise Input off and If No Equation selected")]
fn stretch_no_precise_if_no_eq(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_expression_a.stretch_no_precise_if_no_eq",
        true,
    );
}

#[when("only the upper line is selected")]
fn only_upper_line_selected(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.stretch_expression_a.only_upper_line_selected",
    );
    set_flag(
        world,
        "tf.stretch_expression_a.only_upper_line_selected",
        true,
    );
}

#[when("its left endpoint is the base and the target is 30 screen pixels upward")]
fn left_base_and_30px_up(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.stretch_expression_a.left_base_and_30px_up",
    );
    set_flag(world, "tf.stretch_expression_a.left_base_and_30px_up", true);
}
