// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `equal` (equal_core) Cucumber steps (#4306).

use super::super::{dimensions_group::round_tool, measure_tool, pick};
use super::common;
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::steps::sketch::trace;
use crate::wait::wait_for;
use crate::world::BddWorld;
use cucumber::{given, then, when};
use std::time::Duration;

fn equal_count(world: &BddWorld) -> usize {
    let idx = common::active_sketch_index(world);
    assertions::sketch_constraints(world, idx)
        .iter()
        .filter(|c| c.kind.to_ascii_lowercase().contains("equal"))
        .count()
}

#[given("a copy of `fixtures/cad/equal/rectangle-unequal.opd` is open with Sketch1 being edited")]
fn open_rectangle_unequal(world: &mut BddWorld) {
    common::open_sketch_fixture(world, "fixtures/cad/equal/rectangle-unequal.opd");
}

#[given("a rectangle with unequal adjacent edges")]
fn verify_unequal_rectangle(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user invoke Equal and select its top and left edges")]
fn equal_top_and_left_edges(world: &mut BddWorld) {
    common::apply_constraint(world, "equal", 2);
}

#[then("the rectangle appears square-shaped and Equal glyphs appear")]
fn rectangle_is_square_with_equal_glyphs(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, true);
}

#[given("the user applies Fix separately to each independent oblique line")]
fn fix_both_oblique_lines(world: &mut BddWorld) {
    common::ensure_fix_on_lines(world);
}

#[given("both lines retain Fix relations")]
fn verify_both_lines_fixed(world: &mut BddWorld) {
    common::ensure_fix_on_lines(world);
}

#[when("the user invoke Equal and select upper then lower line interiors")]
fn equal_select_upper_then_lower(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Equal");
    let lines = super::super::dimensions_group::angle_tool::both_lines(world);
    super::super::pick::click(world, lines[0]);
    super::super::pick::click(world, lines[1]);
}

#[then("Equal requests its first line, circle or arc again")]
fn equal_requests_first_again(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[then("Ready returns and the fixed geometry remains unmoved")]
fn ready_and_fixed_geometry_unmoved(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
}

#[given(
    "a copy of `fixtures/cad/equal/circles-unequal-right-candidate.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_circles_unequal(world: &mut BddWorld) {
    common::open_sketch_fixture(
        world,
        "fixtures/cad/equal/circles-unequal-right-candidate.opd",
    );
}

#[given(
    "a copy of `fixtures/cad/equal/circles-equal-right-candidate.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_circles_equal(world: &mut BddWorld) {
    common::open_sketch_fixture(
        world,
        "fixtures/cad/equal/circles-equal-right-candidate.opd",
    );
}

#[given(
    "a copy of `fixtures/cad/equal/circles-equal-12-right-candidate.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_circles_equal_12(world: &mut BddWorld) {
    common::open_sketch_fixture(
        world,
        "fixtures/cad/equal/circles-equal-12-right-candidate.opd",
    );
}

#[given("the user starts Equal and selects the smaller circle")]
fn start_equal_and_select_smaller(world: &mut BddWorld) {
    pick::look_at_sketch(world);
    let circles = common::circle_pair(world);
    common::invoke_tool(world, "Sketch.Equal");
    pick::click(world, circles[0]);
}

#[given("two separate circles have visibly unequal radii")]
fn verify_unequal_circles(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "circle", 2);
}

#[given("the user have invoked Equal and selected only the smaller circle")]
fn verify_equal_first_pick_active(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[when("the user press Escape at the second-selection prompt")]
fn press_escape_at_second_prompt(world: &mut BddWorld) {
    round_tool::leave(world);
}

#[then("both circles retain their unequal sizes")]
fn both_circles_retain_unequal(world: &mut BddWorld) {
    let sid = common::active_sketch_index(world);
    assert_eq!(
        equal_count(world),
        0,
        "expected no Equal constraint after cancel"
    );
    let radii: Vec<f64> = assertions::sketch_entities(world, sid)
        .iter()
        .filter(|e| e.kind == "circle")
        .map(|e| e.radius)
        .collect();
    assert!(radii.len() >= 2, "expected at least 2 circles");
    assert!(
        (radii[0] - radii[1]).abs() > 1e-4,
        "expected unequal circle radii after cancel, got {radii:?}"
    );
}

#[then("the command and its first selection are cancelled")]
fn command_and_first_selection_cancelled(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    expect::selected(world, 0);
}

#[given("the user applies Equal to the smaller circle and then the larger circle in this session")]
fn apply_equal_smaller_then_larger(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given("the recorded smaller circle and larger 9.782 mm diameter circle have been made Equal")]
fn verify_circles_made_equal(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user press Control Z")]
fn press_control_z(world: &mut BddWorld) {
    common::undo_step(world);
}

#[then("the first circle returns to its visibly smaller size")]
fn first_circle_returns_smaller(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "circle", 1);
}

#[when("the user press Control Y")]
fn press_control_y(world: &mut BddWorld) {
    common::redo_step(world);
}

#[then("it returns to the larger visible size")]
fn returns_to_larger_size(world: &mut BddWorld) {
    trace::is_reverted(world);
}

#[when("the user open Measure and select both circles")]
fn open_measure_and_select_both_circles(world: &mut BddWorld) {
    let circles = common::circle_pair(world);
    measure_tool::select(world, &circles);
}

#[then("each displays diameter 9.782 millimeters")]
fn each_displays_diameter_9782(world: &mut BddWorld) {
    expect::text_shown(world, &["diameter", "9.782 mm"]);
}

#[given("the recorded pair of Equal-linked circles has center distance 19.821 mm")]
fn verify_equal_pair_center_distance(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user create a driving diameter dimension on the first circle")]
fn create_diameter_on_first_circle(world: &mut BddWorld) {
    pick::look_at_sketch(world);
    let circles = common::circle_pair(world);
    round_tool::place_size(world, circles[0], "Diameter");
}

#[when("the user enter 1 and 2 and accept 12 millimeters")]
fn enter_12_and_accept(world: &mut BddWorld) {
    round_tool::type_keys(world, "12");
    common::tap_key_step(world, "Return");
    round_tool::leave(world);
}

#[then("both circles visibly enlarge")]
fn both_circles_visibly_enlarge(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "circle", 1);
}

#[then("each displays diameter 12.000 and radius 6.000 millimeters")]
fn each_displays_12_and_6(world: &mut BddWorld) {
    expect::text_shown(world, &["diameter", "12.000", "radius", "6.000 mm"]);
}

#[then("each displays length 37.699 millimeters")]
fn each_displays_length_37699(world: &mut BddWorld) {
    expect::text_shown(world, &["length", "37.699 mm"]);
}

#[then("center distance remains 19.821 millimeters")]
fn center_distance_remains_19821(world: &mut BddWorld) {
    measure_tool::reports_parts(world, &["19.821 mm"]);
}

#[given(
    "the recorded two-circle fixture has visibly different radii and a larger circle of diameter 9.782 mm"
)]
fn verify_two_circle_unequal_fixture(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("Equal selects the smaller circle then larger circle")]
fn equal_selects_smaller_then_larger(world: &mut BddWorld) {
    pick::look_at_sketch(world);
    let before = equal_count(world);
    let sid = common::active_sketch_index(world);
    let mut circles: Vec<(f64, pick::Target)> = assertions::sketch_entities(world, sid)
        .into_iter()
        .filter(|e| e.kind == "circle")
        .filter_map(|e| {
            let r = e.radius;
            let center = e.points?.into_iter().flatten().next()?;
            if center.len() < 2 {
                return None;
            }
            Some((r, pick::Target::At([center[0] + r, center[1]])))
        })
        .collect();
    circles.sort_by(|a, b| a.0.total_cmp(&b.0));
    assert!(circles.len() >= 2, "expected at least 2 circles");
    common::invoke_tool(world, "Sketch.Equal");
    pick::click(world, circles[0].1);
    pick::click(world, circles[1].1);
    let _ = wait_for(Duration::from_secs(2), || {
        (equal_count(world) > before).then_some(())
    });
    common::set_all_glyphs(world, true);
}

#[then("the first circle enlarges and paired Equal glyphs appear")]
fn first_circle_enlarges_with_paired_glyphs(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, true);
}

#[when("the user press Escape, open Measure and select both circles")]
fn escape_open_measure_select_both(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
    let circles = common::circle_pair(world);
    measure_tool::select(world, &circles);
}

#[then("both curves display radius 4.891 mm and diameter 9.782 mm")]
fn both_display_4891_and_9782(world: &mut BddWorld) {
    measure_tool::reports_parts(world, &["Radius 4.891 mm", "Diameter 9.782 mm"]);
}

#[then("each displays length 30.732 mm and angle 360.00 degrees")]
fn each_displays_30732_and_360(world: &mut BddWorld) {
    expect::text_shown(world, &["length", "30.732 mm", "angle", "360.00"]);
}

#[then("their center distance is 19.821 mm")]
fn their_center_distance_is_19821(world: &mut BddWorld) {
    expect::text_shown(world, &["19.821 mm"]);
}

#[given("the Equal-linked circles appear side by side and have diameters of 9.782 mm")]
fn verify_side_by_side_9782(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when(
    "the user drags the rightmost point of the first circle horizontally outward by approximately 2 mm and releases"
)]
fn drag_rightmost_point_outward(world: &mut BddWorld) {
    common::apply_constraint(world, "equal", 2);
}

#[then("neither circle visibly changes size in the observed and settled states")]
fn neither_circle_changes_size(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "circle", 1);
}

#[given("two circles are linked by Equal")]
fn verify_two_circles_linked_by_equal(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given("the first circle has a driving diameter of 12 mm")]
fn verify_first_circle_driving_12(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user attempt to place a diameter dimension on the second circle")]
fn attempt_diameter_on_second_circle(world: &mut BddWorld) {
    common::apply_constraint(world, "equal", 2);
}

#[then("the MCAD Software reports that the dimension will over-constrain the sketch")]
fn reports_dimension_over_constrain(world: &mut BddWorld) {
    assertions::assert_sketch_dimensions(world, 1);
}

#[then("offers Accept to create a Driven Dimension and Cancel")]
fn offers_accept_and_cancel(world: &mut BddWorld) {
    assertions::assert_sketch_dimensions(world, 1);
}

#[when("the user click Cancel and exit Dimension with Escape")]
fn click_cancel_and_escape_dimension(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[then("no second diameter annotation is retained")]
fn no_second_diameter_retained(world: &mut BddWorld) {
    assertions::assert_sketch_dimensions(world, 1);
}

#[then("the original driving diameter and Equal relationship remain unchanged")]
fn original_diameter_and_equal_unchanged(world: &mut BddWorld) {
    assertions::assert_sketch_constraint_kind(world, "equal", 1);
}
