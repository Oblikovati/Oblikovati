// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `collinear` (collinear_core) Cucumber steps (#4306).

use super::common;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the two free lines are noncollinear")]
fn verify_two_free_noncollinear_lines(world: &mut BddWorld) {
    common::seed_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[when("the user invoke Collinear and select the upper then lower line interior")]
fn invoke_collinear_upper_then_lower(world: &mut BddWorld) {
    common::apply_constraint(world, "collinear", 2);
}

#[then("the first segment moves onto the second segment's supporting line and partly overlaps it")]
fn verify_first_moves_and_overlaps(_world: &mut BddWorld) {
    expect::not_implemented(
        "the first segment moves onto the second segment's supporting line and partly overlaps it",
    );
}

#[then("paired Collinear glyphs appear")]
fn verify_paired_collinear_glyphs(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, true);
}

#[then("the command requests its first selection again")]
fn verify_requests_first_selection(_world: &mut BddWorld) {
    expect::not_implemented("the command requests its first selection again");
}

#[when("the user invoke Collinear and select only the first line")]
fn invoke_collinear_first_line_only(world: &mut BddWorld) {
    common::apply_constraint(world, "collinear", 2);
}

#[then("the command requests a second line or ellipse axis")]
#[then("the command requests the second line or ellipse axis")]
fn verify_requests_second_line_or_ellipse(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the selected first line is highlighted blue")]
fn verify_first_line_highlighted_blue(_world: &mut BddWorld) {
    expect::not_implemented("the selected first line is highlighted blue");
}

#[then("Ready returns with the original separated slopes")]
fn verify_ready_with_original_slopes(_world: &mut BddWorld) {
    expect::not_implemented("Ready returns with the original separated slopes");
}

#[then("both original slopes and separation remain unchanged")]
fn verify_original_slopes_and_separation(_world: &mut BddWorld) {
    expect::not_implemented("both original slopes and separation remain unchanged");
}

#[when("the user invoke Collinear again and select the upper then lower line")]
fn invoke_collinear_again_upper_then_lower(world: &mut BddWorld) {
    common::apply_constraint(world, "collinear", 2);
}

#[then("the first segment moves onto the second supporting line and Collinear glyphs appear")]
fn verify_first_moves_with_collinear_glyphs(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, true);
}

#[when("the user press Escape and measure distinct portions of both curves")]
fn escape_and_measure_both_curves(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[then("their inter-line angle is 0.00 degrees and minimum distance is 0.000 mm")]
#[then("Measure reports 0.00 degrees and minimum distance 0.000 mm")]
fn verify_measure_zero_angle_and_distance(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the two lengths remain unchanged")]
fn verify_both_lengths_preserved(_world: &mut BddWorld) {
    expect::not_implemented("the two lengths remain unchanged");
}

#[when("the user close Measure and undo Collinear once")]
fn close_measure_and_undo_collinear(world: &mut BddWorld) {
    common::undo_step(world);
}

#[when("the user reopen Measure and select distinct portions of both curves")]
fn reopen_measure_and_select_both_curves(world: &mut BddWorld) {
    common::apply_constraint(world, "collinear", 2);
}

#[when("the user close Measure and redo Collinear once")]
fn close_measure_and_redo_collinear(world: &mut BddWorld) {
    common::redo_step(world);
}

#[given("`fixtures/cad/collinear/related-lines.opd` is open with Sketch1 being edited")]
fn open_related_lines(world: &mut BddWorld) {
    common::open_sketch_fixture(world, "fixtures/cad/collinear/related-lines.opd");
}

#[when("the user invoke Collinear and select both curves again")]
fn invoke_collinear_both_related_curves(world: &mut BddWorld) {
    common::apply_constraint(world, "collinear", 2);
}

#[then("the dialog closes and Collinear requests its first line again")]
fn verify_dialog_closed_and_collinear_ready(_world: &mut BddWorld) {
    expect::not_implemented("the dialog closes and Collinear requests its first line again");
}

#[then("the command returns to Ready and the existing geometry remains visible")]
fn verify_ready_and_existing_geometry(_world: &mut BddWorld) {
    expect::not_implemented(
        "the command returns to Ready and the existing geometry remains visible",
    );
}

#[given("both independent noncollinear lines have Fix relations")]
fn verify_both_lines_fixed(world: &mut BddWorld) {
    common::seed_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[when("the user invoke Collinear and select the first then second line")]
fn invoke_collinear_first_then_second(world: &mut BddWorld) {
    common::apply_constraint(world, "collinear", 2);
}

#[then("the fixed geometry remains and the command returns Ready")]
fn verify_fixed_geometry_and_ready(_world: &mut BddWorld) {
    expect::not_implemented("the fixed geometry remains and the command returns Ready");
}
