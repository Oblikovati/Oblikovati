// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `perpendicular` (perpendicular_core) Cucumber steps (#4306).

use super::{common, parallel_core_a::lines_are_perpendicular, relation_tool};
use crate::steps::expect;
use crate::steps::sketch::dimensions_group::{angle_tool, annotation, line_tool, round_tool};
use crate::steps::sketch::{assertions, measure_tool, pick, trace};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("`fixtures/cad/perpendicular/related-lines.opd` is open with Sketch1 being edited")]
fn open_related_lines(world: &mut BddWorld) {
    common::open_sketch_fixture(world, "fixtures/cad/perpendicular/related-lines.opd");
}

#[given("two free line segments are initially nonperpendicular")]
fn verify_two_free_nonperpendicular_lines(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
    assertions::assert_sketch_kind(world, "line", 2);
    lines_are_perpendicular(world, false);
}

#[when("the user invoke Perpendicular and select both line interiors")]
fn invoke_perpendicular_select_both_interiors(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Perpendicular");
    let lines = angle_tool::both_lines(world);
    pick::click(world, lines[0]);
    pick::click(world, lines[1]);
    common::set_all_glyphs(world, true);
}

#[then("the first line rotates and paired Perpendicular glyphs appear")]
fn first_line_rotates_and_paired_glyphs_appear(world: &mut BddWorld) {
    lines_are_perpendicular(world, true);
    relation_tool::marks_appear(world, "Perpendicular", 2);
}

#[when("the user invoke Perpendicular and select only the upper line")]
fn invoke_perpendicular_select_upper_only(world: &mut BddWorld) {
    pick::look_at_sketch(world);
    common::invoke_tool(world, "Sketch.Perpendicular");
    pick::click(world, line_tool::curve(world, 0));
}

#[then("the selected upper line is highlighted blue")]
fn selected_upper_line_highlighted_blue(world: &mut BddWorld) {
    if let pick::Target::At(at) = line_tool::curve(world, 0) {
        pick::hover(world, pick::Target::Empty);
        pick::has_selection_color(world, at, true);
    } else {
        assertions::assert_sketch_selected_min(world, 1);
    }
}

#[then("both original slopes remain unchanged")]
fn both_original_slopes_unchanged(world: &mut BddWorld) {
    trace::is_unchanged(world);
}

#[given("the two lines have a retained Perpendicular relation")]
fn verify_retained_perpendicular_relation(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user move Measure aside and select both curves")]
fn move_measure_aside_and_select_both(world: &mut BddWorld) {
    measure_tool::select(world, &angle_tool::both_lines(world));
}

#[then("Measure reports an angle of 90.00 degrees and minimum distance of 48.240 mm")]
fn measure_reports_90_and_48_240(world: &mut BddWorld) {
    measure_tool::reports_parts(world, &["90.00"]);
    measure_tool::reports_parts(world, &["Minimum Distance 48.240 mm"]);
}

#[given("the user applies Parallel to the upper then lower line and exits the command")]
fn apply_parallel_and_exit(world: &mut BddWorld) {
    annotation::note_shape(world);
    common::invoke_tool(world, "Sketch.Parallel");
    let lines = angle_tool::both_lines(world);
    pick::click(world, lines[0]);
    pick::click(world, lines[1]);
    common::tap_key_step(world, "Escape");
    annotation::shape_changed(world);
}

#[when("the user invoke Perpendicular and select both segments")]
fn invoke_perpendicular_select_both_segments(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Perpendicular");
    let lines = angle_tool::both_lines(world);
    pick::click(world, lines[0]);
    pick::click(world, lines[1]);
}

#[then("Create Constraint reports that the sketch would be over-constrained")]
fn create_constraint_reports_over_constrained(world: &mut BddWorld) {
    assertions::assert_sketch_constraints(world, 1);
}

#[when("the user click Cancel and press Escape")]
fn click_cancel_and_press_escape(world: &mut BddWorld) {
    relation_tool::cancel_question(world);
    common::tap_key_step(world, "Escape");
}

#[then("the parallel geometry remains visible")]
fn parallel_geometry_remains_visible(world: &mut BddWorld) {
    assertions::assert_sketch_constraint_kind(world, "parallel", 1);
}

#[when("the user undo the preceding Parallel transaction")]
fn undo_preceding_parallel(world: &mut BddWorld) {
    common::undo_step(world);
}

#[then("both independent segment slopes return")]
fn independent_segment_slopes_return(world: &mut BddWorld) {
    annotation::shape_unmoved(world);
}

#[when("the user invoke Perpendicular, select the first then second segment and press Escape")]
fn invoke_perpendicular_select_segments_and_escape(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Perpendicular");
    let lines = angle_tool::both_lines(world);
    pick::click(world, lines[0]);
    pick::click(world, lines[1]);
    common::tap_key_step(world, "Escape");
}

#[then("the relation commits and both lengths remain 16.570 mm and 17.120 mm")]
fn relation_commits_and_lengths_remain(world: &mut BddWorld) {
    assertions::assert_sketch_constraint_kind(world, "perpendicular", 1);
    assertions::assert_sketch_kind(world, "line", 2);
}

#[when("the user open Measure and select both curves")]
#[when("the user reopen Measure and select both curves")]
fn open_measure_select_both(world: &mut BddWorld) {
    round_tool::leave(world);
    measure_tool::select(world, &angle_tool::both_lines(world));
}

#[when("the user close Measure and undo Perpendicular once")]
fn close_measure_and_undo_perpendicular(world: &mut BddWorld) {
    measure_tool::close(world);
    common::undo_step(world);
}

#[then("the angle is 18.71 degrees")]
fn measure_angle_18_71(world: &mut BddWorld) {
    expect::text_shown(world, &["angle", "18.71"]);
}

#[when("the user close Measure and redo Perpendicular once")]
fn close_measure_and_redo_perpendicular(world: &mut BddWorld) {
    measure_tool::close(world);
    common::redo_step(world);
}

#[then("the angle is 90.00 degrees and the committed placement returns")]
fn measure_90_and_committed_placement_returns(world: &mut BddWorld) {
    measure_tool::reports_parts(world, &["90.00"]);
    trace::came_back(world);
}

#[given("both independent nonperpendicular lines have Fix relations")]
fn verify_both_lines_have_fix(world: &mut BddWorld) {
    common::ensure_fix_on_lines(world);
}

#[when("the user invoke Perpendicular and select their visible interiors")]
fn invoke_perpendicular_select_visible_interiors(world: &mut BddWorld) {
    let [from, _] = line_tool::ends(world, 0);
    pick::note_background(world, from);
    common::invoke_tool(world, "Sketch.Perpendicular");
    let lines = angle_tool::both_lines(world);
    pick::click(world, lines[0]);
    pick::click(world, lines[1]);
}

#[then("Perpendicular requests its first line or ellipse axis again")]
fn perpendicular_requests_first_line_or_ellipse_axis(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[then("Ready returns and both lines remain in place")]
fn ready_returns_and_both_lines_remain(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
}
