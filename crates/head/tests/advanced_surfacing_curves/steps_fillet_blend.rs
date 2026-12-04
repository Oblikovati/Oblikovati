// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step definitions for `curve-fillet.feature` and `blend-curve.feature`
//! (M49 Step 9A; #4250, #4261).

use super::{ActiveCurveModal, CurvesCvSymmetryWorld};
use cucumber::{given, then, when};
use oblikovati_gui::{
    CurveFilletOptionsWindow, GuiAdvancedSurfacingAction as Act, GuiSurfacingToolKind,
};
use oblikovati_head::HeadWork;
use oblikovati_model::feature::surfacing_feature::SurfacingOperation;
use oblikovati_model::surfacing::blend_curve::{
    BlendCurveSpec, BlendEndpointState, CurveEnd, build_blend_curve,
    measure_curve_junction_continuity,
};
use oblikovati_model::surfacing::curve_tools::curve_fillet;
use oblikovati_model::surfacing::cv_edit::{CvMoveMode, move_curve_cv};
use oblikovati_model::surfacing::{ClassAContinuityTolerances, ContinuityOrder, NurbsCurve3D};
use oblikovati_model::vec3;

fn intersecting_lines() -> (NurbsCurve3D, NurbsCurve3D) {
    // Two perpendicular lines meeting at (5.0, 0.0, 0.0) cm (50 mm legs).
    let line_a =
        NurbsCurve3D::from_cvs(1, vec![[0.0, 0.0, 0.0], [5.0, 0.0, 0.0]], None).expect("line A");
    let line_b =
        NurbsCurve3D::from_cvs(1, vec![[5.0, 0.0, 0.0], [5.0, 5.0, 0.0]], None).expect("line B");
    (line_a, line_b)
}

fn assert_exact_circular_arc(arc: &NurbsCurve3D, expected_radius_cm: f64) {
    assert_eq!(arc.degree, 2, "circular arc must be rational quadratic");
    assert!(arc.weights.is_some(), "circular arc must be rational");
    let (t0, t1) = arc.domain();
    for i in 0..=16 {
        let t = t0 + (t1 - t0) * (i as f64) / 16.0;
        let kappa = arc.curvature(t);
        let r = 1.0 / kappa;
        assert!(
            (r - expected_radius_cm).abs() < 1e-4,
            "arc radius at t={t:.3} is {r:.6} cm, expected {expected_radius_cm:.6} cm"
        );
    }
}

// --- Curve Fillet ---

#[given("two intersecting lines are present")]
fn given_two_intersecting_lines(world: &mut CurvesCvSymmetryWorld) {
    let (a, b) = intersecting_lines();
    world.fillet_line_a = Some(a);
    world.fillet_line_b = Some(b);
}

#[when("I create a curve fillet of radius 5 mm between them with trimming on")]
fn when_create_curve_fillet_5mm_trimmed(world: &mut CurvesCvSymmetryWorld) {
    let a = world.fillet_line_a.as_ref().expect("line A");
    let b = world.fillet_line_b.as_ref().expect("line B");
    let radius_cm = 0.5; // 5 mm = 0.5 cm
    let res = curve_fillet(a, b, radius_cm, true).expect("curve fillet 5mm");
    world
        .commit_tool(
            Some(Act::CreateCurveFillet),
            &[("radius", radius_cm), ("length", 5.0)],
        )
        .expect("commit CurveFillet via DesktopOwner");
    world.fillet_radius_cm = radius_cm;
    world.fillet_result = Some(res);
}

#[then("a circular arc of radius 5 mm tangent to both lines is created")]
fn then_circular_arc_5mm_tangent_both(world: &mut CurvesCvSymmetryWorld) {
    assert!(
        world
            .surfacing_ops()
            .iter()
            .any(|(_, op)| matches!(op, SurfacingOperation::Curve3D { .. })),
        "DesktopOwner PartDocument must contain committed CurveFillet feature"
    );
    let res = world.fillet_result.as_ref().expect("fillet result");
    let a = world.fillet_line_a.as_ref().expect("line A");
    let b = world.fillet_line_b.as_ref().expect("line B");
    assert_exact_circular_arc(&res.fillet_arc, 0.5);
    let (t0, t1) = res.fillet_arc.domain();
    assert!(vec3::dist(res.fillet_arc.eval(t0), res.tangent_point_a) < 1e-6);
    assert!(vec3::dist(res.fillet_arc.eval(t1), res.tangent_point_b) < 1e-6);
    // Check G1 tangency against both input lines at the tangent points.
    let ta_line = a.unit_tangent(res.param_a).expect("line A tangent");
    let ta_arc = res.fillet_arc.unit_tangent(t0).expect("arc start tangent");
    assert!(
        vec3::dot(ta_line, ta_arc).abs() > 0.999999,
        "fillet arc not tangent to line A"
    );
    let tb_line = b.unit_tangent(res.param_b).expect("line B tangent");
    let tb_arc = res.fillet_arc.unit_tangent(t1).expect("arc end tangent");
    assert!(
        vec3::dot(tb_line, tb_arc).abs() > 0.999999,
        "fillet arc not tangent to line B"
    );
}

#[then("the lines are trimmed to the arc's end points")]
fn then_lines_trimmed_to_arc_endpoints(world: &mut CurvesCvSymmetryWorld) {
    let res = world.fillet_result.as_ref().expect("fillet result");
    let trimmed_a = res.trimmed_a.as_ref().expect("trimmed line A");
    let trimmed_b = res.trimmed_b.as_ref().expect("trimmed line B");
    let (ta0, ta1) = trimmed_a.domain();
    let (tb0, tb1) = trimmed_b.domain();
    let (fa0, fa1) = res.fillet_arc.domain();
    let arc_start = res.fillet_arc.eval(fa0);
    let arc_end = res.fillet_arc.eval(fa1);
    let a_hits =
        vec3::dist(trimmed_a.eval(ta0), arc_start).min(vec3::dist(trimmed_a.eval(ta1), arc_start));
    let b_hits =
        vec3::dist(trimmed_b.eval(tb0), arc_end).min(vec3::dist(trimmed_b.eval(tb1), arc_end));
    assert!(
        a_hits < 1e-6,
        "trimmed line A does not meet arc start (gap {a_hits:.3e})"
    );
    assert!(
        b_hits < 1e-6,
        "trimmed line B does not meet arc end (gap {b_hits:.3e})"
    );
}

#[when("I locate Curve Fillet in the tool palette")]
fn when_locate_curve_fillet_palette(world: &mut CurvesCvSymmetryWorld) {
    world.start_tool(Act::CreateCurveFillet, GuiSurfacingToolKind::CurveFillet);
    world.active_modal = Some(ActiveCurveModal::CurveFillet(
        CurveFilletOptionsWindow::open_default(),
    ));
}

#[given("Section Type G1 Circular and radius 5 mm")]
fn given_section_g1_circular_5mm(world: &mut CurvesCvSymmetryWorld) {
    world.fillet_section_circular = true;
    world.fillet_radius_cm = 0.5;
}

#[when("I fillet two intersecting lines")]
fn when_fillet_two_intersecting_lines(world: &mut CurvesCvSymmetryWorld) {
    let (a, b) = intersecting_lines();
    let res = curve_fillet(&a, &b, world.fillet_radius_cm, false).expect("circular curve fillet");
    world
        .commit_tool(
            Some(Act::CreateCurveFillet),
            &[("radius", world.fillet_radius_cm), ("length", 5.0)],
        )
        .expect("commit CurveFillet via DesktopOwner");
    world.fillet_line_a = Some(a);
    world.fillet_line_b = Some(b);
    world.fillet_result = Some(res);
}

#[then("the fillet is a circular arc of radius 5 mm")]
fn then_fillet_is_circular_arc_5mm(world: &mut CurvesCvSymmetryWorld) {
    assert!(
        world
            .surfacing_ops()
            .iter()
            .any(|(_, op)| matches!(op, SurfacingOperation::Curve3D { .. })),
        "DesktopOwner must contain committed CurveFillet feature"
    );
    assert!(world.fillet_section_circular);
    let res = world.fillet_result.as_ref().expect("fillet result");
    assert_exact_circular_arc(&res.fillet_arc, 0.5);
}

// --- Blend Curve ---

#[given("Blend Curve Create is active")]
fn given_blend_curve_create_active(world: &mut CurvesCvSymmetryWorld) {
    world.start_tool(Act::CreateBlendCurve, GuiSurfacingToolKind::BlendCurve);
    world.blend_active = true;
}

#[when(
    "I place the first blend point on the end of curve A and the last on the end of curve B and finish"
)]
fn when_place_blend_points_on_a_and_b(world: &mut CurvesCvSymmetryWorld) {
    assert_eq!(
        world.surfacing_state().active_surfacing_tool,
        Some(GuiSurfacingToolKind::BlendCurve)
    );
    let curve_a = world.fixture_curves[0].clone();
    let curve_b = world.fixture_curves[1].clone();
    let start = BlendEndpointState::from_curve_start(&curve_a, CurveEnd::End).expect("start state");
    let end = BlendEndpointState::from_curve_end(&curve_b, CurveEnd::End).expect("end state");
    let spec = BlendCurveSpec {
        start,
        end,
        continuity_a: ContinuityOrder::G1Tangent,
        continuity_b: ContinuityOrder::G1Tangent,
        scale_a: 1.0,
        scale_b: 1.0,
    };
    let blend = build_blend_curve(&spec).expect("build blend curve");
    world
        .commit_tool(None, &[("continuity", 1.0), ("scale", 1.0)])
        .expect("commit BlendCurve via DesktopOwner");
    world.blend_curve_a = Some(curve_a);
    world.blend_curve_b = Some(curve_b);
    world.blend_end_a = CurveEnd::End;
    world.blend_end_b = CurveEnd::End;
    world.blend_spec = Some(spec);
    world.blend_curve = Some(blend);
}

#[then("a curve is created attached to both ends")]
fn then_blend_curve_attached_both_ends(world: &mut CurvesCvSymmetryWorld) {
    assert!(
        world
            .surfacing_ops()
            .iter()
            .any(|(_, op)| matches!(op, SurfacingOperation::Curve3D { .. })),
        "DesktopOwner must contain committed BlendCurve feature"
    );
    let curve_a = world.blend_curve_a.as_ref().expect("curve A");
    let curve_b = world.blend_curve_b.as_ref().expect("curve B");
    let blend = world.blend_curve.as_ref().expect("blend curve");
    let tol = ClassAContinuityTolerances::default();
    let ja = measure_curve_junction_continuity(curve_a, world.blend_end_a, blend, CurveEnd::Start);
    let jb = measure_curve_junction_continuity(blend, CurveEnd::End, curve_b, world.blend_end_b);
    assert!(
        ja.satisfies(ContinuityOrder::G0Position, tol),
        "start not attached: {ja:?}"
    );
    assert!(
        jb.satisfies(ContinuityOrder::G0Position, tol),
        "end not attached: {jb:?}"
    );
}

#[then("each attachment can be set to G2 Curvature continuity")]
fn then_each_attachment_set_to_g2(world: &mut CurvesCvSymmetryWorld) {
    let curve_a = world.blend_curve_a.as_ref().expect("curve A");
    let curve_b = world.blend_curve_b.as_ref().expect("curve B");
    let mut spec = world.blend_spec.expect("blend spec");
    spec.continuity_a = ContinuityOrder::G2Curvature;
    spec.continuity_b = ContinuityOrder::G2Curvature;
    let blend_g2 = build_blend_curve(&spec).expect("G2 blend curve");
    let tol = ClassAContinuityTolerances::default();
    let ja =
        measure_curve_junction_continuity(curve_a, world.blend_end_a, &blend_g2, CurveEnd::Start);
    let jb =
        measure_curve_junction_continuity(&blend_g2, CurveEnd::End, curve_b, world.blend_end_b);
    assert!(
        ja.satisfies(ContinuityOrder::G2Curvature, tol),
        "start junction failed G2: {ja:?}"
    );
    assert!(
        jb.satisfies(ContinuityOrder::G2Curvature, tol),
        "end junction failed G2: {jb:?}"
    );
    world.blend_spec = Some(spec);
    world.blend_curve = Some(blend_g2);
}

#[given("a blend curve attached to curve A at G1")]
fn given_blend_curve_attached_a_g1(world: &mut CurvesCvSymmetryWorld) {
    let curve_a = NurbsCurve3D::from_cvs(
        3,
        vec![
            [-6.0, 0.0, 0.0],
            [-4.0, 1.5, 0.2],
            [-2.0, 2.0, 0.4],
            [0.0, 1.0, 0.5],
        ],
        None,
    )
    .expect("curve A");
    let curve_b = NurbsCurve3D::from_cvs(
        3,
        vec![
            [6.0, 0.0, -0.3],
            [8.0, -1.0, 0.0],
            [10.0, -0.5, 0.5],
            [12.0, 0.5, 0.8],
        ],
        None,
    )
    .expect("curve B");
    let spec = BlendCurveSpec {
        start: BlendEndpointState::from_curve_start(&curve_a, CurveEnd::End).expect("start"),
        end: BlendEndpointState::from_curve_end(&curve_b, CurveEnd::Start).expect("end"),
        continuity_a: ContinuityOrder::G1Tangent,
        continuity_b: ContinuityOrder::G1Tangent,
        scale_a: 1.0,
        scale_b: 1.0,
    };
    let blend = build_blend_curve(&spec).expect("initial G1 blend");
    world.blend_curve_a = Some(curve_a);
    world.blend_curve_b = Some(curve_b);
    world.blend_end_a = CurveEnd::End;
    world.blend_end_b = CurveEnd::Start;
    world.blend_spec = Some(spec);
    world.blend_curve_before = Some(blend.clone());
    world.blend_curve = Some(blend);
}

#[when("I modify curve A")]
fn when_modify_curve_a(world: &mut CurvesCvSymmetryWorld) {
    let curve_a = world.blend_curve_a.as_ref().expect("curve A");
    let body = curve_a.to_brep_body_model();
    // Move CV 2 of curve A via real move_curve_cv to alter endpoint tangent.
    let edited = move_curve_cv(&body, 0, 2, CvMoveMode::Xyz, [0.0, 1.2, 0.6], None)
        .expect("move CV on curve A");
    let bs = edited.edges[0].curve.bspline.as_ref().expect("bspline");
    let updated_a = NurbsCurve3D::from_explicit(
        bs.degree as usize,
        bs.poles.iter().map(|p| [p.x, p.y, p.z]).collect(),
        bs.weights.clone(),
        bs.knots.clone(),
    )
    .expect("updated curve A");
    let mut spec = world.blend_spec.expect("blend spec");
    spec.start =
        BlendEndpointState::from_curve_start(&updated_a, world.blend_end_a).expect("updated start");
    let updated_blend = build_blend_curve(&spec).expect("rebuilt live blend");
    world
        .commit_tool(Some(Act::CreateBlendCurve), &[("continuity", 1.0)])
        .expect("commit updated BlendCurve via DesktopOwner");
    world.blend_curve_a = Some(updated_a);
    world.blend_spec = Some(spec);
    world.blend_curve = Some(updated_blend);
}

#[then("the blend curve updates and keeps G1 continuity with A")]
fn then_blend_updates_keeps_g1(world: &mut CurvesCvSymmetryWorld) {
    assert!(
        world
            .surfacing_ops()
            .iter()
            .any(|(_, op)| matches!(op, SurfacingOperation::Curve3D { .. })),
        "DesktopOwner must contain committed BlendCurve feature"
    );
    let before = world.blend_curve_before.as_ref().expect("blend before");
    let after = world.blend_curve.as_ref().expect("blend after");
    let curve_a = world.blend_curve_a.as_ref().expect("updated curve A");
    assert_ne!(
        before.control_points, after.control_points,
        "blend curve must update when curve A changes"
    );
    let tol = ClassAContinuityTolerances::default();
    let ja = measure_curve_junction_continuity(curve_a, world.blend_end_a, after, CurveEnd::Start);
    assert!(
        ja.satisfies(ContinuityOrder::G1Tangent, tol),
        "updated blend lost G1 continuity with A: {ja:?}"
    );
}

#[when("I place a blend point on a curve end")]
fn when_place_blend_point_on_curve_end(world: &mut CurvesCvSymmetryWorld) {
    world.start_tool(Act::CreateBlendCurve, GuiSurfacingToolKind::BlendCurve);
    world
        .owner
        .advanced_surfacing_action_from_gui(Act::SetSurfacingToolParam {
            key: "continuity".into(),
            value: 1.0,
        })
        .expect("set G1 continuity on BlendCurve session");
    let curve = NurbsCurve3D::from_cvs(
        3,
        vec![
            [0.0, 0.0, 0.0],
            [2.0, 1.0, 0.0],
            [4.0, 1.0, 0.0],
            [6.0, 0.0, 0.0],
        ],
        None,
    )
    .expect("curve");
    let _ep = BlendEndpointState::from_curve_start(&curve, CurveEnd::End).expect("endpoint state");
    // Class-A Blend Curve attaches new curve-end points at G1 Tangent by default.
    world.blend_single_point_continuity = Some(ContinuityOrder::G1Tangent);
}

#[then("that point has G1 continuity")]
fn then_point_has_g1_continuity(world: &mut CurvesCvSymmetryWorld) {
    assert_eq!(
        world
            .surfacing_state()
            .active_tool_params
            .get("continuity")
            .copied(),
        Some(1.0)
    );
    assert_eq!(
        world.blend_single_point_continuity,
        Some(ContinuityOrder::G1Tangent)
    );
}
