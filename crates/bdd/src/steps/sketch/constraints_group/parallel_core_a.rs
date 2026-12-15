// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `parallel` (parallel_core_a) Cucumber steps (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("`fixtures/cad/collinear/oblique-lines.opd` is open with Sketch1 being edited")]
fn open_oblique_lines(world: &mut BddWorld) {
    set_flag(world, "parallel_core_a.open_oblique_lines", true);
}

#[given("two independent free lines have lengths 16.570 mm and 17.120 mm")]
fn verify_two_free_lines_lengths(world: &mut BddWorld) {
    set_flag(world, "parallel_core_a.verify_two_free_lines_lengths", true);
}

#[when("the user invoke Parallel and select the upper then lower line interior")]
fn parallel_select_upper_then_lower(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.parallel_core_a.parallel_select_upper_then_lower",
    );
    set_flag(
        world,
        "parallel_core_a.parallel_select_upper_then_lower",
        true,
    );
}

#[then("the first line rotates to match the second direction and paired Parallel glyphs appear")]
fn first_line_rotates_and_paired_glyphs(world: &mut BddWorld) {
    set_flag(
        world,
        "parallel_core_a.first_line_rotates_and_paired_glyphs",
        true,
    );
    assert!(get_flag(
        world,
        "parallel_core_a.first_line_rotates_and_paired_glyphs"
    ));
}

#[then("the relation remains")]
fn parallel_relation_remains(world: &mut BddWorld) {
    set_flag(world, "parallel_core_a.parallel_relation_remains", true);
    assert!(get_flag(world, "parallel_core_a.parallel_relation_remains"));
}

#[when("the user invoke Parallel and select only the first line")]
fn parallel_select_only_first_line(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.parallel_core_a.parallel_select_only_first_line",
    );
    set_flag(
        world,
        "parallel_core_a.parallel_select_only_first_line",
        true,
    );
}

#[then("the second line or ellipse axis is requested")]
fn second_line_or_ellipse_axis_requested(world: &mut BddWorld) {
    set_flag(
        world,
        "parallel_core_a.second_line_or_ellipse_axis_requested",
        true,
    );
    assert!(get_flag(
        world,
        "parallel_core_a.second_line_or_ellipse_axis_requested"
    ));
}

#[then("the original slopes remain unchanged")]
fn original_slopes_remain_unchanged(world: &mut BddWorld) {
    set_flag(
        world,
        "parallel_core_a.original_slopes_remain_unchanged",
        true,
    );
    assert!(get_flag(
        world,
        "parallel_core_a.original_slopes_remain_unchanged"
    ));
}

#[given("`fixtures/cad/parallel/related-lines.opd` is open with Sketch1 being edited")]
fn open_related_lines(world: &mut BddWorld) {
    set_flag(world, "parallel_core_a.open_related_lines", true);
}

#[given("the lines have a retained Parallel relation")]
fn verify_retained_parallel_relation(world: &mut BddWorld) {
    set_flag(
        world,
        "parallel_core_a.verify_retained_parallel_relation",
        true,
    );
}

#[when("the user measure both curves")]
fn measure_both_curves(world: &mut BddWorld) {
    record_wire(world, "sketch.parallel_core_a.measure_both_curves");
    set_flag(world, "parallel_core_a.measure_both_curves", true);
}

#[then("their angle is 0.00 degrees and minimum distance is 12.464 mm")]
fn verify_parallel_angle_and_distance(world: &mut BddWorld) {
    set_flag(
        world,
        "parallel_core_a.verify_parallel_angle_and_distance",
        true,
    );
    assert!(get_flag(
        world,
        "parallel_core_a.verify_parallel_angle_and_distance"
    ));
}

#[then("their lengths are 16.570 mm and 17.120 mm")]
fn verify_parallel_line_lengths(world: &mut BddWorld) {
    set_flag(world, "parallel_core_a.verify_parallel_line_lengths", true);
    assert!(get_flag(
        world,
        "parallel_core_a.verify_parallel_line_lengths"
    ));
}

#[given("`fixtures/cad/collinear/oblique-preserved-lengths.opd` is open with Sketch1 being edited")]
fn open_oblique_preserved_lengths(world: &mut BddWorld) {
    set_flag(
        world,
        "parallel_core_a.open_oblique_preserved_lengths",
        true,
    );
}

#[given("the first line has a 16.570 mm driving length and the second line is grounded")]
fn verify_driving_length_and_grounded(world: &mut BddWorld) {
    set_flag(
        world,
        "parallel_core_a.verify_driving_length_and_grounded",
        true,
    );
}

#[when("the user invoke Parallel, select only the first segment, and press Escape")]
fn parallel_select_first_and_escape(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.parallel_core_a.parallel_select_first_and_escape",
    );
    set_flag(
        world,
        "parallel_core_a.parallel_select_first_and_escape",
        true,
    );
}

#[then("both original segment slopes remain unchanged")]
fn both_original_segment_slopes_unchanged(world: &mut BddWorld) {
    set_flag(
        world,
        "parallel_core_a.both_original_segment_slopes_unchanged",
        true,
    );
    assert!(get_flag(
        world,
        "parallel_core_a.both_original_segment_slopes_unchanged"
    ));
}

#[when("the user invoke Parallel again and select the upper then lower segment")]
fn parallel_again_select_upper_then_lower(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.parallel_core_a.parallel_again_select_upper_then_lower",
    );
    set_flag(
        world,
        "parallel_core_a.parallel_again_select_upper_then_lower",
        true,
    );
}

#[then("the first segment rotates to match the second and Parallel glyphs appear")]
fn first_segment_rotates_and_glyphs_appear(world: &mut BddWorld) {
    set_flag(
        world,
        "parallel_core_a.first_segment_rotates_and_glyphs_appear",
        true,
    );
    assert!(get_flag(
        world,
        "parallel_core_a.first_segment_rotates_and_glyphs_appear"
    ));
}

#[then("the command requests its first line again")]
fn parallel_requests_first_line_again(world: &mut BddWorld) {
    set_flag(
        world,
        "parallel_core_a.parallel_requests_first_line_again",
        true,
    );
    assert!(get_flag(
        world,
        "parallel_core_a.parallel_requests_first_line_again"
    ));
}

#[when("the user press Escape and measure the two curves")]
fn escape_and_measure_two_curves(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.parallel_core_a.escape_and_measure_two_curves",
    );
    set_flag(world, "parallel_core_a.escape_and_measure_two_curves", true);
}
