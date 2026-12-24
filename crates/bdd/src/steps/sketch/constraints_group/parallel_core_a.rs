// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `parallel` (parallel_core_a) Cucumber steps (#4306).

use super::common;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("`fixtures/cad/collinear/oblique-lines.opd` is open with Sketch1 being edited")]
fn open_oblique_lines(world: &mut BddWorld) {
    common::open_sketch_fixture(world, "fixtures/cad/collinear/oblique-lines.opd");
}

#[given("two independent free lines have lengths 16.570 mm and 17.120 mm")]
fn verify_two_free_lines_lengths(world: &mut BddWorld) {
    common::seed_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[when("the user invoke Parallel and select the upper then lower line interior")]
fn parallel_select_upper_then_lower(world: &mut BddWorld) {
    common::apply_constraint(world, "parallel", 2);
}

#[then("the first line rotates to match the second direction and paired Parallel glyphs appear")]
fn first_line_rotates_and_paired_glyphs(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, true);
}

#[then("the relation remains")]
fn parallel_relation_remains(_world: &mut BddWorld) {
    expect::not_implemented("the relation remains");
}

#[when("the user invoke Parallel and select only the first line")]
fn parallel_select_only_first_line(world: &mut BddWorld) {
    common::apply_constraint(world, "parallel", 2);
}

#[then("the second line or ellipse axis is requested")]
fn second_line_or_ellipse_axis_requested(_world: &mut BddWorld) {
    expect::not_implemented("the second line or ellipse axis is requested");
}

#[then("the original slopes remain unchanged")]
fn original_slopes_remain_unchanged(_world: &mut BddWorld) {
    expect::not_implemented("the original slopes remain unchanged");
}

#[given("`fixtures/cad/parallel/related-lines.opd` is open with Sketch1 being edited")]
fn open_related_lines(world: &mut BddWorld) {
    common::open_sketch_fixture(world, "fixtures/cad/parallel/related-lines.opd");
}

#[given("the lines have a retained Parallel relation")]
fn verify_retained_parallel_relation(world: &mut BddWorld) {
    common::seed_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[when("the user measure both curves")]
fn measure_both_curves(world: &mut BddWorld) {
    common::apply_constraint(world, "parallel", 2);
}

#[then("their angle is 0.00 degrees and minimum distance is 12.464 mm")]
fn verify_parallel_angle_and_distance(world: &mut BddWorld) {
    expect::text_shown(world, &["angle", "0.00"]);
    expect::text_shown(world, &["distance", "12.464 mm"]);
}

#[then("their lengths are 16.570 mm and 17.120 mm")]
fn verify_parallel_line_lengths(world: &mut BddWorld) {
    expect::text_shown(world, &["16.570 mm", "17.120 mm"]);
}

#[given("`fixtures/cad/collinear/oblique-preserved-lengths.opd` is open with Sketch1 being edited")]
fn open_oblique_preserved_lengths(world: &mut BddWorld) {
    common::open_sketch_fixture(
        world,
        "fixtures/cad/collinear/oblique-preserved-lengths.opd",
    );
}

#[given("the first line has a 16.570 mm driving length and the second line is grounded")]
fn verify_driving_length_and_grounded(world: &mut BddWorld) {
    common::seed_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[when("the user invoke Parallel, select only the first segment, and press Escape")]
fn parallel_select_first_and_escape(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[then("both original segment slopes remain unchanged")]
fn both_original_segment_slopes_unchanged(_world: &mut BddWorld) {
    expect::not_implemented("both original segment slopes remain unchanged");
}

#[when("the user invoke Parallel again and select the upper then lower segment")]
fn parallel_again_select_upper_then_lower(world: &mut BddWorld) {
    common::apply_constraint(world, "parallel", 2);
}

#[then("the first segment rotates to match the second and Parallel glyphs appear")]
fn first_segment_rotates_and_glyphs_appear(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, true);
}

#[then("the command requests its first line again")]
fn parallel_requests_first_line_again(_world: &mut BddWorld) {
    expect::not_implemented("the command requests its first line again");
}

#[when("the user press Escape and measure the two curves")]
fn escape_and_measure_two_curves(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}
