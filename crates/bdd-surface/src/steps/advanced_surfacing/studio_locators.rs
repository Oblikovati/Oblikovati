// SPDX-License-Identifier: GPL-2.0-only
//! Locators between two points and between two curves (#4304). A view from the top shows the model,
//! and the user clicks the points or the curves that the locator measures.

use super::{
    audit::drawn_panels::{click_place, look_down_at},
    domain_checks::create_keypoint_line,
    eval_ext2::locators::measure,
    geometry_probe::{Point3, edit_arguments},
    locator_text::{MM, assert_value_shown, shown_with_unit},
    shared::{create_cv_curve, send_key, start_named_tool},
};
use crate::world::BddWorld;
use cucumber::{given, then, when};
use serde_json::json;

const POINTS: &str = "ConstructionPoints";
const CV_CURVE: &str = "MeasuredCvs";
const DISTANCE: &str = "Measure Distance";
/// Two places in cm that are 50 mm apart.
const FIRST: Point3 = [0.0; 3];
const SECOND: Point3 = [5.0, 0.0, 0.0];
const CURVES: [&str; 2] = ["FromCurve", "ToCurve"];
/// Target in cm of a camera that is 5 cm above the plane of the curves, because the two curves are
/// less than 2 mm apart. The camera is always 40 cm above its target.
const CLOSE_VIEW_CM: f64 = -35.0;
/// Largest difference in mm of a value that the scenario gives with the word "near".
const NEAR_MM: f64 = 0.1;

/// The API cannot move a Work Point, thus the two points are the ends of a line.
#[given("two construction points 50 mm apart")]
fn given_two_construction_points_50_mm_apart(world: &mut BddWorld) {
    create_keypoint_line(world, POINTS, FIRST, SECOND);
}

#[when("I measure the distance between them")]
fn when_measure_distance_between_them(world: &mut BddWorld) {
    measure(world, DISTANCE, &[FIRST, SECOND]);
}

#[then("moving one point updates the displayed value")]
fn then_moving_one_point_updates_value(world: &mut BddWorld) {
    let args = json!({ "points": [FIRST, [7.0, 0.0, 0.0]] });
    edit_arguments(world, POINTS, &args);
    assert_value_shown(world, 70.0, MM);
}

/// A curve starts at its first CV and ends at its last CV.
fn cvs_with_end(end: Point3) -> [Point3; 4] {
    [FIRST, [1.0, 3.0, 0.0], [4.0, 3.0, 0.0], end]
}

#[given("a distance locator between two CVs")]
fn given_distance_locator_between_two_cvs(world: &mut BddWorld) {
    create_cv_curve(world, CV_CURVE, &cvs_with_end(SECOND));
    measure(world, DISTANCE, &[FIRST, SECOND]);
    assert_value_shown(world, 50.0, MM);
}

#[when("I move one CV 5 mm away")]
fn when_move_one_cv_5_mm_away(world: &mut BddWorld) {
    let args = json!({ "points": cvs_with_end([5.5, 0.0, 0.0]) });
    edit_arguments(world, CV_CURVE, &args);
}

#[then("the displayed distance increases by 5 mm")]
fn then_displayed_distance_increases_by_5_mm(world: &mut BddWorld) {
    assert_value_shown(world, 55.0, MM);
}

/// Add two lines of 100 mm that start at one point and end 2 mm apart.
///
/// # Example
/// `add_two_curves(world);`
#[given("two curves that differ by 0 to 2 mm")]
pub(crate) fn add_two_curves(world: &mut BddWorld) {
    create_keypoint_line(world, CURVES[0], FIRST, [10.0, 0.0, 0.0]);
    create_keypoint_line(world, CURVES[1], FIRST, [10.0, 0.2, 0.0]);
}

/// Start the tool, and click the places `on` of the two curves in a near view.
///
/// # Example
/// `compare_curves(world, [[9.0, 0.0, 0.0], [9.0, 0.18, 0.0]]);`
pub(crate) fn compare_curves(world: &mut BddWorld, on: [Point3; 2]) {
    start_named_tool(world, "Curve to Curve");
    look_down_at(world, [on[0][0], on[0][1], CLOSE_VIEW_CM]);
    for place in on {
        click_place(world, place);
    }
}

#[when("I add a curve-to-curve locator")]
fn when_add_curve_to_curve_locator(world: &mut BddWorld) {
    compare_curves(world, [[9.0, 0.0, 0.0], [9.0, 0.18, 0.0]]);
}

fn assert_near(shown: &[f64], expected: f64) {
    let is_near = |value: &f64| (value - expected).abs() <= NEAR_MM;
    assert!(
        shown.iter().any(is_near),
        "expected a value near {expected} mm, got {shown:?}"
    );
}

#[then("the locator reports a minimum near 0 mm and a maximum near 2 mm")]
fn then_locator_reports_min_0_max_2_mm(world: &mut BddWorld) {
    look_down_at(world, [-3.0, 0.0, 0.0]);
    let shown = shown_with_unit(world, MM);
    assert_near(&shown, 0.0);
    assert_near(&shown, 2.0);
}

/// Curve A is one half of curve B, 10 mm beside it.
#[given("curve A shorter than curve B")]
fn given_curve_a_shorter_than_curve_b(world: &mut BddWorld) {
    create_keypoint_line(world, CURVES[0], FIRST, SECOND);
    create_keypoint_line(world, CURVES[1], [0.0, 1.0, 0.0], [10.0, 1.0, 0.0]);
}

/// Each place of A is 10 mm from B, but the far end of B is hypot(50, 10) mm from A. The scenario
/// has no step that measures, thus this step does it.
#[then("measuring A to B differs from B to A")]
fn then_measuring_a_to_b_differs_from_b_to_a(world: &mut BddWorld) {
    let [on_a, on_b] = [[2.0, 0.0, 0.0], [2.0, 1.0, 0.0]];
    compare_curves(world, [on_a, on_b]);
    assert_value_shown(world, 10.0, MM);
    let forward = shown_with_unit(world, MM);
    let far = 50.0_f64.hypot(10.0);
    assert!(
        forward.iter().all(|value| (value - far).abs() > NEAR_MM),
        "A to B shows the largest distance of B to A: {forward:?}"
    );
    send_key(world, "Escape");
    compare_curves(world, [on_b, on_a]);
    assert_value_shown(world, far, MM);
}
