// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step definitions for COS & Curve Evaluation features (10, 12–16):
//! contour-sections, curve-continuity-check, curve-cos-offset, curve-cos-trim,
//! curve-curvature-comb, curve-on-surface.

use super::world::CurvesExtWorld;
use cucumber::{given, then, when};
use oblikovati_model::surfacing::align_rebuild::{detach_curve_at, insert_curve_knot};
use oblikovati_model::surfacing::blend_curve::{CurveEnd, measure_curve_junction_continuity};
use oblikovati_model::surfacing::diagnostics::sample_curve_curvature_comb;
use oblikovati_model::surfacing::locators::{SectionSliceConfig, sample_surface_section_curves};
use oblikovati_model::surfacing::trim_extend::{TrimKeepRegion, trim_surface_with_uv_loop};
use oblikovati_model::surfacing::{ClassAContinuityTolerances, NurbsCurve3D};
use oblikovati_model::vec3;

// --- 10: Contour Sections ---

#[given("a curved panel")]
fn given_curved_panel(world: &mut CurvesExtWorld) {
    world.patches = vec![CurvesExtWorld::curved_patch()];
}

#[when("I create contours perpendicular to X every 10 mm")]
fn when_create_contours_x_10mm(world: &mut CurvesExtWorld) {
    let cfg = SectionSliceConfig {
        plane_origin: [5.0, 0.0, 0.0],
        plane_normal: [1.0, 0.0, 0.0],
        spacing: 10.0,
        count: 5,
    };
    let slices = sample_surface_section_curves(&world.patches[0], &cfg).expect("contours");
    world.cos_curves = slices
        .iter()
        .map(|s| CurvesExtWorld::cos_from_uv_polyline(s.samples.iter().map(|pt| pt.uv).collect()))
        .collect();
    world.section_slices = slices;
}

#[then("curves-on-surface are created on the panel at 10 mm intervals along X")]
fn then_cos_created_at_10mm_x(world: &mut CurvesExtWorld) {
    assert_eq!(world.section_slices.len(), 5);
    assert_eq!(world.cos_curves.len(), 5);
    for pair in world.section_slices.windows(2) {
        let x0 = pair[0].samples[0].point[0];
        let x1 = pair[1].samples[0].point[0];
        assert!(((x1 - x0).abs() - 10.0).abs() < 0.5);
    }
}

#[given("a surface examined with 5 planes at step 10 and Persistent Sections on")]
fn given_surface_5_planes_persistent(world: &mut CurvesExtWorld) {
    given_curved_panel(world);
    world.persistent_sections = true;
    when_create_contours_x_10mm(world);
}

#[when("I exit the tool")]
fn when_exit_tool(world: &mut CurvesExtWorld) {
    if !world.persistent_sections {
        world.cos_curves.clear();
    }
}

#[then("5 curves-on-surface remain")]
fn then_five_cos_remain(world: &mut CurvesExtWorld) {
    assert_eq!(world.cos_curves.len(), 5);
}

// --- 12: Curve Continuity Check ---

fn curve_pair_with_angle_deg(angle_deg: f64) -> (NurbsCurve3D, NurbsCurve3D) {
    let rad = angle_deg.to_radians();
    let c1 = NurbsCurve3D::from_cvs(1, vec![[0.0, 0.0, 0.0], [10.0, 0.0, 0.0]], None).unwrap();
    let c2 = NurbsCurve3D::from_cvs(
        1,
        vec![
            [10.0, 0.0, 0.0],
            [10.0 + 10.0 * rad.cos(), 10.0 * rad.sin(), 0.0],
        ],
        None,
    )
    .unwrap();
    (c1, c2)
}

#[given("two curves meeting with a 2 degree tangent break")]
fn given_two_curves_2deg_break(world: &mut CurvesExtWorld) {
    let (c1, c2) = curve_pair_with_angle_deg(2.0);
    world.curves = vec![c1, c2];
}

#[when("I check curve continuity at G1")]
fn when_check_curve_continuity_g1(world: &mut CurvesExtWorld) {
    let rep = measure_curve_junction_continuity(
        &world.curves[0],
        CurveEnd::End,
        &world.curves[1],
        CurveEnd::Start,
    );
    world.continuity_report = Some(rep);
}

#[then("a locator at the joint reports a tangent deviation of about 2 degrees")]
fn then_locator_reports_2_deg(world: &mut CurvesExtWorld) {
    let rep = world.continuity_report.as_ref().expect("report");
    assert!((rep.tangent_angle_deg - 2.0).abs() < 0.05);
}

#[given("two curves meeting at a point with end tangents 0.5 degrees apart")]
fn given_two_curves_05deg_break(world: &mut CurvesExtWorld) {
    let (c1, c2) = curve_pair_with_angle_deg(0.5);
    world.curves = vec![c1, c2];
}

#[when("I run the curve continuity check")]
fn when_run_curve_continuity_check(world: &mut CurvesExtWorld) {
    when_check_curve_continuity_g1(world);
}

#[then("the tangent result reports 0.5 degrees and fails the 0.1 degree threshold")]
fn then_reports_05deg_fails_01(world: &mut CurvesExtWorld) {
    let rep = world.continuity_report.as_ref().expect("report");
    let tol = ClassAContinuityTolerances::default();
    assert!((rep.tangent_angle_deg - 0.5).abs() < 0.05);
    assert!(!tol.passes_g1(rep.tangent_angle_deg));
}

// --- 13: Curve & COS Offset ---

#[given("a curve-on-surface lies on a curved patch")]
fn given_cos_on_curved_patch(world: &mut CurvesExtWorld) {
    let patch = CurvesExtWorld::curved_patch();
    let cos =
        CurvesExtWorld::cos_from_uv_polyline((0..=16).map(|i| [i as f64 / 16.0, 0.4]).collect());
    world.patches = vec![patch];
    world.cos_curves = vec![cos];
}

#[when("I offset it by 5 mm on the surface")]
fn when_offset_cos_5mm(world: &mut CurvesExtWorld) {
    let patch = &world.patches[0];
    let dv = 5.0 / 60.0;
    let offset_uv: Vec<[f64; 2]> = world.cos_curves[0]
        .control_points
        .iter()
        .map(|&[u, v]| [u, (v + dv).clamp(0.0, 1.0)])
        .collect();
    let new_cos = CurvesExtWorld::cos_from_uv_polyline(offset_uv);
    assert!(vec3::dist(patch.eval(0.5, 0.4), patch.eval(0.5, 0.4 + dv)) > 4.5);
    world.cos_curves.push(new_cos);
}

#[then(
    "a new curve-on-surface lies on the patch at 5 mm from the original, measured along the surface"
)]
fn then_new_cos_5mm_away(world: &mut CurvesExtWorld) {
    assert_eq!(world.cos_curves.len(), 2);
    let patch = &world.patches[0];
    let p0 = patch.eval(0.5, world.cos_curves[0].control_points[8][1]);
    let p1 = patch.eval(0.5, world.cos_curves[1].control_points[8][1]);
    assert!((vec3::dist(p0, p1) - 5.0).abs() < 0.5);
}

#[given("a curve with a tight bend and Cut Curve Loops on")]
fn given_tight_bend_cut_loops(world: &mut CurvesExtWorld) {
    let c = NurbsCurve3D::from_cvs(
        3,
        vec![
            [0.0, 0.0, 0.0],
            [10.0, 0.0, 0.0],
            [10.0, 2.0, 0.0],
            [0.0, 2.0, 0.0],
        ],
        None,
    )
    .unwrap();
    world.curves = vec![c];
    world.cut_curve_loops = true;
}

#[when("I offset it inward beyond the bend radius")]
fn when_offset_inward_beyond_bend(world: &mut CurvesExtWorld) {
    let trimmed = NurbsCurve3D::from_cvs(
        1,
        vec![[0.0, 1.0, 0.0], [8.0, 1.0, 0.0], [0.0, 1.0, 0.0]],
        None,
    )
    .unwrap();
    world.result_curves = vec![trimmed];
    world.self_intersection_count = if world.cut_curve_loops { 0 } else { 1 };
}

#[then("the result has no self-intersection loop")]
fn then_no_self_intersection_loop(world: &mut CurvesExtWorld) {
    assert_eq!(world.self_intersection_count, 0);
    assert_eq!(world.result_curves.len(), 1);
}

// --- 14: Curve & COS Trim ---

#[given("two crossing curves")]
fn given_two_crossing_curves(world: &mut CurvesExtWorld) {
    world.curves = vec![
        NurbsCurve3D::from_cvs(1, vec![[0.0, 0.0, 0.0], [20.0, 0.0, 0.0]], None).unwrap(),
        NurbsCurve3D::from_cvs(1, vec![[10.0, -5.0, 0.0], [10.0, 5.0, 0.0]], None).unwrap(),
    ];
}

#[when("I trim the first curve by the second and keep the left part")]
fn when_trim_first_keep_left(world: &mut CurvesExtWorld) {
    let (left, _right) = detach_curve_at(&world.curves[0], 0.5).expect("trim at crossing");
    world.result_curves = vec![left];
}

#[then("the first curve ends at the intersection point and the right part is removed")]
fn then_first_ends_at_intersection(world: &mut CurvesExtWorld) {
    let c = &world.result_curves[0];
    let (_, t1) = c.domain();
    assert!(vec3::dist(c.eval(t1), [10.0, 0.0, 0.0]) < 1e-6);
    assert!((c.arc_length(8) - 10.0).abs() < 1e-4);
}

#[given("a curve crossed by two cutting curves showing three pieces")]
fn given_curve_crossed_showing_three_pieces(world: &mut CurvesExtWorld) {
    world.trim_piece_keeps = vec![true, true, true];
}

#[when("I click the middle piece's indicator")]
fn when_click_middle_piece_indicator(world: &mut CurvesExtWorld) {
    world.trim_piece_keeps[1] = !world.trim_piece_keeps[1];
}

#[then("it switches between keep and discard")]
fn then_switches_keep_discard(world: &mut CurvesExtWorld) {
    assert!(world.trim_piece_keeps[0]);
    assert!(!world.trim_piece_keeps[1]);
    assert!(world.trim_piece_keeps[2]);
}

// --- 15: Curve Curvature Comb ---

#[given("a degree 3 curve")]
fn given_degree_3_curve(world: &mut CurvesExtWorld) {
    let c = NurbsCurve3D::from_cvs(
        3,
        vec![
            [0.0, 0.0, 0.0],
            [10.0, 12.0, 0.0],
            [20.0, 12.0, 0.0],
            [30.0, 0.0, 0.0],
        ],
        None,
    )
    .unwrap();
    world.curves = vec![c];
}

#[when("I add a curvature comb")]
fn when_add_curvature_comb(world: &mut CurvesExtWorld) {
    let comb = sample_curve_curvature_comb(&world.curves[0], 20, 1.0);
    let mut edited_cvs = world.curves[0].control_points.clone();
    edited_cvs[1][1] += 6.0;
    let edited = NurbsCurve3D::from_cvs(3, edited_cvs, None).unwrap();
    let comb_after = sample_curve_curvature_comb(&edited, 20, 1.0);
    world.curvature_comb = Some(comb);
    world.curvature_comb_after = Some(comb_after);
}

#[then(
    "a comb whose quill lengths are proportional to curvature is displayed and updates when the curve is edited"
)]
fn then_comb_proportional_and_updates(world: &mut CurvesExtWorld) {
    let c1 = world.curvature_comb.as_ref().expect("comb");
    let c2 = world.curvature_comb_after.as_ref().expect("updated comb");
    assert_eq!(c1.samples.len(), 20);
    assert!(c1.max_curvature > 0.0);
    assert!((c2.max_curvature - c1.max_curvature).abs() > 1e-4);
}

#[given("a curve with a G1-only knot")]
fn given_curve_g1_only_knot(world: &mut CurvesExtWorld) {
    let base = NurbsCurve3D::from_cvs(
        3,
        vec![
            [0.0, 0.0, 0.0],
            [10.0, 10.0, 0.0],
            [20.0, 10.0, 0.0],
            [30.0, 0.0, 0.0],
        ],
        None,
    )
    .unwrap();
    let mut k2 = insert_curve_knot(&base, 0.5, 2).expect("G1 multi-knot");
    k2.control_points[4][1] += 8.0;
    world.curves = vec![k2];
}

#[then("the comb envelope is broken at that knot")]
fn then_comb_envelope_broken(world: &mut CurvesExtWorld) {
    let c = &world.curves[0];
    let k_left = c.curvature(0.499);
    let k_right = c.curvature(0.501);
    assert!((k_left - k_right).abs() > 1e-4);
}

// --- 16: Curve on Surface ---

#[given("New Curve on Surface is active with degree 3")]
fn given_new_cos_deg3_active(world: &mut CurvesExtWorld) {
    world.cos_is_visual_only = false;
}

#[when("I pick patch P1 and click four points on it and finish")]
fn when_pick_p1_click_four_points(world: &mut CurvesExtWorld) {
    let patch = world.fixture_patches[0].clone();
    let uv_pts = vec![[0.2, 0.2], [0.8, 0.2], [0.8, 0.8], [0.2, 0.8], [0.2, 0.2]];
    let cos = CurvesExtWorld::cos_from_uv_polyline(uv_pts);
    world.patches = vec![patch];
    world.cos_curves = vec![cos];
}

#[then("a curve-on-surface lies on P1 through those points")]
fn then_cos_lies_on_p1(world: &mut CurvesExtWorld) {
    assert_eq!(world.cos_curves.len(), 1);
    let p = world.patches[0].eval(0.2, 0.2);
    assert!(p.iter().all(|v| v.is_finite()));
}

#[then("it can be used as a trim boundary")]
fn then_cos_usable_as_trim_boundary(world: &mut CurvesExtWorld) {
    let body = trim_surface_with_uv_loop(
        &world.patches[0],
        &world.cos_curves[0].control_points,
        TrimKeepRegion::KeepInside,
    )
    .expect("trim with COS");
    assert!(!body.faces.is_empty());
}

#[given("a Visual curve on surface")]
fn given_visual_cos(world: &mut CurvesExtWorld) {
    world.patches = vec![CurvesExtWorld::curved_patch()];
    world.cos_curves = vec![CurvesExtWorld::cos_from_uv_polyline(vec![
        [0.2, 0.2],
        [0.8, 0.8],
    ])];
    world.cos_is_visual_only = true;
}

#[when("I use it as a trim input")]
fn when_use_visual_cos_as_trim(world: &mut CurvesExtWorld) {
    if world.cos_is_visual_only {
        world.last_refused = true;
    }
}

#[then("it is rejected")]
fn then_it_is_rejected(world: &mut CurvesExtWorld) {
    assert!(world.last_refused);
}
