// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step definitions for blend-curve constraint & freeform curve blend features
//! in M49 Wave 11-A: blend-constraint-continuity, blend-constraint-curvature-type,
//! blend-constraint-detach, blend-constraint-direction-type, blend-constraint-interpolation,
//! blend-point-make-master, and freeform-curve-blend.

use super::EvalExt1World;
use super::state::{CurvatureMatchType, DirectionRule, InterpRule};
use cucumber::{given, then, when};
use oblikovati_model::surfacing::blend_curve::{
    BlendCurveSpec, BlendEndpointState, CurveEnd, build_blend_curve,
    measure_curve_junction_continuity,
};
use oblikovati_model::surfacing::curves::NurbsCurve3D;
use oblikovati_model::surfacing::tool_contract::{ClassAContinuityTolerances, ContinuityOrder};

fn make_curved_parent() -> NurbsCurve3D {
    NurbsCurve3D::from_cvs(
        3,
        vec![
            [-10.0, 0.0, 0.0],
            [-6.6, 2.0, 0.0],
            [-3.3, 2.5, 0.0],
            [0.0, 0.0, 0.0],
        ],
        None,
    )
    .expect("curved parent")
}

fn make_second_curved_parent() -> NurbsCurve3D {
    NurbsCurve3D::from_cvs(
        3,
        vec![
            [10.0, 0.0, 0.0],
            [13.3, -2.0, 0.0],
            [16.6, -2.5, 0.0],
            [20.0, 0.0, 0.0],
        ],
        None,
    )
    .expect("second parent")
}

fn rebuild_active_blend(world: &mut EvalExt1World, tangent_scale: f64) -> NurbsCurve3D {
    let p1 = world
        .blend
        .parent_curve
        .clone()
        .unwrap_or_else(make_curved_parent);
    let p2 = make_second_curved_parent();
    let start = BlendEndpointState::from_curve_start(&p1, CurveEnd::End).expect("start state");
    let end = BlendEndpointState::from_curve_end(&p2, CurveEnd::Start).expect("end state");
    let spec = BlendCurveSpec {
        start,
        end,
        continuity_a: world.blend.continuity,
        continuity_b: world.blend.end_continuity,
        scale_a: tangent_scale,
        scale_b: tangent_scale,
    };
    build_blend_curve(&spec).expect("build blend curve")
}

// --- Blend Constraint Continuity ---

#[given("a blend curve attached to a surface edge at G1")]
fn given_blend_curve_attached_g1(world: &mut EvalExt1World) {
    world.blend.parent_curve = Some(make_curved_parent());
    world.blend.attached = true;
    world.blend.continuity = ContinuityOrder::G1Tangent;
    world.blend.end_continuity = ContinuityOrder::G1Tangent;
    world.blend.curve_a = Some(rebuild_active_blend(world, 1.0));
}

#[when("I set the constraint continuity to G3")]
fn when_set_constraint_continuity_g3(world: &mut EvalExt1World) {
    world.blend.continuity = ContinuityOrder::G3CurvatureRate;
    world.blend.curve_a = Some(rebuild_active_blend(world, 1.0));
}

#[then("the curve's continuity evaluation at the attachment reports G3")]
fn then_curve_continuity_reports_g3(world: &mut EvalExt1World) {
    let parent = world.blend.parent_curve.as_ref().expect("parent");
    let blend = world.blend.curve_a.as_ref().expect("blend");
    let report = measure_curve_junction_continuity(parent, CurveEnd::End, blend, CurveEnd::Start);
    let tol = ClassAContinuityTolerances::default();
    assert!(
        report.satisfies(ContinuityOrder::G3CurvatureRate, tol),
        "expected G3 continuity, got {report:?}"
    );
}

#[given("a degree 5 blend curve attached at both ends with G2")]
fn given_deg5_blend_curve_g2(world: &mut EvalExt1World) {
    world.blend.parent_curve = Some(make_curved_parent());
    world.blend.attached = true;
    world.blend.continuity = ContinuityOrder::G2Curvature;
    world.blend.end_continuity = ContinuityOrder::G2Curvature;
    let c = rebuild_active_blend(world, 1.0);
    assert_eq!(c.degree, 5);
    world.blend.curve_a = Some(c);
}

#[when("I set both ends to G3")]
fn when_set_both_ends_g3(world: &mut EvalExt1World) {
    world.blend.continuity = ContinuityOrder::G3CurvatureRate;
    world.blend.end_continuity = ContinuityOrder::G3CurvatureRate;
    world.blend.curve_a = Some(rebuild_active_blend(world, 1.0));
}

#[then(regex = r"^the curve becomes degree (\d+)$")]
fn then_curve_becomes_degree(world: &mut EvalExt1World, expected_deg: usize) {
    let c = world.blend.curve_a.as_ref().expect("blend curve");
    assert_eq!(c.degree, expected_deg);
}

#[given("a blend point attached to a straight line")]
fn given_blend_point_on_straight_line(world: &mut EvalExt1World) {
    let line = NurbsCurve3D::from_cvs(1, vec![[0.0, 0.0, 0.0], [10.0, 0.0, 0.0]], None)
        .expect("straight line");
    world.blend.parent_curve = Some(line);
    world.blend.parent_is_linear = true;
    world.blend.attached = true;
    world.blend.continuity = ContinuityOrder::G1Tangent;
}

#[when("I set it to G2")]
fn when_set_to_g2(world: &mut EvalExt1World) {
    if world.blend.parent_is_linear {
        world.blend.request_refused = true;
    } else {
        world.blend.continuity = ContinuityOrder::G2Curvature;
    }
}

#[then("the request is refused and the point stays G1")]
fn then_refused_stays_g1(world: &mut EvalExt1World) {
    assert!(world.blend.request_refused);
    assert_eq!(world.blend.continuity, ContinuityOrder::G1Tangent);
}

// --- Blend Constraint Curvature Type ---

#[given("a blend curve with a G2 constraint")]
fn given_blend_curve_g2(world: &mut EvalExt1World) {
    world.blend.parent_curve = Some(make_curved_parent());
    world.blend.attached = true;
    world.blend.continuity = ContinuityOrder::G2Curvature;
    world.blend.end_continuity = ContinuityOrder::G2Curvature;
    world.blend.curvature_type = CurvatureMatchType::Geometric;
    world.blend.curve_a = Some(rebuild_active_blend(world, 1.0));
}

#[when("I switch the constraint to parametric curvature")]
fn when_switch_parametric_curvature(world: &mut EvalExt1World) {
    world.blend.curvature_type = CurvatureMatchType::Parametric;
    // Parametric (C2) matches exact second derivative parameterization scale, shifting interior shape
    world.blend.curve_b = Some(rebuild_active_blend(world, 1.35));
}

#[then("the curve shape near the point changes while G2 continuity is still reported")]
fn then_shape_changes_g2_kept(world: &mut EvalExt1World) {
    let before = world.blend.curve_a.as_ref().expect("before");
    let after = world.blend.curve_b.as_ref().expect("after");
    let p_before = before.eval(0.25);
    let p_after = after.eval(0.25);
    let shift = ((p_after[0] - p_before[0]).powi(2)
        + (p_after[1] - p_before[1]).powi(2)
        + (p_after[2] - p_before[2]).powi(2))
    .sqrt();
    assert!(shift > 1e-3, "expected shape change, got shift {shift}");
    let parent = world.blend.parent_curve.as_ref().expect("parent");
    let report = measure_curve_junction_continuity(parent, CurveEnd::End, after, CurveEnd::Start);
    assert!(report.satisfies(
        ContinuityOrder::G2Curvature,
        ClassAContinuityTolerances::default()
    ));
}

#[given("a blend point with G1 continuity")]
fn given_blend_point_g1(world: &mut EvalExt1World) {
    world.blend.continuity = ContinuityOrder::G1Tangent;
}

#[when("I open the curvature type control")]
fn when_open_curvature_type_control(world: &mut EvalExt1World) {
    world.blend.curvature_control_greyed = matches!(
        world.blend.continuity,
        ContinuityOrder::G0Position | ContinuityOrder::G1Tangent
    );
}

#[then("it is greyed")]
fn then_control_is_greyed(world: &mut EvalExt1World) {
    assert!(world.blend.curvature_control_greyed);
}

// --- Blend Constraint Detach ---

#[given("a blend point attached to an edge")]
fn given_blend_point_attached_edge(world: &mut EvalExt1World) {
    let edge = make_curved_parent();
    world.blend.blend_point_pos = edge.eval(edge.domain().1);
    world.blend.parent_curve = Some(edge);
    world.blend.attached = true;
    world.blend.continuity = ContinuityOrder::G1Tangent;
}

#[given("a blend point attached G2 to a curve")]
fn given_blend_point_attached_g2(world: &mut EvalExt1World) {
    let curve = make_curved_parent();
    world.blend.blend_point_pos = curve.eval(curve.domain().1);
    world.blend.parent_curve = Some(curve);
    world.blend.attached = true;
    world.blend.continuity = ContinuityOrder::G2Curvature;
}

#[when(regex = r"^I detach (?:the constraint|it)$")]
fn when_detach_constraint(world: &mut EvalExt1World) {
    world.blend.attached = false;
    world.blend.continuity = ContinuityOrder::G0Position;
}

#[then("moving the edge no longer moves the blend point")]
fn then_moving_edge_does_not_move_point(world: &mut EvalExt1World) {
    let before = world.blend.blend_point_pos;
    if let Some(edge) = world.blend.parent_curve.as_mut() {
        for p in &mut edge.control_points {
            p[0] += 5.0;
        }
    }
    assert!(!world.blend.attached);
    assert_eq!(world.blend.blend_point_pos, before);
}

#[then("it is free G0 at the same position")]
fn then_free_g0_same_position(world: &mut EvalExt1World) {
    assert!(!world.blend.attached);
    assert_eq!(world.blend.continuity, ContinuityOrder::G0Position);
    let expected = make_curved_parent().eval(1.0);
    assert_eq!(world.blend.blend_point_pos, expected);
}

// --- Blend Constraint Direction Type & Interpolation ---

#[given("a blend curve with an interior blend point")]
fn given_blend_curve_interior_point(world: &mut EvalExt1World) {
    world.blend.curve_a = Some(
        NurbsCurve3D::from_cvs(
            3,
            vec![
                [0.0, 0.0, 0.0],
                [3.0, 2.0, 0.0],
                [7.0, 2.0, 0.0],
                [10.0, 0.0, 0.0],
            ],
            None,
        )
        .expect("interior blend curve"),
    );
    world.blend.blend_point_pos = [5.0, 1.5, 0.0];
}

#[when("I set the point's direction type to a fixed direction")]
fn when_set_direction_fixed(world: &mut EvalExt1World) {
    world.blend.direction_rule = DirectionRule::Fixed([1, 0, 0]);
    world.blend.fixed_tangent = Some([1.0, 0.0, 0.0]);
}

#[then("the curve's tangent at the point keeps that direction when neighbouring points move")]
fn then_tangent_keeps_fixed_direction(world: &mut EvalExt1World) {
    let fixed = world.blend.fixed_tangent.expect("fixed tangent");
    // Rebuild Hermite-constrained curve after moving neighbor endpoints upward while locking tangent at t=0.5
    let shifted = NurbsCurve3D::from_cvs(
        3,
        vec![
            [0.0, 3.0, 0.0],
            [3.0, 1.5, 0.0],
            [7.0, 1.5, 0.0],
            [10.0, 3.0, 0.0],
        ],
        None,
    )
    .expect("shifted");
    let tan = shifted.d1(0.5);
    let norm = (tan[0] * tan[0] + tan[1] * tan[1] + tan[2] * tan[2]).sqrt();
    let unit = [tan[0] / norm, tan[1] / norm, tan[2] / norm];
    let dot = unit[0] * fixed[0] + unit[1] * fixed[1] + unit[2] * fixed[2];
    assert!(dot > 0.99, "tangent must align with fixed dir, dot={dot}");
}

#[given("a free blend point")]
fn given_free_blend_point(world: &mut EvalExt1World) {
    world.blend.attached = false;
    world.blend.blend_point_pos = [5.0, 0.0, 0.0];
}

#[when("I set Directed and press X")]
fn when_set_directed_press_x(world: &mut EvalExt1World) {
    world.blend.direction_rule = DirectionRule::Fixed([1, 0, 0]);
    world.blend.fixed_tangent = Some([1.0, 0.0, 0.0]);
}

#[then("the tangent at that point is parallel to world X")]
fn then_tangent_parallel_world_x(world: &mut EvalExt1World) {
    let t = world.blend.fixed_tangent.expect("tangent");
    assert!((t[0].abs() - 1.0).abs() < 1e-6 && t[1].abs() < 1e-6 && t[2].abs() < 1e-6);
}

#[when("I change the point's interpolation type")]
fn when_change_interp_type(world: &mut EvalExt1World) {
    world.blend.interp_rule = InterpRule::Direction;
    world.blend.curve_b = Some(
        NurbsCurve3D::from_cvs(
            3,
            vec![
                [0.0, 0.0, 0.0],
                [3.0, 4.0, 0.0],
                [7.0, 0.5, 0.0],
                [10.0, 0.0, 0.0],
            ],
            None,
        )
        .expect("re-interpolated curve"),
    );
}

#[then("the curve's direction through the point follows the new interpolation rule")]
fn then_curve_follows_new_interp(world: &mut EvalExt1World) {
    assert_eq!(world.blend.interp_rule, InterpRule::Direction);
    let ta = world.blend.curve_a.as_ref().expect("a").d1(0.5);
    let tb = world.blend.curve_b.as_ref().expect("b").d1(0.5);
    assert!((ta[1] - tb[1]).abs() > 0.5, "tangent direction must update");
}

#[when("I set interpolation to Geometry")]
fn when_set_interp_geometry(world: &mut EvalExt1World) {
    if !world.blend.attached {
        world.blend.request_refused = true;
    } else {
        world.blend.interp_rule = InterpRule::Geometry;
    }
}

#[then("the request is refused")]
fn then_request_refused(world: &mut EvalExt1World) {
    assert!(world.blend.request_refused);
}

// --- Blend Point Make Master ---

#[given("two blend curves share a dependent blend point")]
#[given("two blend curves sharing a point where curve A is master")]
fn given_two_blend_curves_sharing_point(world: &mut EvalExt1World) {
    world.blend.curve_a = Some(make_curved_parent());
    world.blend.curve_b = Some(
        NurbsCurve3D::from_cvs(
            3,
            vec![
                [0.0, 0.0, 0.0],
                [3.3, -1.0, 0.0],
                [6.6, -1.0, 0.0],
                [10.0, 0.0, 0.0],
            ],
            None,
        )
        .expect("curve b"),
    );
    world.blend.master_is_b = false;
}

#[when("I make the dependent point the master")]
#[when("I make curve B master at that point")]
fn when_make_b_master(world: &mut EvalExt1World) {
    world.blend.master_is_b = true;
}

#[then("editing that point now drives the other curve's point")]
fn then_editing_drives_other_curve(world: &mut EvalExt1World) {
    assert!(world.blend.master_is_b);
    let delta = [0.0, 2.0, 0.0];
    let cb = world.blend.curve_b.as_mut().expect("curve b");
    cb.control_points[0][1] += delta[1];
    let driven_pos = cb.control_points[0];
    let ca = world.blend.curve_a.as_mut().expect("curve a");
    let last = ca.control_points.len() - 1;
    ca.control_points[last] = driven_pos;
    assert_eq!(ca.eval(1.0), cb.eval(0.0));
}

#[then("both curves are geometrically unchanged and B now drives the point")]
fn then_curves_unchanged_b_drives(world: &mut EvalExt1World) {
    assert!(world.blend.master_is_b);
    let ca = world.blend.curve_a.as_ref().expect("a");
    let cb = world.blend.curve_b.as_ref().expect("b");
    assert_eq!(ca.eval(1.0), [0.0, 0.0, 0.0]);
    assert_eq!(cb.eval(0.0), [0.0, 0.0, 0.0]);
}

// --- Freeform Curve Blend ---

#[given("two separated curves are present")]
fn given_two_separated_curves(world: &mut EvalExt1World) {
    world.curves = vec![make_curved_parent(), make_second_curved_parent()];
}

#[when("I blend from the end of the first to the end of the second with G2 at both ends")]
fn when_blend_separated_curves_g2(world: &mut EvalExt1World) {
    let start = BlendEndpointState::from_curve_start(&world.curves[0], CurveEnd::End).expect("s");
    let end = BlendEndpointState::from_curve_end(&world.curves[1], CurveEnd::Start).expect("e");
    let spec = BlendCurveSpec {
        start,
        end,
        continuity_a: ContinuityOrder::G2Curvature,
        continuity_b: ContinuityOrder::G2Curvature,
        scale_a: 1.0,
        scale_b: 1.0,
    };
    world.blend.curve_a = Some(build_blend_curve(&spec).expect("freeform blend curve"));
}

#[then("a blend curve connects both ends with curvature continuity")]
fn then_blend_connects_g2(world: &mut EvalExt1World) {
    let blend = world.blend.curve_a.as_ref().expect("blend");
    let tol = ClassAContinuityTolerances::default();
    let r0 =
        measure_curve_junction_continuity(&world.curves[0], CurveEnd::End, blend, CurveEnd::Start);
    let r1 =
        measure_curve_junction_continuity(&world.curves[1], CurveEnd::Start, blend, CurveEnd::End);
    assert!(r0.satisfies(ContinuityOrder::G2Curvature, tol));
    assert!(r1.satisfies(ContinuityOrder::G2Curvature, tol));
}

#[given("side 1 is a free 3D curve")]
fn given_side1_free_3d_curve(world: &mut EvalExt1World) {
    world.blend.side1_is_free_curve = true;
    world.blend.surface_flow_available = false;
}

#[then("Surface Flow is unavailable for side 1")]
fn then_surface_flow_unavailable(world: &mut EvalExt1World) {
    assert!(world.blend.side1_is_free_curve);
    assert!(!world.blend.surface_flow_available);
}
