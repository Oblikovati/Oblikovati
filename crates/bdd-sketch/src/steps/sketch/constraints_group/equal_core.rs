// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `equal` (equal_core) Cucumber steps (#4306).

use super::{common, relation_flow, relation_tool};
use crate::steps::expect;
use crate::steps::sketch::dimensions_group::ops::{
    fetch_active_dimensions, warn_of_over_constraint,
};
use crate::steps::sketch::dimensions_group::{angle_tool, line_tool, round_tool};
use crate::steps::sketch::pick::{self, Side, Target};
use crate::steps::sketch::shared_asserts::{active_sketch_entities, distance};
use crate::steps::sketch::{measure_tool, trace};
use crate::wait::wait_for;
use crate::world::BddWorld;
use cucumber::{given, then, when};
use std::time::Duration;

pub(super) const EQUAL: &str = "Equal";
/// Each of the two equal curves has a mark.
pub(super) const MARKS: usize = 2;
/// Two sizes that differ by less than this, in centimeters, are equal.
const SAME_CM: f64 = 1.0e-5; // tol:test
/// The user sees a difference of this size.
const VISIBLE_CM: f64 = 0.05; // tol:test
/// The user drags the outline by 2 mm.
const DRAG_CM: f64 = 0.2;

/// The radii of the circles, in centimeters.
fn radii(world: &BddWorld) -> Vec<f64> {
    let rows = active_sketch_entities(world).into_iter();
    rows.filter(|row| row.kind == "circle")
        .map(|row| row.radius)
        .collect()
}

/// Each circle gets the radius `radius`, in centimeters.
fn radii_are(world: &BddWorld, radius: f64) {
    let is_near = |found: &f64| (found - radius).abs() < SAME_CM;
    let settled = wait_for(Duration::from_secs(3), || {
        let found = radii(world);
        (!found.is_empty() && found.iter().all(is_near)).then_some(())
    });
    assert!(
        settled.is_some(),
        "circles: expected {radius} cm, got {:?}",
        radii(world)
    );
}

/// The outlines of the two circles, the smaller one first.
fn by_size(world: &BddWorld) -> [Target; 2] {
    let circles = common::circle_pair(world);
    let radii = radii(world);
    if radii[0] <= radii[1] {
        circles
    } else {
        [circles[1], circles[0]]
    }
}

/// The lengths of the lines, in centimeters.
fn side_lengths(world: &BddWorld) -> Vec<f64> {
    let rows = active_sketch_entities(world);
    let count = rows.iter().filter(|row| row.kind == "line").count();
    let length = |number| {
        let [from, to] = line_tool::ends(world, number);
        distance(from, to)
    };
    (0..count).map(length).collect()
}

#[given("a copy of `fixtures/cad/equal/rectangle-unequal.opd` is open with Sketch1 being edited")]
fn open_rectangle_unequal(world: &mut BddWorld) {
    common::open_sketch_fixture(world, "fixtures/cad/equal/rectangle-unequal.opd");
}

#[given("a rectangle with unequal adjacent edges")]
fn verify_unequal_rectangle(world: &mut BddWorld) {
    let sides = side_lengths(world);
    let is_even = sides
        .windows(2)
        .all(|pair| (pair[0] - pair[1]).abs() < SAME_CM);
    assert!(
        sides.len() == 4 && !is_even,
        "sides: expected unequal ones, got {sides:?} (cm)"
    );
}

#[when("the user invoke Equal and select its top and left edges")]
fn equal_top_and_left_edges(world: &mut BddWorld) {
    pick::look_at_sketch(world);
    let sides = [Side::Top, Side::Left].map(Target::Edge);
    relation_flow::relate(world, EQUAL, &sides);
}

#[then("the rectangle appears square-shaped and Equal glyphs appear")]
fn rectangle_is_square_with_equal_glyphs(world: &mut BddWorld) {
    let sides = side_lengths(world);
    assert!(
        sides.iter().all(|side| (side - sides[0]).abs() < SAME_CM),
        "sides: expected a square, got {sides:?} (cm)"
    );
    trace::is_changed(world);
    relation_flow::marks_are(world, EQUAL, MARKS);
}

#[given("the user applies Fix separately to each independent oblique line")]
fn fix_both_oblique_lines(world: &mut BddWorld) {
    for number in 0..2 {
        let line = line_tool::curve(world, number);
        relation_flow::relate_and_leave(world, "Fix", &[line]);
    }
}

#[given("both lines retain Fix relations")]
fn verify_both_lines_fixed(world: &mut BddWorld) {
    relation_flow::has(world, "Fix", 2);
    trace::note_start(world);
}

#[when("the user invoke Equal and select upper then lower line interiors")]
fn equal_select_upper_then_lower(world: &mut BddWorld) {
    let lines = angle_tool::both_lines(world);
    let [from, _] = line_tool::ends(world, 0);
    pick::note_background(world, from);
    relation_tool::select(world, EQUAL, &lines);
}

#[then("Equal requests its first line, circle or arc again")]
fn equal_requests_first_again(world: &mut BddWorld) {
    relation_tool::asks_first(world);
}

#[then("Ready returns and the fixed geometry remains unmoved")]
fn ready_and_fixed_geometry_unmoved(world: &mut BddWorld) {
    relation_flow::ended_unchanged(world, EQUAL, 0);
    relation_flow::has(world, "Fix", 2);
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
    let [smaller, _] = by_size(world);
    relation_tool::select(world, EQUAL, &[smaller]);
}

#[given("two separate circles have visibly unequal radii")]
fn verify_unequal_circles(world: &mut BddWorld) {
    let radii = radii(world);
    assert!(
        radii.len() == 2 && (radii[0] - radii[1]).abs() > VISIBLE_CM,
        "circles: expected two unequal radii, got {radii:?} (cm)"
    );
}

#[given("the user have invoked Equal and selected only the smaller circle")]
fn verify_equal_first_pick_active(world: &mut BddWorld) {
    relation_tool::asks_second(world);
    relation_flow::has(world, EQUAL, 0);
}

#[when("the user press Escape at the second-selection prompt")]
fn press_escape_at_second_prompt(world: &mut BddWorld) {
    round_tool::leave(world);
}

#[then("both circles retain their unequal sizes")]
fn both_circles_retain_unequal(world: &mut BddWorld) {
    verify_unequal_circles(world);
    trace::is_unchanged(world);
    relation_flow::has(world, EQUAL, 0);
}

#[then("the command and its first selection are cancelled")]
fn command_and_first_selection_cancelled(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    expect::selected(world, 0);
}

#[given("the user applies Equal to the smaller circle and then the larger circle in this session")]
fn apply_equal_smaller_then_larger(world: &mut BddWorld) {
    let circles = by_size(world);
    relation_flow::relate_and_leave(world, EQUAL, &circles);
}

#[given("the recorded smaller circle and larger 9.782 mm diameter circle have been made Equal")]
fn verify_circles_made_equal(world: &mut BddWorld) {
    relation_flow::has(world, EQUAL, 1);
    radii_are(world, 0.4891);
}

#[when("the user press Control Z")]
fn press_control_z(world: &mut BddWorld) {
    common::undo_step(world);
}

#[then("the first circle returns to its visibly smaller size")]
fn first_circle_returns_smaller(world: &mut BddWorld) {
    trace::is_reverted(world);
    verify_unequal_circles(world);
    relation_flow::has(world, EQUAL, 0);
}

#[when("the user press Control Y")]
fn press_control_y(world: &mut BddWorld) {
    common::redo_step(world);
}

#[then("it returns to the larger visible size")]
fn returns_to_larger_size(world: &mut BddWorld) {
    trace::came_back(world);
    radii_are(world, 0.4891);
}

#[when("the user open Measure and select both circles")]
fn open_measure_and_select_both_circles(world: &mut BddWorld) {
    let circles = common::circle_pair(world);
    measure_tool::select(world, &circles);
}

#[then("each displays diameter 9.782 millimeters")]
fn each_displays_diameter_9782(world: &mut BddWorld) {
    measure_tool::reports_times(world, "Diameter 9.782 mm", 2);
}

#[given("the recorded pair of Equal-linked circles has center distance 19.821 mm")]
fn verify_equal_pair_center_distance(world: &mut BddWorld) {
    relation_flow::has(world, EQUAL, 1);
    let centers = relation_tool::circle_centers(world);
    let apart = distance(centers[0], centers[1]);
    assert!(
        (apart - 1.9821).abs() < SAME_CM,
        "centers: expected 1.9821 cm, got {apart}"
    );
}

#[when("the user create a driving diameter dimension on the first circle")]
fn create_diameter_on_first_circle(world: &mut BddWorld) {
    pick::look_at_sketch(world);
    let circles = common::circle_pair(world);
    round_tool::place_size(world, circles[0], "Diameter");
}

#[when("the user enter 1 and 2 and accept 12 millimeters")]
fn enter_12_and_accept(world: &mut BddWorld) {
    for key in ["1", "12"] {
        // The editor shows each digit when the user types it.
        let digit = &key[key.len() - 1..];
        world.type_text(digit).expect("type into the value editor");
        expect::field_value(world, "Value", key);
    }
    common::tap_key_step(world, "Return");
    round_tool::leave(world);
}

#[then("both circles visibly enlarge")]
fn both_circles_visibly_enlarge(world: &mut BddWorld) {
    trace::has_moved(world, 2);
    radii_are(world, 0.6);
}

#[then("each displays diameter 12.000 and radius 6.000 millimeters")]
fn each_displays_12_and_6(world: &mut BddWorld) {
    measure_tool::reports_times(world, "Diameter 12.000 mm", 2);
    measure_tool::reports_times(world, "Radius 6.000 mm", 2);
}

#[then("each displays length 37.699 millimeters")]
fn each_displays_length_37699(world: &mut BddWorld) {
    measure_tool::reports_times(world, "Length 37.699 mm", 2);
}

#[then("center distance remains 19.821 millimeters")]
fn center_distance_remains_19821(world: &mut BddWorld) {
    measure_tool::reports_parts(world, &["Center Distance 19.821 mm"]);
}

#[given(
    "the recorded two-circle fixture has visibly different radii and a larger circle of diameter 9.782 mm"
)]
fn verify_two_circle_unequal_fixture(world: &mut BddWorld) {
    verify_unequal_circles(world);
    let larger = radii(world).into_iter().fold(0.0, f64::max);
    assert!(
        (larger - 0.4891).abs() < SAME_CM,
        "larger circle: got the radius {larger} (cm)"
    );
}

#[when("Equal selects the smaller circle then larger circle")]
fn equal_selects_smaller_then_larger(world: &mut BddWorld) {
    let circles = by_size(world);
    relation_flow::relate(world, EQUAL, &circles);
}

#[then("the first circle enlarges and paired Equal glyphs appear")]
fn first_circle_enlarges_with_paired_glyphs(world: &mut BddWorld) {
    trace::has_moved(world, 1);
    radii_are(world, 0.4891);
    relation_flow::marks_are(world, EQUAL, MARKS);
}

#[when("the user press Escape, open Measure and select both circles")]
fn escape_open_measure_select_both(world: &mut BddWorld) {
    round_tool::leave(world);
    open_measure_and_select_both_circles(world);
}

#[then("both curves display radius 4.891 mm and diameter 9.782 mm")]
fn both_display_4891_and_9782(world: &mut BddWorld) {
    measure_tool::reports_times(world, "Radius 4.891 mm", 2);
    measure_tool::reports_times(world, "Diameter 9.782 mm", 2);
}

#[then("each displays length 30.732 mm and angle 360.00 degrees")]
fn each_displays_30732_and_360(world: &mut BddWorld) {
    measure_tool::reports_times(world, "Length 30.732 mm", 2);
    measure_tool::reports_times(world, "Angle 360.00 deg", 2);
}

#[then("their center distance is 19.821 mm")]
fn their_center_distance_is_19821(world: &mut BddWorld) {
    measure_tool::reports_parts(world, &["Center Distance 19.821 mm"]);
}

#[given("the Equal-linked circles appear side by side and have diameters of 9.782 mm")]
fn verify_side_by_side_9782(world: &mut BddWorld) {
    relation_flow::has(world, EQUAL, 1);
    radii_are(world, 0.4891);
}

#[when(
    "the user drags the rightmost point of the first circle horizontally outward by approximately 2 mm and releases"
)]
fn drag_rightmost_point_outward(world: &mut BddWorld) {
    trace::note_start(world);
    pick::look_at_sketch(world);
    let [x, y] = relation_tool::circle_centers(world)[0];
    // The RIGHT view shows the second axis of the sketch from the right to the left.
    let edge = y - radii(world)[0];
    let ends = pick::pixels_at(world, &[[x, edge], [x, edge - DRAG_CM]]);
    let dragged = world.drag_between(ends[0], ends[1], 8);
    dragged.expect("drag the outline of the circle");
}

#[then("neither circle visibly changes size in the observed and settled states")]
fn neither_circle_changes_size(world: &mut BddWorld) {
    radii_are(world, 0.4891);
}

#[given("two circles are linked by Equal")]
fn verify_two_circles_linked_by_equal(world: &mut BddWorld) {
    relation_flow::has(world, EQUAL, 1);
}

#[given("the first circle has a driving diameter of 12 mm")]
fn verify_first_circle_driving_12(world: &mut BddWorld) {
    let sizes = fetch_active_dimensions(world);
    assert!(
        sizes.len() == 1 && !sizes[0].driven,
        "expected one driving size, got {sizes:?}"
    );
    radii_are(world, 0.6);
}

#[when("the user attempt to place a diameter dimension on the second circle")]
fn attempt_diameter_on_second_circle(world: &mut BddWorld) {
    warn_of_over_constraint(world);
    trace::note_start(world);
    pick::look_at_sketch(world);
    let [_, second] = common::circle_pair(world);
    round_tool::place_size(world, second, "Diameter");
}

#[then("the MCAD Software reports that the dimension will over-constrain the sketch")]
fn reports_dimension_over_constrain(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &["Adding this dimension will over-constrain the sketch"],
    );
}

#[then("offers Accept to create a Driven Dimension and Cancel")]
fn offers_accept_and_cancel(world: &mut BddWorld) {
    expect::text_shown(world, &["Accept", "Cancel", "to create a Driven Dimension"]);
}

#[when("the user click Cancel and exit Dimension with Escape")]
fn click_cancel_and_escape_dimension(world: &mut BddWorld) {
    common::click_ui(world, "Cancel");
    expect::text_absent(world, &["will over-constrain the sketch"]);
    round_tool::leave(world);
}

#[then("no second diameter annotation is retained")]
fn no_second_diameter_retained(world: &mut BddWorld) {
    verify_first_circle_driving_12(world);
}

#[then("the original driving diameter and Equal relationship remain unchanged")]
fn original_diameter_and_equal_unchanged(world: &mut BddWorld) {
    relation_flow::ended_unchanged(world, EQUAL, 1);
    verify_first_circle_driving_12(world);
}
