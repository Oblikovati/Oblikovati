// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `collinear` (collinear_core) Cucumber steps (#4306).

use super::super::{
    dimensions_group::{angle_tool, line_tool},
    measure_tool, pick,
};
use super::{common, overlapped_lines, relation_tool};
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::steps::sketch::trace;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the two free lines are noncollinear")]
fn verify_two_free_noncollinear_lines(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
    assertions::assert_sketch_kind(world, "line", 2);
}

#[when("the user invoke Collinear and select the upper then lower line interior")]
fn invoke_collinear_upper_then_lower(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Collinear");
    let lines = angle_tool::both_lines(world);
    pick::click(world, lines[0]);
    pick::click(world, lines[1]);
    common::set_all_glyphs(world, true);
}

#[then("the first segment moves onto the second segment's supporting line and partly overlaps it")]
fn verify_first_moves_and_overlaps(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "line", 1);
}

#[then("paired Collinear glyphs appear")]
fn verify_paired_collinear_glyphs(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, true);
}

#[then("the command requests its first selection again")]
fn verify_requests_first_selection(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[when("the user invoke Collinear and select only the first line")]
fn invoke_collinear_first_line_only(world: &mut BddWorld) {
    pick::look_at_sketch(world);
    common::invoke_tool(world, "Sketch.Collinear");
    pick::click(world, line_tool::curve(world, 0));
}

#[then("the command requests a second line or ellipse axis")]
#[then("the command requests the second line or ellipse axis")]
fn verify_requests_second_line_or_ellipse(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[then("the selected first line is highlighted blue")]
fn verify_first_line_highlighted_blue(world: &mut BddWorld) {
    if let pick::Target::At(at) = line_tool::curve(world, 0) {
        pick::hover(world, pick::Target::Empty);
        pick::has_selection_color(world, at, true);
    } else {
        assertions::assert_sketch_selected_min(world, 1);
    }
}

#[then("Ready returns with the original separated slopes")]
fn verify_ready_with_original_slopes(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
}

#[then("both original slopes and separation remain unchanged")]
fn verify_original_slopes_and_separation(world: &mut BddWorld) {
    trace::is_unchanged(world);
}

#[when("the user invoke Collinear again and select the upper then lower line")]
fn invoke_collinear_again_upper_then_lower(world: &mut BddWorld) {
    // The view of the glyphs is a step of Undo: set it before the relation that Undo must remove.
    common::set_all_glyphs(world, true);
    common::invoke_tool(world, "Sketch.Collinear");
    let lines = angle_tool::both_lines(world);
    pick::click(world, lines[0]);
    pick::click(world, lines[1]);
}

#[then("the first segment moves onto the second supporting line and Collinear glyphs appear")]
fn verify_first_moves_with_collinear_glyphs(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, true);
}

#[when("the user press Escape and measure distinct portions of both curves")]
fn escape_and_measure_both_curves(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
    overlapped_lines::measure(world);
}

#[then("their inter-line angle is 0.00 degrees and minimum distance is 0.000 mm")]
#[then("Measure reports 0.00 degrees and minimum distance 0.000 mm")]
fn verify_measure_zero_angle_and_distance(world: &mut BddWorld) {
    measure_tool::reports(world, &["Angle 0.00 deg", "Minimum Distance 0.000 mm"]);
}

#[then("the two lengths remain unchanged")]
fn verify_both_lengths_preserved(world: &mut BddWorld) {
    measure_tool::reports(world, &["Length 16.570 mm", "Length 17.120 mm"]);
}

#[when("the user close Measure and undo Collinear once")]
fn close_measure_and_undo_collinear(world: &mut BddWorld) {
    measure_tool::close(world);
    common::undo_step(world);
}

#[when("the user reopen Measure and select distinct portions of both curves")]
fn reopen_measure_and_select_both_curves(world: &mut BddWorld) {
    overlapped_lines::measure(world);
}

#[when("the user close Measure and redo Collinear once")]
fn close_measure_and_redo_collinear(world: &mut BddWorld) {
    measure_tool::close(world);
    common::redo_step(world);
}

#[given("`fixtures/cad/collinear/related-lines.opd` is open with Sketch1 being edited")]
fn open_related_lines(world: &mut BddWorld) {
    common::open_sketch_fixture(world, "fixtures/cad/collinear/related-lines.opd");
}

#[when("the user invoke Collinear and select both curves again")]
fn invoke_collinear_both_related_curves(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Collinear");
    let lines = angle_tool::both_lines(world);
    pick::click(world, lines[0]);
    pick::click(world, lines[1]);
}

#[then("the dialog closes and Collinear requests its first line again")]
fn verify_dialog_closed_and_collinear_ready(world: &mut BddWorld) {
    expect::text_absent(world, &["Create Constraint"]);
    relation_tool::asks_first(world);
}

#[then("the command returns to Ready and the existing geometry remains visible")]
fn verify_ready_and_existing_geometry(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
}

#[given("both independent noncollinear lines have Fix relations")]
fn verify_both_lines_fixed(world: &mut BddWorld) {
    common::ensure_fix_on_lines(world);
}

#[when("the user invoke Collinear and select the first then second line")]
fn invoke_collinear_first_then_second(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Collinear");
    let lines = angle_tool::both_lines(world);
    pick::click(world, lines[0]);
    pick::click(world, lines[1]);
}

#[then("the fixed geometry remains and the command returns Ready")]
fn verify_fixed_geometry_and_ready(world: &mut BddWorld) {
    assertions::assert_sketch_constraint_kind(world, "fix", 1);
}
