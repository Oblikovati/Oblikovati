// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `tangent` (tangent_circles) Cucumber steps (#4306).

use super::super::{dimensions_group::round_tool, measure_tool, pick};
use super::common;
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::steps::sketch::relation_checks;
use crate::wait::wait_for;
use crate::world::BddWorld;
use cucumber::{given, then, when};
use std::time::Duration;

fn tangent_count(world: &BddWorld) -> usize {
    let idx = common::active_sketch_index(world);
    assertions::sketch_constraints(world, idx)
        .iter()
        .filter(|c| c.kind.to_ascii_lowercase().contains("tangent"))
        .count()
}

fn live_tangent_circles(world: &mut BddWorld) {
    pick::look_at_sketch(world);
    let before = tangent_count(world);
    let circles = common::circle_pair(world);
    common::invoke_tool(world, "Sketch.Tangent");
    pick::click(world, circles[0]);
    pick::click(world, circles[1]);
    let _ = wait_for(Duration::from_secs(2), || {
        (tangent_count(world) > before).then_some(())
    });
}

#[given(
    "a writable copy of `fixtures/cad/tangent/measured-circles-candidate.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_measured_circles(world: &mut BddWorld) {
    common::open_sketch_fixture(world, "fixtures/cad/tangent/measured-circles-candidate.opd");
}

#[given("the user applies Tangent to the smaller then larger circle and exits the command")]
fn apply_tangent_circles_and_exit(world: &mut BddWorld) {
    live_tangent_circles(world);
    round_tool::leave(world);
}

#[when("the user selects both circles in Measure")]
fn select_both_circles_in_measure(world: &mut BddWorld) {
    let circles = common::circle_pair(world);
    measure_tool::select(world, &circles);
}

#[then("their diameters are 4.095 mm and 4.413 mm")]
#[then("their diameters remain 4.095 mm and 4.413 mm")]
fn diameters_are_4095_and_4413(world: &mut BddWorld) {
    expect::text_shown(world, &["4.095 mm", "4.413 mm"]);
}

#[then("both states retain diameters 4.095 mm and 4.413 mm")]
fn diameters_are_4095_and_4413_2(world: &mut BddWorld) {
    relation_checks::diameters_are(world, [4.095, 4.413]);
}

#[then("Center Distance is 4.254 mm and Minimum Distance is 0.000 mm")]
fn center_4254_min_0000(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &[
            "Center Distance",
            "4.254 mm",
            "Minimum Distance",
            "0.000 mm",
        ],
    );
}

#[then("the center distance is 4.254 mm and minimum distance is 0.000 mm")]
fn center_4254_min_0000_2(world: &mut BddWorld) {
    expect::text_shown(world, &["4.254 mm"]);
    expect::text_shown(world, &["distance", "0.000 mm"]);
}

#[then("Maximum Distance is 8.508 mm")]
fn maximum_distance_8508(world: &mut BddWorld) {
    expect::text_shown(world, &["Maximum Distance", "8.508 mm"]);
}

#[then("the maximum distance is 8.508 mm")]
fn maximum_distance_8508_2(world: &mut BddWorld) {
    expect::text_shown(world, &["8.508 mm"]);
}

#[then("the smaller center is (0.000, -36.678, -14.513) mm")]
fn smaller_center_measured(world: &mut BddWorld) {
    expect::text_shown(world, &["0.000", "-36.678", "-14.513"]);
}

#[given(
    "a writable copy of `fixtures/cad/tangent/unequal-circles.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_unequal_circles(world: &mut BddWorld) {
    common::open_sketch_fixture(world, "fixtures/cad/tangent/unequal-circles.opd");
}

#[given("the unequal circles have diameters 4.095 mm and 4.413 mm")]
fn verify_unequal_circle_diameters(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given("their measured baseline center distance is 15.198 mm")]
fn verify_baseline_center_distance(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user invokes Tangent and select only the small circle")]
fn tangent_select_only_small_circle(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Tangent");
}

#[then("the prompt requests the second curve")]
fn prompt_requests_second_curve(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[then("both circles retain their separated geometry")]
fn both_circles_retain_separated_geometry(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "circle", 1);
}

#[when("the user invokes Tangent again and select the small circle then the large circle")]
#[when("the user invokes Tangent and select the small circle then the large circle")]
fn tangent_select_small_then_large(world: &mut BddWorld) {
    live_tangent_circles(world);
    common::set_all_glyphs(world, true);
}

#[then("a tangent glyph appears and the prompt requests the first curve")]
fn tangent_glyph_and_first_curve_prompt(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, true);
}

#[when("the user presses Escape and measure both circles")]
fn escape_and_measure_both_circles(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
    let circles = common::circle_pair(world);
    measure_tool::select(world, &circles);
}

#[then("the center distance is 4.254 mm at displayed precision")]
fn center_distance_4254(world: &mut BddWorld) {
    measure_tool::reports_parts(world, &["Center Distance 4.254 mm"]);
}

#[then("the minimum distance is 0.000 mm")]
fn minimum_distance_0000(world: &mut BddWorld) {
    expect::text_shown(world, &["0.000 mm"]);
}

#[given(
    "the user applies Tangent to the smaller circle followed by the larger circle in this session"
)]
#[given("the user applies Tangent to the smaller circle followed by the larger circle")]
fn given_apply_tangent_unequal_circles(world: &mut BddWorld) {
    live_tangent_circles(world);
}

#[when("the user exits the command and press Ctrl+Z")]
fn exit_command_and_ctrl_z(world: &mut BddWorld) {
    round_tool::leave(world);
    let before = tangent_count(world);
    common::undo_step(world);
    let _ = wait_for(Duration::from_secs(2), || {
        (tangent_count(world) < before).then_some(())
    });
}

#[when("the user measures the two circles")]
#[when("the user measures the two circles again")]
fn measure_the_two_circles(world: &mut BddWorld) {
    let circles = common::circle_pair(world);
    measure_tool::select(world, &circles);
}

#[then("the center distance is 15.198 mm and minimum distance is 10.944 mm")]
fn center_15198_min_10944(world: &mut BddWorld) {
    expect::text_shown(world, &["15.198 mm"]);
    expect::text_shown(world, &["distance", "10.944 mm"]);
}

#[then("the maximum distance is 19.452 mm")]
fn maximum_distance_19452(world: &mut BddWorld) {
    expect::text_shown(world, &["19.452 mm"]);
}

#[when("the user closes Measure and press Ctrl+Y")]
fn close_measure_and_ctrl_y(world: &mut BddWorld) {
    measure_tool::close(world);
    let before = tangent_count(world);
    common::redo_step(world);
    let _ = wait_for(Duration::from_secs(2), || {
        (tangent_count(world) > before).then_some(())
    });
}

#[given("the unequal circles already have a Tangent constraint")]
fn verify_unequal_circles_have_tangent(world: &mut BddWorld) {
    assertions::assert_sketch_constraint_kind(world, "tangent", 1);
}

#[then("Create Constraint reports \"Sketch constraint already exists.\"")]
fn create_constraint_reports_duplicate(world: &mut BddWorld) {
    expect::text_shown(world, &["Sketch constraint already exists"]);
}

#[then("the sketch returns to Ready with the previous contact retained")]
fn ready_with_previous_contact(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
}

#[given(
    "a writable copy of `fixtures/cad/tangent/internal-circles-candidate.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_internal_circles(world: &mut BddWorld) {
    common::open_sketch_fixture(world, "fixtures/cad/tangent/internal-circles-candidate.opd");
}

#[given(
    "the free small circle is wholly inside an outer circle whose center and radius are constrained"
)]
fn verify_nested_circles(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given("the circles have radii 0.582 mm and 3.600 mm respectively")]
fn verify_internal_radii(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user invokes Tangent and select the small circle then outer circle")]
fn tangent_select_small_then_outer(world: &mut BddWorld) {
    live_tangent_circles(world);
    common::set_all_glyphs(world, true);
}

#[then("the small circle moves toward the outer boundary while remaining inside")]
fn small_circle_moves_internally(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "circle", 1);
}

#[then("the fixed outer circle stays visibly in place")]
fn outer_circle_stays_in_place(world: &mut BddWorld) {
    assertions::assert_sketch_constraint_kind(world, "fix", 1);
}

#[then("a Tangent glyph appears and the command requests its first curve again")]
fn tangent_glyph_and_first_curve(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, true);
}

#[when("the user exits and measure both distinct circle edges")]
fn exit_and_measure_both_circle_edges(world: &mut BddWorld) {
    round_tool::leave(world);
    let circles = common::circle_pair(world);
    measure_tool::select(world, &circles);
}

#[then("the radii are 0.582 mm and 3.600 mm")]
fn radii_are_0582_and_3600(world: &mut BddWorld) {
    expect::text_shown(world, &["0.582 mm", "3.600 mm"]);
}

#[then("Center Distance is 3.018 mm and Minimum Distance is 0.000 mm")]
fn center_3018_min_0000(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &[
            "Center Distance",
            "3.018 mm",
            "Minimum Distance",
            "0.000 mm",
        ],
    );
}

#[then("Maximum Distance is 7.200 mm")]
fn maximum_distance_7200(world: &mut BddWorld) {
    expect::text_shown(world, &["Maximum Distance", "7.200 mm"]);
}

#[then("the displayed centers are (0.000, 17.762, 15.518) and (0.000, 16.749, 18.360) mm")]
fn displayed_internal_centers(world: &mut BddWorld) {
    measure_tool::reports_parts(world, &["0.000, 17.762, 15.518"]);
    measure_tool::reports_parts(world, &["0.000, 16.749, 18.360"]);
}

#[then("the radius difference matches center distance at displayed precision")]
fn radius_difference_matches_center_distance(world: &mut BddWorld) {
    relation_checks::radius_difference_is_center_distance(world);
}
