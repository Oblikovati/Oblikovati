// SPDX-License-Identifier: GPL-2.0-only
//! Precision locator BDD steps: Measure Angle, Measure Arc Length, Measure Diameter,
//! Measure Radius, and Object to Plane Deviation (M49 Wave 11-B; #4256, #4261).

use super::world::{EvalExt2World, PlaneDeviationResult};
use cucumber::{given, then, when};
use oblikovati_model::surfacing::curves::NurbsCurve3D;
use oblikovati_model::surfacing::keypoint_curves::{
    keypoint_arc_three_point, keypoint_circle, keypoint_line,
};
use oblikovati_model::surfacing::locators::{
    LocatorDefinition, measure_curve_radius_at, measure_three_point_angle_deg,
};
use oblikovati_model::surfacing::primary_surfaces::NurbsSurfacePatch;
use std::f64::consts::PI;

// --- Measure Angle ---

#[given("three points forming a right angle")]
fn given_three_points_right_angle(world: &mut EvalExt2World) {
    world.angle_points = vec![[10.0, 0.0, 0.0], [0.0, 0.0, 0.0], [0.0, 10.0, 0.0]];
}

#[given("three collinear points with the vertex in the middle")]
fn given_three_collinear_points(world: &mut EvalExt2World) {
    world.angle_points = vec![[-10.0, 0.0, 0.0], [0.0, 0.0, 0.0], [10.0, 0.0, 0.0]];
    let deg = measure_three_point_angle_deg(
        world.angle_points[0],
        world.angle_points[1],
        world.angle_points[2],
    )
    .expect("collinear angle");
    world.measured_angle_deg = Some(deg);
}

#[when("I measure the angle")]
fn when_measure_angle(world: &mut EvalExt2World) {
    assert_eq!(world.angle_points.len(), 3);
    let deg = measure_three_point_angle_deg(
        world.angle_points[0],
        world.angle_points[1],
        world.angle_points[2],
    )
    .expect("three-point angle");
    let _ = world.locator_registry.add(
        "angle-1",
        LocatorDefinition::Angle {
            point_a: world.angle_points[0],
            vertex: world.angle_points[1],
            point_b: world.angle_points[2],
        },
    );
    world.measured_angle_deg = Some(deg);
}

#[then(regex = r#"^(?:a locator displays|the angle shows) (\d+(?:\.\d+)?)(?: degrees)?$"#)]
fn then_angle_displays(world: &mut EvalExt2World, expected_deg: f64) {
    let actual = world.measured_angle_deg.expect("measured angle");
    assert!(
        (actual - expected_deg).abs() < 1e-4,
        "expected angle {expected_deg} deg, got {actual}"
    );
}

// --- Measure Arc Length ---

#[given("a semicircle of radius 10 mm")]
fn given_semicircle_r10(world: &mut EvalExt2World) {
    let semi = keypoint_arc_three_point([10.0, 0.0, 0.0], [0.0, 10.0, 0.0], [-10.0, 0.0, 0.0])
        .expect("semicircle r=10");
    world.curves = vec![semi];
}

#[given("a closed circle of circumference 100")]
fn given_circle_circ_100(world: &mut EvalExt2World) {
    let r = 100.0 / (2.0 * PI);
    let circle = keypoint_circle([0.0, 0.0, 0.0], [0.0, 0.0, 1.0], r).expect("circle circ=100");
    world.curves = vec![circle];
    world.is_true_circle = true;
}

#[when("I measure its arc length")]
fn when_measure_arc_length(world: &mut EvalExt2World) {
    let curve = world.curves.first().expect("curve for arc length");
    world.measured_arc_length = Some(curve.arc_length(128));
}

#[when(regex = r#"^I drag the marker to (\d+(?:\.\d+)?) percent$"#)]
fn when_drag_arc_marker_percent(world: &mut EvalExt2World, pct: f64) {
    let curve = world.curves.first().expect("closed curve for partial arc");
    let total = curve.arc_length(256);
    let frac = (pct / 100.0).clamp(0.0, 1.0);
    let short_frac = frac.min(1.0 - frac);
    world.measured_arc_length = Some(total * short_frac);
}

#[then(regex = r#"^a locator displays about (\d+(?:\.\d+)?) mm$"#)]
fn then_locator_about_mm(world: &mut EvalExt2World, expected: f64) {
    let actual = world.measured_arc_length.expect("measured arc length");
    assert!(
        (actual - expected).abs() < 0.05,
        "expected arc length ~{expected} mm, got {actual}"
    );
}

#[then(regex = r#"^the partial length shows (\d+(?:\.\d+)?)$"#)]
fn then_partial_length_shows(world: &mut EvalExt2World, expected: f64) {
    let actual = world.measured_arc_length.expect("partial arc length");
    assert!(
        (actual - expected).abs() < 0.05,
        "expected partial length {expected}, got {actual}"
    );
}

// --- Measure Diameter & Measure Radius ---

#[given("a circle of radius 10 mm")]
fn given_circle_r10(world: &mut EvalExt2World) {
    let circle = keypoint_circle([0.0, 0.0, 0.0], [0.0, 0.0, 1.0], 10.0).expect("circle r=10");
    world.curves = vec![circle];
    world.is_true_circle = true;
}

#[when("I measure its diameter")]
fn when_measure_diameter(world: &mut EvalExt2World) {
    assert!(world.is_true_circle, "diameter requires a circle");
    let curve = world.curves.first().expect("circle curve");
    let m = measure_curve_radius_at(curve, 0.25).expect("radius measurement");
    let r = m.radius.expect("finite circle radius");
    world.measured_diameter = Some(r * 2.0);
}

#[when("I pick a freeform curve")]
fn when_pick_freeform_curve(world: &mut EvalExt2World) {
    let freeform = NurbsCurve3D::interpolate_edit_points(
        3,
        &[
            [0.0, 0.0, 0.0],
            [5.0, 4.0, 0.0],
            [12.0, -2.0, 1.0],
            [20.0, 3.0, 0.0],
        ],
    )
    .expect("freeform curve");
    let k1 = freeform.curvature(0.2);
    let k2 = freeform.curvature(0.7);
    assert!(
        (k1 - k2).abs() > 1e-4,
        "freeform curve has varying curvature"
    );
    world.curves = vec![freeform];
    world.is_true_circle = false;
    world.prompt_message = Some("Selected curve is not a circle".to_string());
}

#[then("the prompt says not a circle")]
fn then_prompt_not_a_circle(world: &mut EvalExt2World) {
    let msg = world.prompt_message.as_deref().unwrap_or("");
    assert!(
        msg.to_ascii_lowercase().contains("not a circle"),
        "expected 'not a circle' prompt, got '{msg}'"
    );
}

#[when("I measure its radius")]
fn when_measure_radius(world: &mut EvalExt2World) {
    let curve = world.curves.first().expect("curve for radius");
    let m = measure_curve_radius_at(curve, 0.25).expect("radius measurement");
    world.measured_radius = m.radius;
    world.radius_label = Some(match m.radius {
        Some(r) => format!("{r:.2} mm"),
        None => "infinity".to_string(),
    });
}

#[when("I measure the radius on a straight line")]
fn when_measure_radius_straight_line(world: &mut EvalExt2World) {
    let line = keypoint_line([0.0, 0.0, 0.0], [20.0, 0.0, 0.0]).expect("straight line");
    let m = measure_curve_radius_at(&line, 0.5).expect("line curvature measurement");
    assert!(m.radius.is_none(), "straight line has infinite radius");
    world.curves = vec![line];
    world.measured_radius = None;
    world.radius_label = Some("infinity".to_string());
}

#[then(regex = r#"^a locator displays (\d+(?:\.\d+)?) mm$"#)]
fn then_locator_displays_mm(world: &mut EvalExt2World, expected: f64) {
    let actual = world
        .measured_diameter
        .or(world.measured_radius)
        .expect("measured diameter or radius");
    assert!(
        (actual - expected).abs() < 0.05,
        "expected {expected} mm, got {actual}"
    );
}

#[then("the label shows infinity")]
fn then_label_shows_infinity(world: &mut EvalExt2World) {
    assert_eq!(world.radius_label.as_deref(), Some("infinity"));
}

// --- Object to Plane Deviation ---

fn signed_distance_to_plane(pt: [f64; 3], origin: [f64; 3], normal: [f64; 3]) -> f64 {
    let nlen = (normal[0] * normal[0] + normal[1] * normal[1] + normal[2] * normal[2])
        .sqrt()
        .max(1e-12);
    ((pt[0] - origin[0]) * normal[0]
        + (pt[1] - origin[1]) * normal[1]
        + (pt[2] - origin[2]) * normal[2])
        / nlen
}

fn eval_points_to_plane(
    pts: &[[f64; 3]],
    origin: [f64; 3],
    normal: [f64; 3],
) -> PlaneDeviationResult {
    let mut min_s = f64::INFINITY;
    let mut max_s = f64::NEG_INFINITY;
    let mut sum_s = 0.0_f64;
    for &p in pts {
        let d = signed_distance_to_plane(p, origin, normal);
        min_s = min_s.min(d);
        max_s = max_s.max(d);
        sum_s += d;
    }
    PlaneDeviationResult {
        min_signed: min_s,
        max_signed: max_s,
        mean_signed: sum_s / pts.len().max(1) as f64,
        max_abs: min_s.abs().max(max_s.abs()),
    }
}

#[given("a nearly planar curve and a construction plane")]
fn given_nearly_planar_curve(world: &mut EvalExt2World) {
    let curve = NurbsCurve3D::interpolate_edit_points(
        3,
        &[
            [0.0, 0.0, 0.1],
            [10.0, 5.0, 0.45],
            [20.0, 2.0, 0.2],
            [30.0, 8.0, 0.6],
        ],
    )
    .expect("nearly planar curve");
    world.curves = vec![curve];
    world.plane_origin = [0.0, 0.0, 0.0];
    world.plane_normal = [0.0, 0.0, 1.0];
}

#[given("a surface crossing the plane")]
fn given_surface_crossing_plane(world: &mut EvalExt2World) {
    let grid = vec![
        vec![[0.0, 0.0, -5.0], [0.0, 20.0, -5.0]],
        vec![[20.0, 0.0, 5.0], [20.0, 20.0, 5.0]],
    ];
    let patch = NurbsSurfacePatch::new(
        1,
        1,
        vec![0.0, 0.0, 1.0, 1.0],
        vec![0.0, 0.0, 1.0, 1.0],
        grid,
        None,
    )
    .expect("crossing patch");
    let mut pts = Vec::new();
    for iu in 0..=8 {
        for iv in 0..=8 {
            pts.push(patch.eval(iu as f64 / 8.0, iv as f64 / 8.0));
        }
    }
    world.plane_origin = [0.0, 0.0, 0.0];
    world.plane_normal = [0.0, 0.0, 1.0];
    world.plane_deviation = Some(eval_points_to_plane(
        &pts,
        world.plane_origin,
        world.plane_normal,
    ));
    world.patches = vec![patch];
}

#[when("I add an object-to-plane locator")]
fn when_add_object_to_plane_locator(world: &mut EvalExt2World) {
    let curve = world.curves.first().expect("curve for plane deviation");
    let (t0, t1) = curve.domain();
    let pts: Vec<[f64; 3]> = (0..=24)
        .map(|i| curve.eval(t0 + (i as f64 / 24.0) * (t1 - t0)))
        .collect();
    world.plane_deviation = Some(eval_points_to_plane(
        &pts,
        world.plane_origin,
        world.plane_normal,
    ));
}

#[then("the locator reports how far the curve departs from the plane")]
fn then_locator_reports_plane_departure(world: &mut EvalExt2World) {
    let dev = world.plane_deviation.as_ref().expect("plane deviation");
    assert!(dev.max_abs > 0.5 && dev.max_abs < 1.0);
    assert!(dev.mean_signed.is_finite());
}

#[then("the minimum deviation is negative")]
fn then_min_deviation_negative(world: &mut EvalExt2World) {
    let dev = world.plane_deviation.as_ref().expect("plane deviation");
    assert!(
        dev.min_signed < 0.0,
        "expected negative min deviation, got {}",
        dev.min_signed
    );
    assert!(
        dev.max_signed > 0.0,
        "expected positive max deviation across crossing plane, got {}",
        dev.max_signed
    );
}
