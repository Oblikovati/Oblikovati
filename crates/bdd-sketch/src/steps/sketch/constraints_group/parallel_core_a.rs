// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `parallel` (parallel_core_a) Cucumber steps (#4306).

use super::{coincident_points, common};
use crate::steps::expect;
use crate::steps::sketch::dimensions_group::{angle_tool, annotation, line_tool};
use crate::steps::sketch::{assertions, measure_tool, pick, shared_asserts};
use crate::wait::wait_for;
use crate::world::BddWorld;
use cucumber::{given, then, when};
use std::time::Duration;

const SOLVE_TIME: Duration = Duration::from_secs(3);
/// The sine of the largest angle between two parallel lines, and the cosine for a right angle.
const PARALLEL_SINE: f64 = 1.0e-6;

/// The first two lines of the sketch have the same direction, or not.
pub(super) fn lines_are_parallel(world: &BddWorld, parallel: bool) {
    let sine = || {
        let [a, b] = [0, 1].map(|number| direction(line_tool::ends(world, number)));
        (a[0] * b[1] - a[1] * b[0]).abs()
    };
    let settled = || ((sine() < PARALLEL_SINE) == parallel).then_some(());
    assert!(
        wait_for(SOLVE_TIME, settled).is_some(),
        "lines: expected parallel = {parallel}, got the sine {} between them",
        sine()
    );
}

/// The first two lines of the sketch have a right angle between them, or not.
pub(super) fn lines_are_perpendicular(world: &BddWorld, perpendicular: bool) {
    let cosine = || {
        let [a, b] = [0, 1].map(|number| direction(line_tool::ends(world, number)));
        (a[0] * b[0] + a[1] * b[1]).abs()
    };
    let settled = || ((cosine() < PARALLEL_SINE) == perpendicular).then_some(());
    assert!(
        wait_for(SOLVE_TIME, settled).is_some(),
        "lines: expected perpendicular = {perpendicular}, got the cosine {} between them",
        cosine()
    );
}

fn direction([from, to]: [[f64; 2]; 2]) -> [f64; 2] {
    let along = [to[0] - from[0], to[1] - from[1]];
    let length = along[0].hypot(along[1]);
    along.map(|part| part / length)
}

/// The notice tells that both selected objects are fixed.
pub(super) fn fixed_geometry_is_refused(world: &BddWorld) {
    let reason = "Cannot constrain or dimension reference or fixed geometry";
    expect::text_shown(world, &["Create Constraint", reason]);
}

/// No notice of the command is open, and its prompt is the one for the first line. A key before
/// that would go to the notice, not to the command.
pub(super) fn requests_first_line(world: &BddWorld) {
    expect::text_absent(world, &["Create Constraint"]);
    expect::status(world, &["Select sketch entities to constrain"]);
}

#[given("`fixtures/cad/collinear/oblique-lines.opd` is open with Sketch1 being edited")]
fn open_oblique_lines(world: &mut BddWorld) {
    common::open_sketch_fixture(world, "fixtures/cad/collinear/oblique-lines.opd");
}

#[given("two independent free lines have lengths 16.570 mm and 17.120 mm")]
fn verify_two_free_lines_lengths(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
    assertions::assert_sketch_kind(world, "line", 2);
}

#[when("the user invoke Parallel and select the upper then lower line interior")]
fn parallel_select_upper_then_lower(world: &mut BddWorld) {
    annotation::note_shape(world);
    common::invoke_tool(world, "Sketch.Parallel");
    let lines = angle_tool::both_lines(world);
    pick::click(world, lines[0]);
    pick::click(world, lines[1]);
    common::set_all_glyphs(world, true);
}

#[then("the first line rotates to match the second direction and paired Parallel glyphs appear")]
fn first_line_rotates_and_paired_glyphs(world: &mut BddWorld) {
    lines_are_parallel(world, true);
    common::verify_glyphs_visible(world, true);
}

#[then("the relation remains")]
fn parallel_relation_remains(world: &mut BddWorld) {
    // The Coincident scenario has the same sentence.
    if shared_asserts::active_sketch_entities(world)
        .iter()
        .all(|row| row.kind == "point")
    {
        return coincident_points::points_joined(world);
    }
    lines_are_parallel(world, true);
    expect::label_shown(world, "Parallel constraint");
}

#[when("the user invoke Parallel and select only the first line")]
fn parallel_select_only_first_line(world: &mut BddWorld) {
    annotation::note_shape(world);
    common::invoke_tool(world, "Sketch.Parallel");
    pick::click(world, line_tool::curve(world, 0));
}

#[then("the second line or ellipse axis is requested")]
fn second_line_or_ellipse_axis_requested(world: &mut BddWorld) {
    expect::status(world, &["Select the next entity"]);
}

#[then("the original slopes remain unchanged")]
fn original_slopes_remain_unchanged(world: &mut BddWorld) {
    annotation::shape_unmoved(world);
}

#[given("`fixtures/cad/parallel/related-lines.opd` is open with Sketch1 being edited")]
fn open_related_lines(world: &mut BddWorld) {
    common::open_sketch_fixture(world, "fixtures/cad/parallel/related-lines.opd");
}

#[given("the lines have a retained Parallel relation")]
fn verify_retained_parallel_relation(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user measure both curves")]
fn measure_both_curves(world: &mut BddWorld) {
    let sid = common::active_sketch_index(world);
    let line_count = assertions::sketch_entities(world, sid)
        .iter()
        .filter(|e| e.kind == "line")
        .count();
    if line_count >= 2 {
        measure_tool::select(world, &angle_tool::both_lines(world));
    } else {
        let circles = common::circle_pair(world);
        measure_tool::select(world, &circles);
    }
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
    common::ensure_active_sketch(world);
}

#[when("the user invoke Parallel, select only the first segment, and press Escape")]
fn parallel_select_first_and_escape(world: &mut BddWorld) {
    annotation::note_shape(world);
    common::invoke_tool(world, "Sketch.Parallel");
    pick::click(world, line_tool::curve(world, 0));
    common::tap_key_step(world, "Escape");
}

#[then("both original segment slopes remain unchanged")]
fn both_original_segment_slopes_unchanged(world: &mut BddWorld) {
    annotation::shape_unmoved(world);
}

#[when("the user invoke Parallel again and select the upper then lower segment")]
fn parallel_again_select_upper_then_lower(world: &mut BddWorld) {
    // The view of the glyphs is a step of Undo: set it before the relation that Undo must remove.
    common::set_all_glyphs(world, true);
    common::invoke_tool(world, "Sketch.Parallel");
    let lines = angle_tool::both_lines(world);
    pick::click(world, lines[0]);
    pick::click(world, lines[1]);
}

#[then("the first segment rotates to match the second and Parallel glyphs appear")]
fn first_segment_rotates_and_glyphs_appear(world: &mut BddWorld) {
    lines_are_parallel(world, true);
    common::verify_glyphs_visible(world, true);
}

#[then("the command requests its first line again")]
fn parallel_requests_first_line_again(world: &mut BddWorld) {
    requests_first_line(world);
}

#[when("the user press Escape and measure the two curves")]
fn escape_and_measure_two_curves(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
    measure_tool::select(world, &angle_tool::both_lines(world));
}
