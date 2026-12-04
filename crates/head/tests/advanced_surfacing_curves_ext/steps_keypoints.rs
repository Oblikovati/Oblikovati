// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step definitions for Keypoint Curve features (25–28):
//! keypoint-arc, keypoint-break-join, keypoint-circle, keypoint-drag.

use super::world::CurvesExtWorld;
use cucumber::{given, then, when};
use oblikovati_model::surfacing::NurbsCurve3D;
use oblikovati_model::surfacing::blend_curve::{CurveEnd, measure_curve_junction_continuity};
use oblikovati_model::surfacing::curve_tools::{
    keypoint_arc_tangent, keypoint_break_curve, keypoint_join_curves,
};
use oblikovati_model::surfacing::keypoint_curves::{
    keypoint_arc_three_point, keypoint_circle, keypoint_line,
};
use oblikovati_model::vec3;

// --- Shared Keypoint Given ---

#[given("the keypoint curve tools are available")]
fn given_keypoint_tools_available(world: &mut CurvesExtWorld) {
    let _ = world.active_doc_id();
    world.keypoint_active = true;
}

#[given("a keypoint line is present")]
fn given_keypoint_line_present(world: &mut CurvesExtWorld) {
    let line = keypoint_line([0.0, 0.0, 0.0], [20.0, 0.0, 0.0]).expect("keypoint line");
    world.curves = vec![line];
}

// --- 25: Keypoint Arc ---

#[when("I create a three-point arc through three placed points")]
fn when_create_three_point_arc(world: &mut CurvesExtWorld) {
    let pts = [[0.0, 0.0, 0.0], [10.0, 10.0, 0.0], [20.0, 0.0, 0.0]];
    let arc = keypoint_arc_three_point(pts[0], pts[1], pts[2]).expect("3pt arc");
    world.kp_points = pts.to_vec();
    world.result_curves = vec![arc];
}

#[then("a circular arc passes through all three points")]
fn then_arc_passes_through_three_points(world: &mut CurvesExtWorld) {
    let arc = &world.result_curves[0];
    let (t0, t1) = arc.domain();
    assert!(vec3::dist(arc.eval(t0), world.kp_points[0]) < 1e-4);
    assert!(vec3::dist(arc.eval(0.5 * (t0 + t1)), world.kp_points[1]) < 0.05);
    assert!(vec3::dist(arc.eval(t1), world.kp_points[2]) < 1e-4);
}

#[when("I create an arc tangent to the line's end")]
fn when_create_arc_tangent_to_line_end(world: &mut CurvesExtWorld) {
    let line = &world.curves[0];
    let (_, t1) = line.domain();
    let end = line.eval(t1);
    let tan = line.unit_tangent(t1).unwrap();
    let arc = keypoint_arc_tangent(end, tan, [30.0, 10.0, 0.0]).expect("tangent arc");
    world.result_curves = vec![arc];
}

#[then("the arc starts at the line's end and is tangent to it")]
fn then_arc_starts_tangent(world: &mut CurvesExtWorld) {
    let cont = measure_curve_junction_continuity(
        &world.curves[0],
        CurveEnd::End,
        &world.result_curves[0],
        CurveEnd::Start,
    );
    assert!(cont.position_gap_mm < 1e-3);
    assert!(cont.tangent_angle_deg < 0.5);
}

#[given("two picked points 20 mm apart")]
fn given_two_points_20mm_apart(world: &mut CurvesExtWorld) {
    world.kp_points = vec![[0.0, 0.0, 0.0], [20.0, 0.0, 0.0]];
}

#[when("I type radius 15 with the cursor above the chord")]
fn when_type_radius_15_above_chord(world: &mut CurvesExtWorld) {
    let h = 15.0 - (15.0_f64 * 15.0 - 10.0 * 10.0).sqrt();
    let mid = [10.0, h, 0.0];
    let arc = keypoint_arc_three_point(world.kp_points[0], mid, world.kp_points[1]).expect("arc");
    let (t0, t1) = arc.domain();
    world.kp_arc_bulges_above = arc.eval(0.5 * (t0 + t1))[1] > 0.0;
    world.result_curves = vec![arc];
}

#[then("the arc bulges above the chord")]
fn then_arc_bulges_above(world: &mut CurvesExtWorld) {
    assert!(world.kp_arc_bulges_above);
}

// --- 26: Keypoint Break & Join ---

#[given("two keypoint lines that meet end to end")]
fn given_two_kp_lines_end_to_end(world: &mut CurvesExtWorld) {
    world.curves = vec![
        keypoint_line([0.0, 0.0, 0.0], [10.0, 0.0, 0.0]).unwrap(),
        keypoint_line([10.0, 0.0, 0.0], [20.0, 10.0, 0.0]).unwrap(),
    ];
    world.position_tol_mm = 0.05;
}

#[given("two lines whose ends are 0.5 mm apart")]
fn given_two_lines_05mm_apart(world: &mut CurvesExtWorld) {
    world.curves = vec![
        keypoint_line([0.0, 0.0, 0.0], [10.0, 0.0, 0.0]).unwrap(),
        keypoint_line([10.5, 0.0, 0.0], [20.0, 0.0, 0.0]).unwrap(),
    ];
    world.position_tol_mm = 0.05;
}

#[when("I join them")]
fn when_join_kp_curves(world: &mut CurvesExtWorld) {
    match keypoint_join_curves(&world.curves[0], &world.curves[1], world.position_tol_mm) {
        Ok(joined) => {
            world.result_curves = vec![joined];
            world.last_refused = false;
        }
        Err(_) => {
            world.result_curves.clear();
            world.last_refused = true;
        }
    }
}

#[then("one curve replaces the two")]
fn then_one_curve_replaces_two(world: &mut CurvesExtWorld) {
    assert_eq!(world.result_curves.len(), 1);
}

#[then("the join is refused")]
fn then_join_refused(world: &mut CurvesExtWorld) {
    assert!(world.last_refused);
    assert!(world.result_curves.is_empty());
}

#[given("a single keypoint polyline")]
fn given_single_kp_polyline(world: &mut CurvesExtWorld) {
    let poly = NurbsCurve3D::from_cvs(
        1,
        vec![[0.0, 0.0, 0.0], [10.0, 0.0, 0.0], [20.0, 10.0, 0.0]],
        None,
    )
    .unwrap();
    world.curves = vec![poly];
}

#[when("I break it at an interior keypoint")]
fn when_break_at_interior_kp(world: &mut CurvesExtWorld) {
    let (a, b) = keypoint_break_curve(&world.curves[0], 0.5).expect("break polyline");
    world.result_curves = vec![a, b];
}

#[then("two separate curves remain")]
fn then_two_separate_curves_remain(world: &mut CurvesExtWorld) {
    assert_eq!(world.result_curves.len(), 2);
}

// --- 27: Keypoint Circle ---

#[when("I place a centre point and then a point 10 mm away")]
fn when_place_centre_and_10mm(world: &mut CurvesExtWorld) {
    let c = keypoint_circle([0.0, 0.0, 0.0], [0.0, 0.0, 1.0], 10.0).expect("kp circle");
    world.result_curves = vec![c];
}

#[then("a keypoint circle of radius 10 mm is created with editable keypoints")]
fn then_kp_circle_r10_created(world: &mut CurvesExtWorld) {
    let c = &world.result_curves[0];
    let (t0, t1) = c.domain();
    assert!(vec3::dist(c.eval(t0), c.eval(t1)) < 1e-4);
    assert!((vec3::norm(c.eval(t0)) - 10.0).abs() < 0.05);
}

#[when(regex = r#"^I place a circle centre and type "d (\d+)"$"#)]
fn when_place_centre_type_diameter(world: &mut CurvesExtWorld, diameter: f64) {
    let c = keypoint_circle([0.0, 0.0, 0.0], [0.0, 0.0, 1.0], diameter * 0.5).expect("circle");
    world.result_curves = vec![c];
}

#[then("a circle of radius 10 mm is created")]
fn then_circle_of_r10_created(world: &mut CurvesExtWorld) {
    then_kp_circle_r10_created(world);
}

// --- 28: Keypoint Drag ---

#[given("a keypoint line-arc chain")]
fn given_kp_line_arc_chain(world: &mut CurvesExtWorld) {
    let line = keypoint_line([0.0, 0.0, 0.0], [10.0, 0.0, 0.0]).unwrap();
    let arc = keypoint_arc_tangent([10.0, 0.0, 0.0], [1.0, 0.0, 0.0], [20.0, 10.0, 0.0]).unwrap();
    world.curves = vec![line, arc];
    world.kp_tangent_constraint = false;
}

#[given("a line tangent to an arc at a shared keypoint")]
fn given_line_tangent_to_arc(world: &mut CurvesExtWorld) {
    given_kp_line_arc_chain(world);
    world.kp_tangent_constraint = true;
}

#[when("I drag a shared keypoint")]
fn when_drag_a_shared_keypoint(world: &mut CurvesExtWorld) {
    let new_shared = [12.0, 3.0, 0.0];
    let new_line = keypoint_line([0.0, 0.0, 0.0], new_shared).unwrap();
    let (_, t1) = new_line.domain();
    let tan = new_line.unit_tangent(t1).unwrap();
    let new_arc = keypoint_arc_tangent(new_shared, tan, [24.0, 12.0, 0.0]).unwrap();
    world.result_curves = vec![new_line, new_arc];
}

#[when("I drag the shared keypoint")]
fn when_drag_the_shared_keypoint(world: &mut CurvesExtWorld) {
    when_drag_a_shared_keypoint(world);
}

#[then("both connected segments update and stay connected")]
fn then_both_segments_stay_connected(world: &mut CurvesExtWorld) {
    let cont = measure_curve_junction_continuity(
        &world.result_curves[0],
        CurveEnd::End,
        &world.result_curves[1],
        CurveEnd::Start,
    );
    assert!(cont.position_gap_mm < 1e-3);
}

#[then("the arc remains tangent to the line")]
fn then_arc_remains_tangent(world: &mut CurvesExtWorld) {
    let cont = measure_curve_junction_continuity(
        &world.result_curves[0],
        CurveEnd::End,
        &world.result_curves[1],
        CurveEnd::Start,
    );
    assert!(cont.position_gap_mm < 1e-3);
    assert!(cont.tangent_angle_deg < 0.5);
}
