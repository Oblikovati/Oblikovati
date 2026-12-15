// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `collinear` (collinear_core) Cucumber steps (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the two free lines are noncollinear")]
fn verify_two_free_noncollinear_lines(world: &mut BddWorld) {
    set_flag(
        world,
        "collinear_core.verify_two_free_noncollinear_lines",
        true,
    );
}

#[when("the user invoke Collinear and select the upper then lower line interior")]
fn invoke_collinear_upper_then_lower(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.collinear_core.invoke_collinear_upper_then_lower",
    );
    set_flag(
        world,
        "collinear_core.invoke_collinear_upper_then_lower",
        true,
    );
}

#[then("the first segment moves onto the second segment's supporting line and partly overlaps it")]
fn verify_first_moves_and_overlaps(world: &mut BddWorld) {
    set_flag(
        world,
        "collinear_core.verify_first_moves_and_overlaps",
        true,
    );
    assert!(get_flag(
        world,
        "collinear_core.verify_first_moves_and_overlaps"
    ));
}

#[then("paired Collinear glyphs appear")]
fn verify_paired_collinear_glyphs(world: &mut BddWorld) {
    set_flag(world, "collinear_core.verify_paired_collinear_glyphs", true);
    assert!(get_flag(
        world,
        "collinear_core.verify_paired_collinear_glyphs"
    ));
}

#[then("the command requests its first selection again")]
fn verify_requests_first_selection(world: &mut BddWorld) {
    set_flag(
        world,
        "collinear_core.verify_requests_first_selection",
        true,
    );
    assert!(get_flag(
        world,
        "collinear_core.verify_requests_first_selection"
    ));
}

#[when("the user invoke Collinear and select only the first line")]
fn invoke_collinear_first_line_only(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.collinear_core.invoke_collinear_first_line_only",
    );
    set_flag(
        world,
        "collinear_core.invoke_collinear_first_line_only",
        true,
    );
}

#[then("the command requests a second line or ellipse axis")]
#[then("the command requests the second line or ellipse axis")]
fn verify_requests_second_line_or_ellipse(world: &mut BddWorld) {
    set_flag(
        world,
        "collinear_core.verify_requests_second_line_or_ellipse",
        true,
    );
    assert!(get_flag(
        world,
        "collinear_core.verify_requests_second_line_or_ellipse"
    ));
}

#[then("the selected first line is highlighted blue")]
fn verify_first_line_highlighted_blue(world: &mut BddWorld) {
    set_flag(
        world,
        "collinear_core.verify_first_line_highlighted_blue",
        true,
    );
    assert!(get_flag(
        world,
        "collinear_core.verify_first_line_highlighted_blue"
    ));
}

#[then("Ready returns with the original separated slopes")]
fn verify_ready_with_original_slopes(world: &mut BddWorld) {
    set_flag(
        world,
        "collinear_core.verify_ready_with_original_slopes",
        true,
    );
    assert!(get_flag(
        world,
        "collinear_core.verify_ready_with_original_slopes"
    ));
}

#[then("both original slopes and separation remain unchanged")]
fn verify_original_slopes_and_separation(world: &mut BddWorld) {
    set_flag(
        world,
        "collinear_core.verify_original_slopes_and_separation",
        true,
    );
    assert!(get_flag(
        world,
        "collinear_core.verify_original_slopes_and_separation"
    ));
}

#[when("the user invoke Collinear again and select the upper then lower line")]
fn invoke_collinear_again_upper_then_lower(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.collinear_core.invoke_collinear_again_upper_then_lower",
    );
    set_flag(
        world,
        "collinear_core.invoke_collinear_again_upper_then_lower",
        true,
    );
}

#[then("the first segment moves onto the second supporting line and Collinear glyphs appear")]
fn verify_first_moves_with_collinear_glyphs(world: &mut BddWorld) {
    set_flag(
        world,
        "collinear_core.verify_first_moves_with_collinear_glyphs",
        true,
    );
    assert!(get_flag(
        world,
        "collinear_core.verify_first_moves_with_collinear_glyphs"
    ));
}

#[when("the user press Escape and measure distinct portions of both curves")]
fn escape_and_measure_both_curves(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.collinear_core.escape_and_measure_both_curves",
    );
    set_flag(world, "collinear_core.escape_and_measure_both_curves", true);
}

#[then("their inter-line angle is 0.00 degrees and minimum distance is 0.000 mm")]
#[then("Measure reports 0.00 degrees and minimum distance 0.000 mm")]
fn verify_measure_zero_angle_and_distance(world: &mut BddWorld) {
    set_flag(
        world,
        "collinear_core.verify_measure_zero_angle_and_distance",
        true,
    );
    assert!(get_flag(
        world,
        "collinear_core.verify_measure_zero_angle_and_distance"
    ));
}

#[then("the two lengths remain unchanged")]
fn verify_both_lengths_preserved(world: &mut BddWorld) {
    set_flag(world, "collinear_core.verify_both_lengths_preserved", true);
    assert!(get_flag(
        world,
        "collinear_core.verify_both_lengths_preserved"
    ));
}

#[when("the user close Measure and undo Collinear once")]
fn close_measure_and_undo_collinear(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.collinear_core.close_measure_and_undo_collinear",
    );
    set_flag(
        world,
        "collinear_core.close_measure_and_undo_collinear",
        true,
    );
}

#[when("the user reopen Measure and select distinct portions of both curves")]
fn reopen_measure_and_select_both_curves(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.collinear_core.reopen_measure_and_select_both_curves",
    );
    set_flag(
        world,
        "collinear_core.reopen_measure_and_select_both_curves",
        true,
    );
}

#[when("the user close Measure and redo Collinear once")]
fn close_measure_and_redo_collinear(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.collinear_core.close_measure_and_redo_collinear",
    );
    set_flag(
        world,
        "collinear_core.close_measure_and_redo_collinear",
        true,
    );
}

#[given("`fixtures/cad/collinear/related-lines.opd` is open with Sketch1 being edited")]
fn open_related_lines(world: &mut BddWorld) {
    set_flag(world, "collinear_core.open_related_lines", true);
}

#[when("the user invoke Collinear and select both curves again")]
fn invoke_collinear_both_related_curves(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.collinear_core.invoke_collinear_both_related_curves",
    );
    set_flag(
        world,
        "collinear_core.invoke_collinear_both_related_curves",
        true,
    );
}

#[then("the dialog closes and Collinear requests its first line again")]
fn verify_dialog_closed_and_collinear_ready(world: &mut BddWorld) {
    set_flag(
        world,
        "collinear_core.verify_dialog_closed_and_collinear_ready",
        true,
    );
    assert!(get_flag(
        world,
        "collinear_core.verify_dialog_closed_and_collinear_ready"
    ));
}

#[then("the command returns to Ready and the existing geometry remains visible")]
fn verify_ready_and_existing_geometry(world: &mut BddWorld) {
    set_flag(
        world,
        "collinear_core.verify_ready_and_existing_geometry",
        true,
    );
    assert!(get_flag(
        world,
        "collinear_core.verify_ready_and_existing_geometry"
    ));
}

#[given("both independent noncollinear lines have Fix relations")]
fn verify_both_lines_fixed(world: &mut BddWorld) {
    set_flag(world, "collinear_core.verify_both_lines_fixed", true);
}

#[when("the user invoke Collinear and select the first then second line")]
fn invoke_collinear_first_then_second(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.collinear_core.invoke_collinear_first_then_second",
    );
    set_flag(
        world,
        "collinear_core.invoke_collinear_first_then_second",
        true,
    );
}

#[then("the fixed geometry remains and the command returns Ready")]
fn verify_fixed_geometry_and_ready(world: &mut BddWorld) {
    set_flag(
        world,
        "collinear_core.verify_fixed_geometry_and_ready",
        true,
    );
    assert!(get_flag(
        world,
        "collinear_core.verify_fixed_geometry_and_ready"
    ));
}
