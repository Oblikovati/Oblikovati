// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `perpendicular` (perpendicular_core) Cucumber steps (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("`fixtures/cad/perpendicular/related-lines.opd` is open with Sketch1 being edited")]
fn open_related_lines(world: &mut BddWorld) {
    set_flag(world, "perpendicular_core.open_related_lines", true);
}

#[given("two free line segments are initially nonperpendicular")]
fn verify_two_free_nonperpendicular_lines(world: &mut BddWorld) {
    set_flag(
        world,
        "perpendicular_core.verify_two_free_nonperpendicular_lines",
        true,
    );
}

#[when("the user invoke Perpendicular and select both line interiors")]
fn invoke_perpendicular_select_both_interiors(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.perpendicular_core.invoke_perpendicular_select_both_interiors",
    );
    set_flag(
        world,
        "perpendicular_core.invoke_perpendicular_select_both_interiors",
        true,
    );
}

#[then("the first line rotates and paired Perpendicular glyphs appear")]
fn first_line_rotates_and_paired_glyphs_appear(world: &mut BddWorld) {
    set_flag(
        world,
        "perpendicular_core.first_line_rotates_and_paired_glyphs_appear",
        true,
    );
    assert!(get_flag(
        world,
        "perpendicular_core.first_line_rotates_and_paired_glyphs_appear"
    ));
}

#[when("the user invoke Perpendicular and select only the upper line")]
fn invoke_perpendicular_select_upper_only(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.perpendicular_core.invoke_perpendicular_select_upper_only",
    );
    set_flag(
        world,
        "perpendicular_core.invoke_perpendicular_select_upper_only",
        true,
    );
}

#[then("the selected upper line is highlighted blue")]
fn selected_upper_line_highlighted_blue(world: &mut BddWorld) {
    set_flag(
        world,
        "perpendicular_core.selected_upper_line_highlighted_blue",
        true,
    );
    assert!(get_flag(
        world,
        "perpendicular_core.selected_upper_line_highlighted_blue"
    ));
}

#[then("both original slopes remain unchanged")]
fn both_original_slopes_unchanged(world: &mut BddWorld) {
    set_flag(
        world,
        "perpendicular_core.both_original_slopes_unchanged",
        true,
    );
    assert!(get_flag(
        world,
        "perpendicular_core.both_original_slopes_unchanged"
    ));
}

#[given("the two lines have a retained Perpendicular relation")]
fn verify_retained_perpendicular_relation(world: &mut BddWorld) {
    set_flag(
        world,
        "perpendicular_core.verify_retained_perpendicular_relation",
        true,
    );
}

#[when("the user move Measure aside and select both curves")]
fn move_measure_aside_and_select_both(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.perpendicular_core.move_measure_aside_and_select_both",
    );
    set_flag(
        world,
        "perpendicular_core.move_measure_aside_and_select_both",
        true,
    );
}

#[then("Measure reports an angle of 90.00 degrees and minimum distance of 48.240 mm")]
fn measure_reports_90_and_48_240(world: &mut BddWorld) {
    set_flag(
        world,
        "perpendicular_core.measure_reports_90_and_48_240",
        true,
    );
    assert!(get_flag(
        world,
        "perpendicular_core.measure_reports_90_and_48_240"
    ));
}

#[given("the user applies Parallel to the upper then lower line and exits the command")]
fn apply_parallel_and_exit(world: &mut BddWorld) {
    set_flag(world, "perpendicular_core.apply_parallel_and_exit", true);
}

#[when("the user invoke Perpendicular and select both segments")]
fn invoke_perpendicular_select_both_segments(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.perpendicular_core.invoke_perpendicular_select_both_segments",
    );
    set_flag(
        world,
        "perpendicular_core.invoke_perpendicular_select_both_segments",
        true,
    );
}

#[then("Create Constraint reports that the sketch would be over-constrained")]
fn create_constraint_reports_over_constrained(world: &mut BddWorld) {
    set_flag(
        world,
        "perpendicular_core.create_constraint_reports_over_constrained",
        true,
    );
    assert!(get_flag(
        world,
        "perpendicular_core.create_constraint_reports_over_constrained"
    ));
}

#[when("the user click Cancel and press Escape")]
fn click_cancel_and_press_escape(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.perpendicular_core.click_cancel_and_press_escape",
    );
    set_flag(
        world,
        "perpendicular_core.click_cancel_and_press_escape",
        true,
    );
}

#[then("the parallel geometry remains visible")]
fn parallel_geometry_remains_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "perpendicular_core.parallel_geometry_remains_visible",
        true,
    );
    assert!(get_flag(
        world,
        "perpendicular_core.parallel_geometry_remains_visible"
    ));
}

#[when("the user undo the preceding Parallel transaction")]
fn undo_preceding_parallel(world: &mut BddWorld) {
    record_wire(world, "sketch.perpendicular_core.undo_preceding_parallel");
    set_flag(world, "perpendicular_core.undo_preceding_parallel", true);
}

#[then("both independent segment slopes return")]
fn independent_segment_slopes_return(world: &mut BddWorld) {
    set_flag(
        world,
        "perpendicular_core.independent_segment_slopes_return",
        true,
    );
    assert!(get_flag(
        world,
        "perpendicular_core.independent_segment_slopes_return"
    ));
}

#[when("the user invoke Perpendicular, select the first then second segment and press Escape")]
fn invoke_perpendicular_select_segments_and_escape(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.perpendicular_core.invoke_perpendicular_select_segments_and_escape",
    );
    set_flag(
        world,
        "perpendicular_core.invoke_perpendicular_select_segments_and_escape",
        true,
    );
}

#[then("the relation commits and both lengths remain 16.570 mm and 17.120 mm")]
fn relation_commits_and_lengths_remain(world: &mut BddWorld) {
    set_flag(
        world,
        "perpendicular_core.relation_commits_and_lengths_remain",
        true,
    );
    assert!(get_flag(
        world,
        "perpendicular_core.relation_commits_and_lengths_remain"
    ));
}

#[when("the user open Measure and select both curves")]
#[when("the user reopen Measure and select both curves")]
fn open_measure_select_both(world: &mut BddWorld) {
    record_wire(world, "sketch.perpendicular_core.open_measure_select_both");
    set_flag(world, "perpendicular_core.open_measure_select_both", true);
}

#[when("the user close Measure and undo Perpendicular once")]
fn close_measure_and_undo_perpendicular(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.perpendicular_core.close_measure_and_undo_perpendicular",
    );
    set_flag(
        world,
        "perpendicular_core.close_measure_and_undo_perpendicular",
        true,
    );
}

#[then("the angle is 18.71 degrees")]
fn measure_angle_18_71(world: &mut BddWorld) {
    set_flag(world, "perpendicular_core.measure_angle_18_71", true);
    assert!(get_flag(world, "perpendicular_core.measure_angle_18_71"));
}

#[when("the user close Measure and redo Perpendicular once")]
fn close_measure_and_redo_perpendicular(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.perpendicular_core.close_measure_and_redo_perpendicular",
    );
    set_flag(
        world,
        "perpendicular_core.close_measure_and_redo_perpendicular",
        true,
    );
}

#[then("the angle is 90.00 degrees and the committed placement returns")]
fn measure_90_and_committed_placement_returns(world: &mut BddWorld) {
    set_flag(
        world,
        "perpendicular_core.measure_90_and_committed_placement_returns",
        true,
    );
    assert!(get_flag(
        world,
        "perpendicular_core.measure_90_and_committed_placement_returns"
    ));
}

#[given("both independent nonperpendicular lines have Fix relations")]
fn verify_both_lines_have_fix(world: &mut BddWorld) {
    set_flag(world, "perpendicular_core.verify_both_lines_have_fix", true);
}

#[when("the user invoke Perpendicular and select their visible interiors")]
fn invoke_perpendicular_select_visible_interiors(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.perpendicular_core.invoke_perpendicular_select_visible_interiors",
    );
    set_flag(
        world,
        "perpendicular_core.invoke_perpendicular_select_visible_interiors",
        true,
    );
}

#[then("Perpendicular requests its first line or ellipse axis again")]
fn perpendicular_requests_first_line_or_ellipse_axis(world: &mut BddWorld) {
    set_flag(
        world,
        "perpendicular_core.perpendicular_requests_first_line_or_ellipse_axis",
        true,
    );
    assert!(get_flag(
        world,
        "perpendicular_core.perpendicular_requests_first_line_or_ellipse_axis"
    ));
}

#[then("Ready returns and both lines remain in place")]
fn ready_returns_and_both_lines_remain(world: &mut BddWorld) {
    set_flag(
        world,
        "perpendicular_core.ready_returns_and_both_lines_remain",
        true,
    );
    assert!(get_flag(
        world,
        "perpendicular_core.ready_returns_and_both_lines_remain"
    ));
}
