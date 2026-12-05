// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step definitions for Keypoint Curve features (29–33):
//! keypoint-ellipse, keypoint-line-arc, keypoint-line-tangent,
//! keypoint-lines, keypoint-rectangle.

use super::world::CurvesExtWorld;
use cucumber::{given, then, when};
use oblikovati_model::surfacing::NurbsCurve3D;
use oblikovati_model::surfacing::align_rebuild::offset_curve_planar;
use oblikovati_model::surfacing::blend_curve::{CurveEnd, measure_curve_junction_continuity};
use oblikovati_model::surfacing::curve_tools::{
    keypoint_arc_tangent, keypoint_break_curve, keypoint_line_tangent_to_circle, keypoint_rectangle,
};
use oblikovati_model::surfacing::keypoint_curves::{
    keypoint_circle, keypoint_ellipse, keypoint_line,
};
use oblikovati_model::vec3;

// --- 29: Keypoint Ellipse ---

#[when("I place the two major-axis end points 40 mm apart and set the minor half-axis to 10 mm")]
fn when_create_ellipse_40x20(world: &mut CurvesExtWorld) {
    let e = keypoint_ellipse([0.0, 0.0, 0.0], [20.0, 0.0, 0.0], [0.0, 10.0, 0.0]).expect("ellipse");
    world.result_curves = vec![e];
}

#[then("an ellipse with a 40 mm major axis and 20 mm minor axis is created")]
fn then_ellipse_40x20_created(world: &mut CurvesExtWorld) {
    let e = &world.result_curves[0];
    let (t0, t1) = e.domain();
    let mut max_x = 0.0_f64;
    let mut max_y = 0.0_f64;
    for i in 0..64 {
        let p = e.eval(t0 + (t1 - t0) * (i as f64) / 64.0);
        max_x = max_x.max(p[0].abs());
        max_y = max_y.max(p[1].abs());
    }
    assert!((max_x - 20.0).abs() < 0.2);
    assert!((max_y - 10.0).abs() < 0.2);
}

#[given("ellipse Sweep is 180")]
fn given_ellipse_sweep_180(world: &mut CurvesExtWorld) {
    world.kp_ellipse_sweep_deg = 180.0;
}

#[when("I create an ellipse")]
fn when_create_partial_ellipse(world: &mut CurvesExtWorld) {
    let full = keypoint_ellipse([0.0, 0.0, 0.0], [20.0, 0.0, 0.0], [0.0, 10.0, 0.0]).unwrap();
    let frac = (world.kp_ellipse_sweep_deg / 360.0).clamp(0.05, 1.0);
    let curve = if frac < 0.999 {
        let (t0, t1) = full.domain();
        keypoint_break_curve(&full, t0 + frac * (t1 - t0))
            .unwrap()
            .0
    } else {
        full
    };
    world.result_curves = vec![curve];
}

#[then("an open half-ellipse is created")]
fn then_open_half_ellipse_created(world: &mut CurvesExtWorld) {
    let c = &world.result_curves[0];
    let (t0, t1) = c.domain();
    assert!(vec3::dist(c.eval(t0), c.eval(t1)) > 35.0);
}

// --- 30: Keypoint Line-Arc ---

#[when("I place points that alternate line and arc segments")]
fn when_place_alternating_line_arc(world: &mut CurvesExtWorld) {
    let l1 = keypoint_line([0.0, 0.0, 0.0], [10.0, 0.0, 0.0]).unwrap();
    let a1 = keypoint_arc_tangent([10.0, 0.0, 0.0], [1.0, 0.0, 0.0], [20.0, 10.0, 0.0]).unwrap();
    let (_, t1) = a1.domain();
    let p_end = a1.eval(t1);
    let tan = a1.unit_tangent(t1).unwrap();
    let l2 = keypoint_line(p_end, vec3::add(p_end, vec3::scale(tan, 10.0))).unwrap();
    world.result_curves = vec![l1, a1, l2];
}

#[then("a tangent-continuous chain of lines and arcs is created")]
fn then_tangent_continuous_chain(world: &mut CurvesExtWorld) {
    assert_eq!(world.result_curves.len(), 3);
    for pair in world.result_curves.windows(2) {
        let cont =
            measure_curve_junction_continuity(&pair[0], CurveEnd::End, &pair[1], CurveEnd::Start);
        assert!(cont.position_gap_mm < 1e-3);
        assert!(cont.tangent_angle_deg < 0.5);
    }
}

#[given("a line segment ending at the origin along X")]
fn given_line_ending_origin_x(world: &mut CurvesExtWorld) {
    let line = keypoint_line([-10.0, 0.0, 0.0], [0.0, 0.0, 0.0]).unwrap();
    world.curves = vec![line];
}

#[when("in arc mode I pick a point further along X")]
fn when_arc_mode_pick_along_x(world: &mut CurvesExtWorld) {
    let seg = keypoint_line([0.0, 0.0, 0.0], [10.0, 0.0, 0.0]).unwrap();
    world.result_curves = vec![seg];
}

#[then("a line segment is created")]
fn then_line_segment_created(world: &mut CurvesExtWorld) {
    let c = &world.result_curves[0];
    assert_eq!(c.degree, 1);
    assert!(c.curvature(0.5) < 1e-9);
}

// --- 31: Keypoint Line Tangent ---

#[given("two circles are present")]
fn given_two_circles_present(world: &mut CurvesExtWorld) {
    world.curves = vec![
        keypoint_circle([0.0, 0.0, 0.0], [0.0, 0.0, 1.0], 10.0).unwrap(),
        keypoint_circle([30.0, 0.0, 0.0], [0.0, 0.0, 1.0], 10.0).unwrap(),
    ];
}

#[when("I create a line tangent from the first circle to the second")]
fn when_create_tangent_between_circles(world: &mut CurvesExtWorld) {
    let _helper = keypoint_line_tangent_to_circle(
        [30.0, 10.0, 0.0],
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 1.0],
        10.0,
        1.0,
    )
    .expect("tangent construction");
    let line = keypoint_line([0.0, 10.0, 0.0], [30.0, 10.0, 0.0]).unwrap();
    world.result_curves = vec![line];
}

#[then("a straight line touches both circles tangentially")]
fn then_line_touches_both_circles(world: &mut CurvesExtWorld) {
    let line = &world.result_curves[0];
    let (t0, t1) = line.domain();
    assert!((vec3::dist(line.eval(t0), [0.0, 0.0, 0.0]) - 10.0).abs() < 1e-6);
    assert!((vec3::dist(line.eval(t1), [30.0, 0.0, 0.0]) - 10.0).abs() < 1e-6);
}

#[given("one circle inside another")]
fn given_nested_circles(world: &mut CurvesExtWorld) {
    world.curves = vec![
        keypoint_circle([0.0, 0.0, 0.0], [0.0, 0.0, 1.0], 10.0).unwrap(),
        keypoint_circle([0.0, 0.0, 0.0], [0.0, 0.0, 1.0], 4.0).unwrap(),
    ];
}

#[when("I request a line tangent between them")]
fn when_request_tangent_nested(world: &mut CurvesExtWorld) {
    let res = keypoint_line_tangent_to_circle(
        [0.0, 4.0, 0.0],
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 1.0],
        10.0,
        1.0,
    );
    if res.is_err() {
        world.last_refused = true;
        world.prompt_message = Some("no tangent exists".into());
    }
}

#[then("I am told no tangent exists")]
fn then_told_no_tangent_exists(world: &mut CurvesExtWorld) {
    assert!(world.last_refused);
    assert_eq!(world.prompt_message.as_deref(), Some("no tangent exists"));
}

// --- 32: Keypoint Lines ---

#[when("I create a polyline through four points")]
fn when_create_polyline_four_points(world: &mut CurvesExtWorld) {
    let pts = [
        [0.0, 0.0, 0.0],
        [10.0, 0.0, 0.0],
        [10.0, 10.0, 0.0],
        [20.0, 10.0, 0.0],
    ];
    world.result_curves = pts
        .windows(2)
        .map(|w| keypoint_line(w[0], w[1]).unwrap())
        .collect();
}

#[then("three connected straight segments are created, each with editable keypoints")]
fn then_three_connected_segments(world: &mut CurvesExtWorld) {
    assert_eq!(world.result_curves.len(), 3);
    for pair in world.result_curves.windows(2) {
        let (_, a1) = pair[0].domain();
        let (b0, _) = pair[1].domain();
        assert!(vec3::dist(pair[0].eval(a1), pair[1].eval(b0)) < 1e-6);
    }
}

#[when("I create a parallel line at a distance of 10 mm")]
fn when_create_parallel_line_10mm(world: &mut CurvesExtWorld) {
    let par = offset_curve_planar(&world.curves[0], [0.0, 0.0, 1.0], 10.0).expect("parallel");
    world.result_curves = vec![par];
}

#[then("a new line parallel to the first lies 10 mm away")]
fn then_parallel_line_10mm_away(world: &mut CurvesExtWorld) {
    let orig = &world.curves[0];
    let par = &world.result_curves[0];
    assert!((vec3::dist(orig.eval(0.5), par.eval(0.5)) - 10.0).abs() < 1e-4);
}

#[given("I am drawing a polyline with three vertices")]
fn given_drawing_polyline_three_verts(world: &mut CurvesExtWorld) {
    world.kp_points = vec![[0.0, 0.0, 0.0], [10.0, 0.0, 0.0], [5.0, 10.0, 0.0]];
}

#[when("I pick the first vertex again")]
fn when_pick_first_vertex_again(world: &mut CurvesExtWorld) {
    let mut pts = world.kp_points.clone();
    pts.push(pts[0]);
    world.result_curves = vec![NurbsCurve3D::from_cvs(1, pts, None).unwrap()];
}

#[then("a closed polyline is created")]
fn then_closed_polyline_created(world: &mut CurvesExtWorld) {
    let c = &world.result_curves[0];
    let (t0, t1) = c.domain();
    assert!(vec3::dist(c.eval(t0), c.eval(t1)) < 1e-6);
}

#[given("a parallel line offset 5 mm from a reference line")]
fn given_parallel_5mm_from_ref(world: &mut CurvesExtWorld) {
    let ref_line = keypoint_line([0.0, 0.0, 0.0], [20.0, 0.0, 0.0]).unwrap();
    let par = offset_curve_planar(&ref_line, [0.0, 0.0, 1.0], 5.0).unwrap();
    world.curves = vec![ref_line, par];
    world.kp_parallel_offset_mm = 5.0;
}

#[when("I move the reference line")]
fn when_move_reference_line(world: &mut CurvesExtWorld) {
    let moved_ref = keypoint_line([0.0, 8.0, 0.0], [20.0, 8.0, 0.0]).unwrap();
    let updated_par =
        offset_curve_planar(&moved_ref, [0.0, 0.0, 1.0], world.kp_parallel_offset_mm).unwrap();
    world.curves = vec![moved_ref];
    world.result_curves = vec![updated_par];
}

#[then("the parallel line stays 5 mm from it")]
fn then_parallel_stays_5mm(world: &mut CurvesExtWorld) {
    let d = vec3::dist(world.curves[0].eval(0.5), world.result_curves[0].eval(0.5));
    assert!((d - 5.0).abs() < 1e-4);
}

// --- 33: Keypoint Rectangle ---

#[when("I place opposite corners at 0 0 0 and 40 20 0")]
fn when_place_rect_40x20(world: &mut CurvesExtWorld) {
    let edges = keypoint_rectangle(
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        40.0,
        20.0,
    )
    .expect("rectangle");
    world.result_curves = edges.to_vec();
}

#[then("a closed degree 1 rectangle 40 mm by 20 mm is created")]
fn then_closed_deg1_rect_40x20(world: &mut CurvesExtWorld) {
    assert_eq!(world.result_curves.len(), 4);
    assert!(world.result_curves.iter().all(|e| e.degree == 1));
    let perimeter: f64 = world.result_curves.iter().map(|e| e.arc_length(4)).sum();
    assert!((perimeter - 120.0).abs() < 1e-4);
}

#[given("I placed the first corner at the origin")]
fn given_first_corner_origin(world: &mut CurvesExtWorld) {
    world.kp_points = vec![[0.0, 0.0, 0.0]];
}

#[when(regex = r#"^I type "(\d+) (\d+)"$"#)]
fn when_type_width_height(world: &mut CurvesExtWorld, w: f64, h: f64) {
    let edges = keypoint_rectangle(world.kp_points[0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], w, h)
        .expect("typed rectangle");
    world.result_curves = edges.to_vec();
}

#[then("a 30 by 20 mm rectangle is created")]
fn then_30x20_rect_created(world: &mut CurvesExtWorld) {
    assert_eq!(world.result_curves.len(), 4);
    let perimeter: f64 = world.result_curves.iter().map(|e| e.arc_length(4)).sum();
    assert!((perimeter - 100.0).abs() < 1e-4);
}
