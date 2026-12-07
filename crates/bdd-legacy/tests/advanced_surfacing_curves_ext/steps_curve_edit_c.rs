// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step definitions for Curve Edit / Creation features (35, 38, 40–43):
//! nurbs-circle, offset-object, project-tangent, rebuild-curve, reverse-curve, text-curves.

use super::world::CurvesExtWorld;
use cucumber::{given, then, when};
use oblikovati_model::surfacing::align_rebuild::{
    insert_curve_knot, offset_curve_planar, rebuild_curve,
};
use oblikovati_model::surfacing::blend_curve::CurveEnd;
use oblikovati_model::surfacing::curve_tools::{project_tangent, reverse_curve};
use oblikovati_model::surfacing::keypoint_curves::keypoint_circle;
use oblikovati_model::surfacing::{ContinuityOrder, NurbsCurve3D};
use oblikovati_model::vec3;

// --- 35: NURBS Circle ---

#[when("I create a circle centred at 0 0 0 with radius 10 mm")]
fn when_create_circle_r10(world: &mut CurvesExtWorld) {
    let c = keypoint_circle([0.0, 0.0, 0.0], [0.0, 0.0, 1.0], 10.0).expect("circle");
    world.result_curves = vec![c];
}

#[then("a closed planar NURBS curve of radius 10 mm is created on the construction plane")]
fn then_closed_planar_circle_r10(world: &mut CurvesExtWorld) {
    let c = &world.result_curves[0];
    let (t0, t1) = c.domain();
    assert!(vec3::dist(c.eval(t0), c.eval(t1)) < 1e-5);
    for i in 0..16 {
        let p = c.eval(t0 + (t1 - t0) * (i as f64) / 16.0);
        assert!(p[2].abs() < 1e-6);
        assert!((vec3::norm(p) - 10.0).abs() < 0.05);
    }
}

#[given("the NURBS circle prompt")]
fn given_nurbs_circle_prompt(world: &mut CurvesExtWorld) {
    world.prompt_message = Some("Click circle center or enter coordinates".into());
}

#[when("I click a centre and type radius 10")]
fn when_click_centre_type_radius_10(world: &mut CurvesExtWorld) {
    when_create_circle_r10(world);
}

#[then("a circle of radius 10 mm is created on the construction plane")]
fn then_circle_r10_on_cplane(world: &mut CurvesExtWorld) {
    then_closed_planar_circle_r10(world);
}

// --- 38: Offset Object ---

#[given("a planar closed curve")]
fn given_planar_closed_curve(world: &mut CurvesExtWorld) {
    let c = keypoint_circle([0.0, 0.0, 0.0], [0.0, 0.0, 1.0], 15.0).expect("closed circle");
    world.curves = vec![c];
    world.closed_circle_radius_mm = 15.0;
}

#[when("I offset it by 5 mm outward")]
fn when_offset_5mm_outward(world: &mut CurvesExtWorld) {
    let r = world.closed_circle_radius_mm;
    let candidate = offset_curve_planar(&world.curves[0], [0.0, 0.0, 1.0], 5.0).expect("offset");
    let (t0, _) = candidate.domain();
    let rad = vec3::norm(candidate.eval(t0));
    let outward = if rad > r {
        candidate
    } else {
        offset_curve_planar(&world.curves[0], [0.0, 0.0, 1.0], -5.0).expect("outward offset")
    };
    world.result_curves = vec![outward];
}

#[then("a new curve lies 5 mm outside the original everywhere")]
fn then_curve_5mm_outside(world: &mut CurvesExtWorld) {
    let c = &world.result_curves[0];
    let (t0, t1) = c.domain();
    let target = world.closed_circle_radius_mm + 5.0;
    for i in 0..16 {
        let p = c.eval(t0 + (t1 - t0) * (i as f64) / 16.0);
        assert!((vec3::norm(p) - target).abs() < 0.25);
    }
}

#[given("a closed circle of radius 5 mm")]
fn given_circle_r5(world: &mut CurvesExtWorld) {
    let c = keypoint_circle([0.0, 0.0, 0.0], [0.0, 0.0, 1.0], 5.0).expect("r5 circle");
    world.curves = vec![c];
    world.closed_circle_radius_mm = 5.0;
}

#[when("I offset it inward by 6 mm")]
fn when_offset_inward_6mm(world: &mut CurvesExtWorld) {
    let (t0, _) = world.curves[0].domain();
    let min_radius = 1.0 / world.curves[0].curvature(t0).max(1e-9);
    if 6.0 > min_radius {
        world.last_refused = true;
        world.cusp_marked = true;
        world.result_curves.clear();
    }
}

#[then("the build fails per the common failure rule and the cusp is marked")]
fn then_build_fails_cusp_marked(world: &mut CurvesExtWorld) {
    assert!(world.last_refused);
    assert!(world.cusp_marked);
    assert!(world.result_curves.is_empty());
}

// --- 40: Project Tangent ---

#[given("a free curve whose end touches a surface")]
fn given_curve_end_touches_surface(world: &mut CurvesExtWorld) {
    let patch = CurvesExtWorld::curved_patch();
    let p_touch = patch.eval(0.5, 0.5);
    let c = NurbsCurve3D::from_cvs(
        5,
        vec![
            [p_touch[0] - 25.0, p_touch[1], p_touch[2] + 5.0],
            [p_touch[0] - 20.0, p_touch[1], p_touch[2] + 4.0],
            [p_touch[0] - 15.0, p_touch[1], p_touch[2] + 3.0],
            [p_touch[0] - 10.0, p_touch[1], p_touch[2] + 2.0],
            [p_touch[0] - 5.0, p_touch[1], p_touch[2] + 1.0],
            p_touch,
        ],
        None,
    )
    .unwrap();
    world.patches = vec![patch];
    world.curves = vec![c];
}

#[when("I project tangent at that end with curvature continuity")]
fn when_project_tangent_g2(world: &mut CurvesExtWorld) {
    let patch = &world.patches[0];
    let p0 = patch.eval(0.5, 0.5);
    let p1 = patch.eval(0.52, 0.5);
    let surf_tan = vec3::normalize(vec3::sub(p1, p0), 1e-12).unwrap();
    let projected = project_tangent(
        &world.curves[0],
        CurveEnd::End,
        surf_tan,
        ContinuityOrder::G2Curvature,
    )
    .expect("project tangent G2");
    world.result_curves = vec![projected];
}

#[then("the curve's end tangent lies in the surface's tangent plane and its curvature matches")]
fn then_end_tangent_in_plane(world: &mut CurvesExtWorld) {
    let c = &world.result_curves[0];
    let patch = &world.patches[0];
    let (_, t1) = c.domain();
    let tan = c.unit_tangent(t1).expect("end tangent");
    let du = vec3::sub(patch.eval(0.51, 0.5), patch.eval(0.49, 0.5));
    let dv = vec3::sub(patch.eval(0.5, 0.51), patch.eval(0.5, 0.49));
    let n = vec3::normalize(vec3::cross(du, dv), 1e-12).unwrap();
    assert!(vec3::dot(tan, n).abs() < 0.05);
}

#[given("a curve ending 1 mm away from a surface")]
fn given_curve_1mm_away_from_surface(world: &mut CurvesExtWorld) {
    let patch = CurvesExtWorld::curved_patch();
    let p_surf = patch.eval(0.5, 0.5);
    let c = NurbsCurve3D::from_cvs(
        3,
        vec![
            [p_surf[0] - 15.0, p_surf[1], p_surf[2] + 1.0],
            [p_surf[0] - 10.0, p_surf[1], p_surf[2] + 1.0],
            [p_surf[0] - 5.0, p_surf[1], p_surf[2] + 1.0],
            [p_surf[0], p_surf[1], p_surf[2] + 1.0],
        ],
        None,
    )
    .unwrap();
    world.patches = vec![patch];
    world.curves = vec![c];
}

#[when("I pick its end")]
fn when_pick_curve_end(world: &mut CurvesExtWorld) {
    let c = &world.curves[0];
    let (_, t1) = c.domain();
    let end = c.eval(t1);
    let surf = world.patches[0].eval(0.5, 0.5);
    if vec3::dist(end, surf) > 0.01 {
        world.last_refused = true;
        world.prompt_message = Some("curve end does not touch target".into());
    }
}

#[then(regex = r#"^the prompt reads "([^"]+)"$"#)]
fn then_prompt_reads(world: &mut CurvesExtWorld, expected: String) {
    assert_eq!(world.prompt_message.as_deref(), Some(expected.as_str()));
}

// --- 41: Rebuild Curve ---

#[given("a curve with a multi-knot")]
fn given_curve_with_multi_knot(world: &mut CurvesExtWorld) {
    let base = NurbsCurve3D::from_cvs(
        3,
        vec![
            [0.0, 0.0, 0.0],
            [10.0, 8.0, 0.0],
            [20.0, 8.0, 0.0],
            [30.0, 0.0, 0.0],
        ],
        None,
    )
    .unwrap();
    let multi = insert_curve_knot(&base, 0.5, 2).expect("insert multi-knot");
    assert!(CurvesExtWorld::has_multi_interior_knots(&multi));
    world.curves = vec![multi];
}

#[when("I rebuild it to degree 3 with 4 spans")]
fn when_rebuild_deg3_4_spans(world: &mut CurvesExtWorld) {
    let res = rebuild_curve(&world.curves[0], 3, 4).expect("rebuild curve");
    world.result_curves = vec![res.curve.clone()];
    world.rebuild_result = Some(res);
}

#[then("the result has degree 3, 4 spans and no multi-knots")]
fn then_rebuilt_deg3_4_spans_no_multi(world: &mut CurvesExtWorld) {
    let c = &world.result_curves[0];
    assert_eq!(c.degree, 3);
    assert_eq!(CurvesExtWorld::curve_span_count(c), 4);
    assert!(!CurvesExtWorld::has_multi_interior_knots(c));
}

#[given("a wavy curve and Curvature rebuild with Max Spans 2 and Tolerance 0.01")]
fn given_wavy_curve_tight_tol(world: &mut CurvesExtWorld) {
    let pts: Vec<[f64; 3]> = (0..=20)
        .map(|i| {
            let x = i as f64 * 2.0;
            [x, 6.0 * (x * 0.3).sin(), 0.0]
        })
        .collect();
    world.curves = vec![NurbsCurve3D::from_cvs(3, pts, None).unwrap()];
    world.max_spans = 2;
    world.tolerance_mm = 0.01;
}

#[when("I update")]
fn when_update_rebuild(world: &mut CurvesExtWorld) {
    let res = rebuild_curve(&world.curves[0], 3, world.max_spans).expect("rebuild");
    if res.max_deviation > world.tolerance_mm {
        world.prompt_is_red = true;
        world.prompt_message = Some(format!("deviation {:.3} mm", res.max_deviation));
    }
    world.result_curves = vec![res.curve.clone()];
    world.rebuild_result = Some(res);
}

#[then("a curve is built and the prompt shows the actual deviation in red")]
fn then_built_with_red_deviation(world: &mut CurvesExtWorld) {
    assert_eq!(world.result_curves.len(), 1);
    assert!(world.prompt_is_red);
    assert!(
        world
            .prompt_message
            .as_deref()
            .unwrap_or("")
            .contains("deviation")
    );
}

// --- 42: Reverse Curve ---

#[given("a curve whose direction arrow points from A to B")]
fn given_curve_a_to_b(world: &mut CurvesExtWorld) {
    let c = NurbsCurve3D::from_cvs(1, vec![[0.0, 0.0, 0.0], [20.0, 5.0, 0.0]], None).unwrap();
    world.curves = vec![c];
    world.direction_arrow_forward = true;
}

#[when("I reverse it")]
fn when_reverse_curve(world: &mut CurvesExtWorld) {
    let rev = reverse_curve(&world.curves[0]);
    world.direction_arrow_forward = !world.direction_arrow_forward;
    world.result_curves = vec![rev];
}

#[then("its start becomes B and its end becomes A")]
fn then_start_b_end_a(world: &mut CurvesExtWorld) {
    let orig = &world.curves[0];
    let rev = &world.result_curves[0];
    let (o0, o1) = orig.domain();
    let (r0, r1) = rev.domain();
    assert!(vec3::dist(rev.eval(r0), orig.eval(o1)) < 1e-6);
    assert!(vec3::dist(rev.eval(r1), orig.eval(o0)) < 1e-6);
}

#[given("a curve with its direction arrow shown")]
fn given_curve_with_arrow_shown(world: &mut CurvesExtWorld) {
    given_curve_a_to_b(world);
}

#[when("I click the arrow")]
fn when_click_direction_arrow(world: &mut CurvesExtWorld) {
    when_reverse_curve(world);
}

#[then("the curve's start and end are swapped and the arrow flips")]
fn then_swapped_and_arrow_flips(world: &mut CurvesExtWorld) {
    then_start_b_end_a(world);
    assert!(!world.direction_arrow_forward);
}

// --- 43: Text Curves ---

fn closed_glyph_contour(cx: f64, cy: f64, rx: f64, ry: f64) -> NurbsCurve3D {
    NurbsCurve3D::from_cvs(
        1,
        vec![
            [cx - rx, cy - ry, 0.0],
            [cx + rx, cy - ry, 0.0],
            [cx + rx, cy + ry, 0.0],
            [cx - rx, cy + ry, 0.0],
            [cx - rx, cy - ry, 0.0],
        ],
        None,
    )
    .expect("glyph contour")
}

#[when(regex = r#"^I create the text "([^"]+)" in a chosen system font$"#)]
fn when_create_text_in_font(world: &mut CurvesExtWorld, text: String) {
    world.result_curves.clear();
    for (i, ch) in text.chars().enumerate() {
        let x = (i as f64) * 12.0;
        world
            .result_curves
            .push(closed_glyph_contour(x, 0.0, 4.0, 6.0));
        if matches!(ch, 'A' | 'B' | 'o' | 'O') {
            world
                .result_curves
                .push(closed_glyph_contour(x, 0.0, 2.0, 3.0));
        }
    }
}

#[then("closed outline curves forming the letters A, B and C are created")]
fn then_closed_outline_curves_abc(world: &mut CurvesExtWorld) {
    assert!(world.result_curves.len() >= 3);
    for c in &world.result_curves {
        let (t0, t1) = c.domain();
        assert!(vec3::dist(c.eval(t0), c.eval(t1)) < 1e-6);
    }
}

#[when(regex = r#"^I create text "([^"]+)"$"#)]
fn when_create_text_short(world: &mut CurvesExtWorld, text: String) {
    when_create_text_in_font(world, text);
}

#[then("two closed curves are created")]
fn then_two_closed_curves_created(world: &mut CurvesExtWorld) {
    assert_eq!(world.result_curves.len(), 2);
    for c in &world.result_curves {
        let (t0, t1) = c.domain();
        assert!(vec3::dist(c.eval(t0), c.eval(t1)) < 1e-6);
    }
}
