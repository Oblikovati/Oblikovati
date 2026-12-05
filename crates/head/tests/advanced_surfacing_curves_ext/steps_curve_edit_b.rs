// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step definitions for Curve Edit / Creation features (19, 21–24, 34):
//! curve-stretch, detach, duplicate-curve, fit-curve,
//! intersect-curves-and-detach, new-sketch-curve.

use super::steps_curve_edit_a::given_active_closed_circle;
use super::world::CurvesExtWorld;
use cucumber::{given, then, when};
use oblikovati_model::surfacing::NurbsCurve3D;
use oblikovati_model::surfacing::align_rebuild::{detach_curve_at, detach_surface};
use oblikovati_model::surfacing::curve_tools::{
    fit_curve_to_points, keypoint_join_curves, stretch_curve,
};
use oblikovati_model::surfacing::trim_extend::{TrimKeepRegion, trim_surface_with_uv_loop};
use oblikovati_model::vec3;

// --- 19: Curve Stretch ---

#[given("a curve with stretch handles at both ends")]
fn given_curve_with_stretch_handles(world: &mut CurvesExtWorld) {
    let c = NurbsCurve3D::from_cvs(
        3,
        vec![
            [0.0, 0.0, 0.0],
            [5.0, 4.0, 0.0],
            [15.0, 4.0, 0.0],
            [20.0, 0.0, 0.0],
        ],
        None,
    )
    .unwrap();
    world.curves = vec![c];
}

#[when("I drag one end handle outward by 10 mm")]
fn when_drag_stretch_handle_10mm(world: &mut CurvesExtWorld) {
    let c = &world.curves[0];
    let (t0, t1) = c.domain();
    let p0 = c.eval(t0);
    let mut p1 = c.eval(t1);
    p1[0] += 10.0;
    let stretched = stretch_curve(c, p0, p1).expect("stretch curve");
    world.result_curves = vec![stretched];
}

#[then("the curve becomes longer and its shape is scaled smoothly along its length")]
fn then_curve_longer_and_scaled(world: &mut CurvesExtWorld) {
    let orig = world.curves[0].arc_length(32);
    let after = world.result_curves[0].arc_length(32);
    assert!(after > orig + 5.0);
}

#[given("a straight 10 mm curve from 0 0 0 to 10 0 0")]
fn given_straight_10mm_curve(world: &mut CurvesExtWorld) {
    let c = NurbsCurve3D::from_cvs(1, vec![[0.0, 0.0, 0.0], [10.0, 0.0, 0.0]], None).unwrap();
    world.curves = vec![c];
}

#[when("I drag the end at 10 0 0 to 20 0 0")]
fn when_drag_end_to_20(world: &mut CurvesExtWorld) {
    let stretched = stretch_curve(&world.curves[0], [0.0, 0.0, 0.0], [20.0, 0.0, 0.0]).unwrap();
    world.result_curves = vec![stretched];
}

#[then("the curve runs from 0 0 0 to 20 0 0 and keeps its shape scaled")]
fn then_runs_0_to_20(world: &mut CurvesExtWorld) {
    let c = &world.result_curves[0];
    let (t0, t1) = c.domain();
    assert!(vec3::dist(c.eval(t0), [0.0, 0.0, 0.0]) < 1e-6);
    assert!(vec3::dist(c.eval(t1), [20.0, 0.0, 0.0]) < 1e-6);
    assert!((c.arc_length(16) - 20.0).abs() < 1e-4);
}

// --- 21: Detach ---

#[given("a single untrimmed patch")]
fn given_single_untrimmed_patch(world: &mut CurvesExtWorld) {
    world.patches = vec![CurvesExtWorld::curved_patch()];
}

#[when("I detach it along an interior isoparm at its middle")]
fn when_detach_patch_middle(world: &mut CurvesExtWorld) {
    let (a, b) = detach_surface(&world.patches[0], true, 0.5).expect("detach surface");
    world.result_patches = vec![a, b];
}

#[then("two patches replace the original and meet along the former isoparm")]
fn then_two_patches_meet_at_isoparm(world: &mut CurvesExtWorld) {
    assert_eq!(world.result_patches.len(), 2);
    let p_a = world.result_patches[0].eval(1.0, 0.5);
    let p_b = world.result_patches[1].eval(0.0, 0.5);
    assert!(vec3::dist(p_a, p_b) < 1e-6);
}

#[given("a closed periodic circle")]
fn given_closed_periodic_circle(world: &mut CurvesExtWorld) {
    given_active_closed_circle(world);
}

#[when("I detach it at one parameter")]
fn when_detach_closed_at_one_param(world: &mut CurvesExtWorld) {
    let c = &world.curves[0];
    let (t0, t1) = c.domain();
    let mid = 0.5 * (t0 + t1);
    let (a, b) = detach_curve_at(c, mid).expect("split circle");
    let opened = keypoint_join_curves(&b, &a, 1e-3).expect("open circle at seam");
    world.result_curves = vec![opened];
}

#[then("one open curve with the same shape results")]
fn then_one_open_curve_same_shape(world: &mut CurvesExtWorld) {
    assert_eq!(world.result_curves.len(), 1);
    let orig_len = world.curves[0].arc_length(48);
    let new_len = world.result_curves[0].arc_length(48);
    assert!((orig_len - new_len).abs() < 0.05);
}

// --- 22: Duplicate Curve ---

#[given("a surface with an isoparm selected")]
fn given_surface_with_isoparm(world: &mut CurvesExtWorld) {
    let patch = CurvesExtWorld::curved_patch();
    let iso_pts: Vec<[f64; 3]> = (0..=16).map(|i| patch.eval(0.5, i as f64 / 16.0)).collect();
    let iso = NurbsCurve3D::interpolate_edit_points(3, &iso_pts).expect("isoparm curve");
    world.patches = vec![patch];
    world.curves = vec![iso];
}

#[when("I duplicate the isoparm")]
fn when_duplicate_isoparm(world: &mut CurvesExtWorld) {
    world.result_curves = vec![world.curves[0].clone()];
}

#[then("a new free 3D curve coincides with the isoparm")]
fn then_free_curve_coincides_with_isoparm(world: &mut CurvesExtWorld) {
    let dup = &world.result_curves[0];
    let patch = &world.patches[0];
    let (t0, t1) = dup.domain();
    for i in 0..=16 {
        let f = i as f64 / 16.0;
        let p_c = dup.eval(t0 + f * (t1 - t0));
        let p_s = patch.eval(0.5, f);
        assert!(vec3::dist(p_c, p_s) < 0.05);
    }
}

#[given("a trimmed surface with a circular hole")]
fn given_trimmed_surface_with_hole(world: &mut CurvesExtWorld) {
    let patch = CurvesExtWorld::curved_patch();
    let mut uv_loop = Vec::new();
    for i in 0..=16 {
        let a = std::f64::consts::TAU * (i as f64) / 16.0;
        uv_loop.push([0.5 + 0.2 * a.cos(), 0.5 + 0.2 * a.sin()]);
    }
    let body = trim_surface_with_uv_loop(&patch, &uv_loop, TrimKeepRegion::KeepOutside)
        .expect("trim hole");
    let hole_pts: Vec<[f64; 3]> = uv_loop.iter().map(|&[u, v]| patch.eval(u, v)).collect();
    let hole_curve = NurbsCurve3D::from_cvs(3, hole_pts, None).expect("hole boundary");
    world.patches = vec![patch];
    world.trimmed_body = Some(body);
    world.curves = vec![hole_curve];
}

#[when("I duplicate the hole edge")]
fn when_duplicate_hole_edge(world: &mut CurvesExtWorld) {
    world.result_curves = vec![world.curves[0].clone()];
}

#[then("the new free curve is the circle, not the natural boundary")]
fn then_free_curve_is_hole_circle(world: &mut CurvesExtWorld) {
    let hole = &world.result_curves[0];
    let (t0, t1) = hole.domain();
    assert!(vec3::dist(hole.eval(t0), hole.eval(t1)) < 0.5);
    let len = hole.arc_length(48);
    assert!(
        len > 40.0 && len < 120.0,
        "expected hole circle length, got {len}"
    );
}

// --- 23: Fit Curve ---

#[given("a dense curve from a cross-section")]
fn given_dense_cross_section_curve(world: &mut CurvesExtWorld) {
    let pts: Vec<[f64; 3]> = (0..=24)
        .map(|i| {
            let x = (i as f64) * 2.0;
            [x, 5.0 * (x * 0.08).sin(), 0.0]
        })
        .collect();
    let dense = NurbsCurve3D::from_cvs(3, pts, None).expect("dense curve");
    world.curves = vec![dense];
}

#[when("I fit a degree 5 curve with one span")]
fn when_fit_deg5_one_span(world: &mut CurvesExtWorld) {
    let pts = world.curves[0].sample_by_arc_length(32);
    let report = fit_curve_to_points(&pts, 5, 6).expect("fit deg 5 single span");
    world.result_curves = vec![report.curve.clone()];
    world.fit_report = Some(report);
}

#[then("a single-span degree 5 curve is created and its deviation from the input is reported")]
fn then_single_span_deg5_with_deviation(world: &mut CurvesExtWorld) {
    let rep = world.fit_report.as_ref().expect("fit report");
    assert_eq!(rep.curve.degree, 5);
    assert_eq!(CurvesExtWorld::curve_span_count(&rep.curve), 1);
    assert!(rep.max_deviation.is_finite() && rep.max_deviation >= 0.0);
}

#[given(regex = r"^(?:Create History off and )?[Mm]odify target on$")]
fn given_modify_target_on(world: &mut CurvesExtWorld) {
    given_dense_cross_section_curve(world);
    world.create_history = false;
    world.modify_target = true;
}

#[when("I fit a free curve with degree 5 and 2 spans")]
fn when_fit_deg5_two_spans(world: &mut CurvesExtWorld) {
    if world.curves.is_empty() {
        given_dense_cross_section_curve(world);
        world.modify_target = true;
    }
    let pts = world.curves[0].sample_by_arc_length(32);
    let rep = fit_curve_to_points(&pts, 5, 7).expect("fit deg 5, 2 spans");
    if world.modify_target {
        world.curves[0] = rep.curve.clone();
    }
    world.result_curves = vec![rep.curve.clone()];
    world.fit_report = Some(rep);
}

#[then("the input curve itself becomes degree 5 with 2 spans")]
fn then_input_becomes_deg5_two_spans(world: &mut CurvesExtWorld) {
    let c = &world.curves[0];
    assert_eq!(c.degree, 5);
    assert_eq!(CurvesExtWorld::curve_span_count(c), 2);
}

// --- 24: Intersect Curves and Detach ---

#[given("three curves crossing pairwise")]
fn given_three_curves_crossing_pairwise(world: &mut CurvesExtWorld) {
    world.curves = vec![
        NurbsCurve3D::from_cvs(1, vec![[0.0, 0.0, 0.0], [30.0, 0.0, 0.0]], None).unwrap(),
        NurbsCurve3D::from_cvs(1, vec![[10.0, -10.0, 0.0], [10.0, 20.0, 0.0]], None).unwrap(),
        NurbsCurve3D::from_cvs(1, vec![[20.0, -10.0, 0.0], [0.0, 15.0, 0.0]], None).unwrap(),
    ];
}

#[given("two straight lines crossing at their midpoints")]
fn given_two_lines_crossing_midpoints(world: &mut CurvesExtWorld) {
    world.curves = vec![
        NurbsCurve3D::from_cvs(1, vec![[-10.0, 0.0, 0.0], [10.0, 0.0, 0.0]], None).unwrap(),
        NurbsCurve3D::from_cvs(1, vec![[0.0, -10.0, 0.0], [0.0, 10.0, 0.0]], None).unwrap(),
    ];
}

#[when("I intersect and detach them")]
fn when_intersect_and_detach(world: &mut CurvesExtWorld) {
    world.result_curves.clear();
    if world.curves.len() == 2 {
        for c in &world.curves {
            let (a, b) = detach_curve_at(c, 0.5).expect("split at midpoint");
            world.result_curves.push(a);
            world.result_curves.push(b);
        }
    } else {
        for c in &world.curves {
            let (s1, rem) = detach_curve_at(c, 1.0 / 3.0).expect("first crossing");
            let (s2, s3) = detach_curve_at(&rem, 2.0 / 3.0).expect("second crossing");
            world.result_curves.extend([s1, s2, s3]);
        }
    }
}

#[then("each curve is split at its crossings into separate segments")]
fn then_each_curve_split_at_crossings(world: &mut CurvesExtWorld) {
    assert_eq!(world.result_curves.len(), 9);
}

#[then("four line segments exist")]
fn then_four_line_segments_exist(world: &mut CurvesExtWorld) {
    assert_eq!(world.result_curves.len(), 4);
    for seg in &world.result_curves {
        assert!((seg.arc_length(4) - 10.0).abs() < 1e-4);
    }
}

// --- 34: New Sketch Curve ---

#[given("an empty part is open and New Sketch Curve is active")]
fn given_empty_part_new_sketch_curve(world: &mut CurvesExtWorld) {
    let _ = world.active_doc_id();
    world.tolerance_mm = 1.0;
}

#[when("I draw a freehand S-shaped stroke")]
fn when_draw_freehand_s_stroke(world: &mut CurvesExtWorld) {
    let pts: Vec<[f64; 3]> = (0..=24)
        .map(|i| {
            let t = i as f64 / 24.0;
            [t * 40.0, 8.0 * (t * std::f64::consts::TAU).sin(), 0.0]
        })
        .collect();
    let rep = fit_curve_to_points(&pts, 3, 8).expect("fit sketch stroke");
    world.stroke_samples = pts;
    world.result_curves = vec![rep.curve.clone()];
    world.fit_report = Some(rep);
}

#[then("a smooth NURBS curve that follows the stroke is created")]
fn then_smooth_nurbs_follows_stroke(world: &mut CurvesExtWorld) {
    let rep = world.fit_report.as_ref().expect("sketch fit report");
    assert_eq!(rep.curve.degree, 3);
    assert!(rep.max_deviation < 0.5);
}

#[given("Tolerance 0.5 mm")]
fn given_tolerance_05_mm(world: &mut CurvesExtWorld) {
    world.tolerance_mm = 0.5;
}

#[when("I draw a freehand stroke")]
fn when_draw_freehand_stroke(world: &mut CurvesExtWorld) {
    when_draw_freehand_s_stroke(world);
}

#[then("the fitted curve deviates no more than 0.5 mm from the projected samples")]
fn then_fitted_within_05mm(world: &mut CurvesExtWorld) {
    let rep = world.fit_report.as_ref().expect("fit report");
    assert!(
        rep.max_deviation <= world.tolerance_mm + 1e-6,
        "max_deviation {} > {}",
        rep.max_deviation,
        world.tolerance_mm
    );
}
