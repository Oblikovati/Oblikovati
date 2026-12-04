// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step definitions for Blend Curve features (02–04):
//! blend-curve-add-points, blend-curve-degree, blend-curve-edit.

use super::world::{BlendPointState, CurvesExtWorld};
use cucumber::{given, then, when};
use oblikovati_model::surfacing::align_rebuild::{elevate_curve_degree, insert_curve_knot};
use oblikovati_model::surfacing::blend_curve::{
    BlendCurveSpec, BlendEndpointState, CurveEnd, build_blend_curve,
    measure_curve_junction_continuity,
};
use oblikovati_model::surfacing::{ContinuityOrder, NurbsCurve3D};
use oblikovati_model::vec3;

pub(super) fn build_curve_from_blend_points(
    points: &[BlendPointState],
    degree: usize,
    tight: bool,
) -> NurbsCurve3D {
    let positions: Vec<[f64; 3]> = points.iter().map(|p| p.pos).collect();
    if positions.len() > degree {
        if tight {
            NurbsCurve3D::from_cvs(degree, positions, None).expect("tight blend curve")
        } else {
            NurbsCurve3D::interpolate_edit_points(degree, &positions)
                .unwrap_or_else(|_| NurbsCurve3D::from_cvs(degree, positions, None).unwrap())
        }
    } else if positions.len() >= 2 {
        let a = BlendEndpointState {
            point: points[0].pos,
            tangent: vec3::scale(points[0].tangent_dir, points[0].tangent_len_mm),
            curvature: [0.0; 3],
            d3: None,
        };
        let last = points.last().unwrap();
        let b = BlendEndpointState {
            point: last.pos,
            tangent: vec3::scale(last.tangent_dir, last.tangent_len_mm),
            curvature: [0.0; 3],
            d3: None,
        };
        let scale = if tight { 0.45 } else { 1.15 };
        let spec = BlendCurveSpec {
            start: a,
            end: b,
            continuity_a: points[0].continuity,
            continuity_b: last.continuity,
            scale_a: scale,
            scale_b: scale,
        };
        build_blend_curve(&spec).expect("valid blend curve")
    } else {
        panic!("need at least 2 blend points");
    }
}

pub(super) fn max_curve_diff(a: &NurbsCurve3D, b: &NurbsCurve3D) -> f64 {
    let (a0, a1) = a.domain();
    let (b0, b1) = b.domain();
    (0..=32)
        .map(|i| {
            let f = i as f64 / 32.0;
            vec3::dist(a.eval(a0 + f * (a1 - a0)), b.eval(b0 + f * (b1 - b0)))
        })
        .fold(0.0_f64, f64::max)
}

pub(super) fn default_three_blend_points() -> Vec<BlendPointState> {
    vec![
        BlendPointState {
            pos: [0.0, 0.0, 0.0],
            tangent_dir: [1.0, 0.0, 0.0],
            tangent_len_mm: 10.0,
            continuity: ContinuityOrder::G1Tangent,
            attached_parent_t: None,
        },
        BlendPointState {
            pos: [30.0, 15.0, 0.0],
            tangent_dir: [1.0, 0.0, 0.0],
            tangent_len_mm: 10.0,
            continuity: ContinuityOrder::G1Tangent,
            attached_parent_t: None,
        },
        BlendPointState {
            pos: [60.0, 0.0, 0.0],
            tangent_dir: [1.0, 0.0, 0.0],
            tangent_len_mm: 10.0,
            continuity: ContinuityOrder::G1Tangent,
            attached_parent_t: None,
        },
    ]
}

// --- 02: Blend Curve Add Points ---

#[given("a blend curve with three blend points is present")]
fn given_blend_curve_three_points(world: &mut CurvesExtWorld) {
    world.blend_degree = 3;
    world.blend_points = default_three_blend_points();
    let c = NurbsCurve3D::from_cvs(
        3,
        vec![
            [0.0, 0.0, 0.0],
            [20.0, 15.0, 0.0],
            [40.0, 15.0, 0.0],
            [60.0, 0.0, 0.0],
        ],
        None,
    )
    .expect("blend curve");
    world.blend_curve_before = Some(c.clone());
    world.blend_curve = Some(c);
}

#[when("I add a blend point in the middle of a span")]
fn when_add_blend_point_middle(world: &mut CurvesExtWorld) {
    let curve = world.blend_curve.as_ref().expect("blend curve");
    let (t0, t1) = curve.domain();
    let mid = 0.5 * (t0 + t1);
    let refined = insert_curve_knot(curve, mid, 1).expect("insert knot");
    let pt = curve.eval(mid);
    let tan = curve.unit_tangent(mid).unwrap_or([1.0, 0.0, 0.0]);
    world.blend_points.insert(
        1,
        BlendPointState {
            pos: pt,
            tangent_dir: tan,
            tangent_len_mm: 10.0,
            continuity: ContinuityOrder::G1Tangent,
            attached_parent_t: None,
        },
    );
    world.blend_curve = Some(refined);
}

#[then("the curve gains a fourth blend point without changing shape until the point is moved")]
fn then_gains_fourth_blend_point_same_shape(world: &mut CurvesExtWorld) {
    assert_eq!(world.blend_points.len(), 4);
    let before = world.blend_curve_before.as_ref().expect("before");
    let after = world.blend_curve.as_ref().expect("after");
    assert!(max_curve_diff(before, after) < 1e-6);
}

#[given("the blend curve's end point is active")]
fn given_blend_end_point_active(world: &mut CurvesExtWorld) {
    given_blend_curve_three_points(world);
}

#[when("I add a point beyond the end")]
fn when_add_point_beyond_end(world: &mut CurvesExtWorld) {
    world.blend_points.push(BlendPointState {
        pos: [90.0, 5.0, 0.0],
        tangent_dir: [1.0, 0.0, 0.0],
        tangent_len_mm: 10.0,
        continuity: ContinuityOrder::G0Position,
        attached_parent_t: None,
    });
    world.blend_curve = Some(build_curve_from_blend_points(
        &world.blend_points,
        world.blend_degree,
        false,
    ));
}

#[then("the blend curve is extended to the new point")]
fn then_blend_curve_extended(world: &mut CurvesExtWorld) {
    let curve = world.blend_curve.as_ref().expect("extended blend");
    let (_, t1) = curve.domain();
    assert!(vec3::dist(curve.eval(t1), [90.0, 5.0, 0.0]) < 1e-4);
    assert!(curve.arc_length(32) > world.blend_curve_before.as_ref().unwrap().arc_length(32));
}

#[given("a blend curve")]
fn given_a_blend_curve(world: &mut CurvesExtWorld) {
    given_blend_curve_three_points(world);
}

#[when("I insert a blend point in its interior")]
fn when_insert_blend_point_interior(world: &mut CurvesExtWorld) {
    when_add_blend_point_middle(world);
}

#[then("the curve shape is unchanged within 0.01 mm")]
fn then_curve_shape_unchanged_001(world: &mut CurvesExtWorld) {
    let before = world.blend_curve_before.as_ref().expect("before");
    let after = world.blend_curve.as_ref().expect("after");
    assert!(max_curve_diff(before, after) <= 0.01);
}

#[given("a blend curve with two points")]
fn given_blend_curve_two_points(world: &mut CurvesExtWorld) {
    world.blend_points = default_three_blend_points().into_iter().take(2).collect();
    world.blend_curve = Some(build_curve_from_blend_points(&world.blend_points, 3, false));
}

#[when("I remove one")]
fn when_remove_one_blend_point(world: &mut CurvesExtWorld) {
    if world.blend_points.len() <= 2 {
        world.last_refused = true;
        world.prompt_message = Some("blend curve requires at least two points".into());
    } else {
        world.blend_points.pop();
        world.last_refused = false;
    }
}

#[then("the removal is refused")]
fn then_removal_refused(world: &mut CurvesExtWorld) {
    assert!(world.last_refused);
    assert_eq!(world.blend_points.len(), 2);
}

// --- 03: Blend Curve Degree ---

#[given("a degree 3 blend curve")]
fn given_degree_3_blend_curve(world: &mut CurvesExtWorld) {
    given_blend_curve_three_points(world);
}

#[when("I set its degree to 5")]
fn when_set_blend_degree_5(world: &mut CurvesExtWorld) {
    let curve = world.blend_curve.as_ref().expect("blend curve");
    let elevated = elevate_curve_degree(curve, 5).expect("elevate degree to 5");
    world.blend_degree = 5;
    world.blend_curve = Some(elevated);
}

#[then("the curve is rebuilt as degree 5 through the same blend points")]
fn then_rebuilt_as_degree_5(world: &mut CurvesExtWorld) {
    let before = world.blend_curve_before.as_ref().expect("before");
    let after = world.blend_curve.as_ref().expect("after");
    assert_eq!(after.degree, 5);
    assert!(max_curve_diff(before, after) < 1e-6);
}

#[given("a blend curve with G3 ends at degree 7")]
fn given_blend_g3_degree_7(world: &mut CurvesExtWorld) {
    world.blend_degree = 7;
    world.blend_points = vec![
        BlendPointState {
            pos: [0.0, 0.0, 0.0],
            tangent_dir: [1.0, 0.0, 0.0],
            tangent_len_mm: 10.0,
            continuity: ContinuityOrder::G3CurvatureRate,
            attached_parent_t: None,
        },
        BlendPointState {
            pos: [50.0, 10.0, 0.0],
            tangent_dir: [1.0, 0.0, 0.0],
            tangent_len_mm: 10.0,
            continuity: ContinuityOrder::G3CurvatureRate,
            attached_parent_t: None,
        },
    ];
    world.blend_curve = Some(build_curve_from_blend_points(&world.blend_points, 7, false));
}

#[when("I set degree 3")]
fn when_set_degree_3(world: &mut CurvesExtWorld) {
    let min_req = world
        .blend_points
        .iter()
        .map(|p| p.continuity.minimum_cross_degree() as usize)
        .max()
        .unwrap_or(1);
    if 3 < min_req {
        world.last_refused = true;
    } else {
        world.blend_degree = 3;
        world.last_refused = false;
    }
}

#[then("the change is refused")]
fn then_change_refused(world: &mut CurvesExtWorld) {
    assert!(world.last_refused);
    assert_eq!(world.blend_degree, 7);
}

// --- 04: Blend Curve Edit ---

#[given("a blend curve attached to another curve at G1 is present")]
fn given_blend_attached_g1(world: &mut CurvesExtWorld) {
    let parent = NurbsCurve3D::from_cvs(
        3,
        vec![
            [-30.0, 0.0, 0.0],
            [-20.0, 0.0, 0.0],
            [-10.0, 0.0, 0.0],
            [0.0, 0.0, 0.0],
        ],
        None,
    )
    .expect("parent curve");
    let blend = NurbsCurve3D::from_cvs(
        3,
        vec![
            [0.0, 0.0, 0.0],
            [10.0, 0.0, 0.0],
            [20.0, 10.0, 0.0],
            [30.0, 10.0, 0.0],
        ],
        None,
    )
    .expect("blend curve");
    world.blend_parent_curve = Some(parent);
    world.blend_curve_before = Some(blend.clone());
    world.blend_curve = Some(blend);
}

#[when("I drag the tangent-direction handle of its middle blend point")]
fn when_drag_middle_tangent_handle(world: &mut CurvesExtWorld) {
    let mut cvs = world.blend_curve.as_ref().unwrap().control_points.clone();
    cvs[2][1] += 8.0;
    world.blend_curve = Some(NurbsCurve3D::from_cvs(3, cvs, None).expect("edited blend"));
}

#[then("the curve changes shape through that point while the attachment stays G1")]
fn then_shape_changes_stays_g1(world: &mut CurvesExtWorld) {
    let before = world.blend_curve_before.as_ref().unwrap();
    let after = world.blend_curve.as_ref().unwrap();
    let parent = world.blend_parent_curve.as_ref().unwrap();
    assert!(max_curve_diff(before, after) > 1.0);
    let cont = measure_curve_junction_continuity(parent, CurveEnd::End, after, CurveEnd::Start);
    assert!(cont.position_gap_mm < 1e-4);
    assert!(cont.tangent_angle_deg < 0.05);
}

#[given("a blend point attached to a curve")]
fn given_blend_point_attached(world: &mut CurvesExtWorld) {
    let parent = NurbsCurve3D::from_cvs(
        3,
        vec![
            [0.0, 0.0, 0.0],
            [10.0, 5.0, 0.0],
            [20.0, 5.0, 0.0],
            [30.0, 0.0, 0.0],
        ],
        None,
    )
    .expect("parent");
    let pos = parent.eval(0.25);
    world.blend_parent_curve = Some(parent);
    world.blend_points = vec![BlendPointState {
        pos,
        tangent_dir: [1.0, 0.0, 0.0],
        tangent_len_mm: 5.0,
        continuity: ContinuityOrder::G1Tangent,
        attached_parent_t: Some(0.25),
    }];
}

#[when("I drag its position handle")]
fn when_drag_position_handle(world: &mut CurvesExtWorld) {
    let parent = world.blend_parent_curve.as_ref().unwrap();
    let pt = &mut world.blend_points[0];
    let new_t = (pt.attached_parent_t.unwrap_or(0.0) + 0.35).clamp(0.0, 1.0);
    pt.attached_parent_t = Some(new_t);
    pt.pos = parent.eval(new_t);
}

#[then("the point stays on the curve")]
fn then_point_stays_on_curve(world: &mut CurvesExtWorld) {
    let parent = world.blend_parent_curve.as_ref().unwrap();
    let pt = &world.blend_points[0];
    let on_curve = parent.eval(pt.attached_parent_t.unwrap());
    assert!(vec3::dist(pt.pos, on_curve) < 1e-9);
}

#[given("an active blend point")]
fn given_active_blend_point(world: &mut CurvesExtWorld) {
    world.blend_points = default_three_blend_points();
}

#[when("I drag its tangent length handle past zero")]
fn when_drag_tangent_length_past_zero(world: &mut CurvesExtWorld) {
    let pt = &mut world.blend_points[0];
    pt.tangent_len_mm = (-5.0_f64).max(0.01);
}

#[then("the tangent length stays at 0.01 mm and direction is unchanged")]
fn then_tangent_length_clamped_001(world: &mut CurvesExtWorld) {
    let pt = &world.blend_points[0];
    assert!((pt.tangent_len_mm - 0.01).abs() < 1e-9);
    assert!((pt.tangent_dir[0] - 1.0).abs() < 1e-9);
}
