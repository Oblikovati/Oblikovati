// SPDX-License-Identifier: GPL-2.0-only
//! Locators that measure an angle, a length, a radius, or the distance to a plane (#4304).

use crate::steps::advanced_surfacing::{
    audit::{
        drawn_panels::{click_place, look_down_at},
        saved_planes::create_named_plane,
    },
    domain_checks::{create_keypoint_arc, create_keypoint_circle, create_keypoint_line},
    eval::blackbox::ensure_part_doc,
    geometry_probe::{Point3, edge_samples},
    locator_text::{DEGREES, MM, assert_value_shown, shown_with_unit},
    nav_pick::view_pick::drag_places,
    shared::{add_named_feature, create_cv_curve, start_named_tool},
};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_api::{types::WORK_POINT_POSITION, wire::CreateWorkPointArgs};
use serde_json::json;

const MEASURED: &str = "MeasuredCurve";
pub(crate) const PLANE: &str = "DatumPlane";
/// The first end, the vertex, and the second end in cm of an angle of 90 degrees.
const RIGHT_ANGLE: [Point3; 3] = [[4.0, 0.0, 0.0], [0.0; 3], [0.0, 4.0, 0.0]];
const COLLINEAR: [Point3; 3] = [[4.0, 0.0, 0.0], [0.0; 3], [-4.0, 0.0, 0.0]];
/// Largest height in cm of the curve above the plane.
const DEPARTURE_CM: f64 = 0.05;

/// Add a Work Point at each of the `places`.
///
/// # Example
/// `add_points(world, &[[0.0; 3], [5.0, 0.0, 0.0]]);`
pub(crate) fn add_points(world: &mut BddWorld, places: &[Point3]) {
    ensure_part_doc(world);
    let client = world.client().expect("wire client");
    for place in places {
        let args = CreateWorkPointArgs {
            kind: WORK_POINT_POSITION.0.into(),
            at: Some(place.to_vec()),
            ..Default::default()
        };
        let made = client.work_points().create(&args);
        made.unwrap_or_else(|e| panic!("workPoints.create({args:?}): {e}"));
    }
}

/// Start `tool`, and click each of the `places` in a view from the top.
///
/// # Example
/// `measure(world, "Measure Distance", &[[0.0; 3], [5.0, 0.0, 0.0]]);`
pub(crate) fn measure(world: &mut BddWorld, tool: &str, places: &[Point3]) {
    start_named_tool(world, tool);
    click_places(world, places);
}

/// Click each of the `places` in a view from the top. The option panel of a tool is in the left
/// part of the view, thus the origin is to the right of the middle.
///
/// # Example
/// `click_places(world, &[[0.0; 3], [5.0, 0.0, 0.0]]);`
pub(crate) fn click_places(world: &mut BddWorld, places: &[Point3]) {
    look_down_at(world, [-3.0, 0.0, 0.0]);
    for place in places {
        click_place(world, *place);
    }
}

#[given("three points forming a right angle")]
fn given_three_points_right_angle(world: &mut BddWorld) {
    add_points(world, &RIGHT_ANGLE);
}

#[given("three collinear points with the vertex in the middle")]
fn given_three_collinear_points(world: &mut BddWorld) {
    add_points(world, &COLLINEAR);
}

#[when("I measure the angle")]
fn when_measure_angle(world: &mut BddWorld) {
    measure(world, "Measure Angle", &RIGHT_ANGLE);
}

#[then(regex = r#"^a locator displays (\d+(?:\.\d+)?) degrees$"#)]
fn then_locator_displays_angle(world: &mut BddWorld, expected: f64) {
    assert_value_shown(world, expected, DEGREES);
}

/// The scenario has no step that measures, thus this step does it.
#[then(regex = r#"^the angle shows (\d+(?:\.\d+)?)$"#)]
fn then_angle_shows(world: &mut BddWorld, expected: f64) {
    measure(world, "Measure Angle", &COLLINEAR);
    assert_value_shown(world, expected, DEGREES);
}

#[given("a semicircle of radius 10 mm")]
fn given_semicircle_r10(world: &mut BddWorld) {
    let ends = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [-1.0, 0.0, 0.0]];
    create_keypoint_arc(world, MEASURED, ends);
}

/// The radius is 100 mm / (2 pi).
#[given("a closed circle of circumference 100")]
fn given_circle_circ_100(world: &mut BddWorld) {
    create_keypoint_circle(world, MEASURED, "15.9154943 mm");
}

/// Start `tool`, and click the measured curve away from its ends.
fn measure_curve(world: &mut BddWorld, tool: &str) {
    let on_curve = edge_samples(world, MEASURED, 0, 11)[3];
    measure(world, tool, &[on_curve]);
}

#[when("I measure its arc length")]
fn when_measure_arc_length(world: &mut BddWorld) {
    measure_curve(world, "Measure Arc Length");
}

/// The marker of a new locator is at the place of the click.
#[when(regex = r#"^I drag the marker to (\d+) percent$"#)]
fn when_drag_arc_marker_percent(world: &mut BddWorld, percent: usize) {
    let samples = edge_samples(world, MEASURED, 0, 101);
    measure(world, "Measure Arc Length", &[samples[10]]);
    drag_places(world, samples[10], samples[percent]);
}

#[then(regex = r#"^a locator displays (?:about )?(\d+(?:\.\d+)?) mm$"#)]
fn then_locator_displays_mm(world: &mut BddWorld, expected: f64) {
    assert_value_shown(world, expected, MM);
}

#[then(regex = r#"^the partial length shows (\d+(?:\.\d+)?)$"#)]
fn then_partial_length_shows(world: &mut BddWorld, expected: f64) {
    let near = shown_with_unit(world, MM);
    // A drag goes to a full pixel, thus the marker can stop near the wanted place.
    assert!(
        near.iter().any(|value| (value - expected).abs() <= 1.0),
        "expected a length of about {expected} mm, got {near:?}"
    );
}

#[given("a circle of radius 10 mm")]
fn given_circle_r10(world: &mut BddWorld) {
    create_keypoint_circle(world, MEASURED, "10 mm");
}

#[when("I measure its diameter")]
fn when_measure_diameter(world: &mut BddWorld) {
    measure_curve(world, "Measure Diameter");
}

#[when("I pick a freeform curve")]
fn when_pick_freeform_curve(world: &mut BddWorld) {
    let points = [
        [-3.0, 0.0, 0.0],
        [-1.0, 3.0, 0.0],
        [1.0, -2.0, 0.0],
        [3.0, 1.0, 0.0],
    ];
    create_cv_curve(world, MEASURED, &points);
    measure_curve(world, "Measure Diameter");
}

#[when("I measure its radius")]
fn when_measure_radius(world: &mut BddWorld) {
    measure_curve(world, "Measure Radius");
}

#[when("I measure the radius on a straight line")]
fn when_measure_radius_straight_line(world: &mut BddWorld) {
    create_keypoint_line(world, MEASURED, [-4.0, 0.0, 0.0], [4.0, 0.0, 0.0]);
    measure_curve(world, "Measure Radius");
}

#[then("the label shows infinity")]
fn then_label_shows_infinity(world: &mut BddWorld) {
    expect::text_shown(world, &["infinity"]);
}

/// The curve interpolates its points, thus its largest height is the height of the middle one.
#[given("a nearly planar curve and a construction plane")]
fn given_nearly_planar_curve(world: &mut BddWorld) {
    add_nearly_planar_curve(world);
    create_named_plane(world, PLANE, 0.0);
}

/// Add a curve in the level of the origin whose middle is 0.5 mm higher.
///
/// # Example
/// `add_nearly_planar_curve(world);`
pub(crate) fn add_nearly_planar_curve(world: &mut BddWorld) {
    let points = [[-3.0, 0.0, 0.0], [0.0, 1.0, DEPARTURE_CM], [3.0, 0.0, 0.0]];
    let args = json!({ "points": points, "degree": 2 });
    add_named_feature(world, "editPointCurve", args, MEASURED);
}

/// The surface goes from 10 mm below the plane to 10 mm above it.
#[given("a surface crossing the plane")]
fn given_surface_crossing_plane(world: &mut BddWorld) {
    let row = |y: f64| [-3.0, 0.0, 3.0].map(|x| [x, y, x / 3.0]);
    let args = json!({ "uCurves": [row(-2.0), row(0.0), row(2.0)] });
    add_named_feature(world, "networkSurface", args, MEASURED);
    create_named_plane(world, PLANE, 0.0);
}

/// Start the locator, pick the plane by its row in the browser, and click the object at `place`.
fn measure_from_plane(world: &mut BddWorld, place: Point3) {
    start_named_tool(world, "Object to Plane");
    let picked = world.click_widget(PLANE);
    picked.unwrap_or_else(|e| panic!("pick {PLANE:?} in the Model Browser: {e}"));
    look_down_at(world, [0.0; 3]);
    click_place(world, place);
}

#[when("I add an object-to-plane locator")]
pub(crate) fn when_add_object_to_plane_locator(world: &mut BddWorld) {
    let on_curve = edge_samples(world, MEASURED, 0, 11)[3];
    measure_from_plane(world, on_curve);
}

/// Add a curve that goes up to 0.5 mm above a level plane, and start their locator.
///
/// # Example
/// `add_level_plane_locator(world);`
pub(crate) fn add_level_plane_locator(world: &mut BddWorld) {
    given_nearly_planar_curve(world);
    when_add_object_to_plane_locator(world);
}

#[then("the locator reports how far the curve departs from the plane")]
fn then_locator_reports_plane_departure(world: &mut BddWorld) {
    assert_value_shown(world, DEPARTURE_CM * 10.0, MM);
}

/// The scenario has no step that adds the locator, thus this step does it.
#[then("the minimum deviation is negative")]
fn then_min_deviation_negative(world: &mut BddWorld) {
    measure_from_plane(world, [1.0, 1.0, 1.0 / 3.0]);
    assert_value_shown(world, -10.0, MM);
}
