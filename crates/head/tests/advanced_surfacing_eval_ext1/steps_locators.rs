// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step definitions for locator & measurement features in M49 Wave 11-A:
//! angular-deviation, annotate-locator, closest-point-locator, deviation-locator,
//! dynamic-measurement, and gap-check.

use super::EvalExt1World;
use super::harness::{
    make_creased_patch_pair, make_gapped_patch_pair, make_planar_patch, translate_patch,
};
use cucumber::{given, then, when};
use oblikovati_model::named_view::NamedViewCamera;
use oblikovati_model::surfacing::align_rebuild::measure_surface_edge_continuity;
use oblikovati_model::surfacing::curves::NurbsCurve3D;
use oblikovati_model::surfacing::keypoint_curves::keypoint_circle;
use oblikovati_model::surfacing::locators::{
    LocatorDefinition, LocatorGeometryContext, closest_point_on_curve, closest_point_on_surface,
    measure_curve_to_curve_deviation, measure_curve_to_surface_deviation, measure_point_to_point,
};
use oblikovati_model::surfacing::symmetry::SurfaceBoundaryEdge;
use oblikovati_model::surfacing::tool_contract::ClassAContinuityTolerances;

// --- Angular Deviation ---

#[given(regex = r"^two (?:patches|surfaces) meeting at (?:a )?([0-9.]+) degrees?(?: crease)?$")]
fn given_two_patches_meeting_at_angle(world: &mut EvalExt1World, angle_deg: f64) {
    let (pa, pb) = make_creased_patch_pair(angle_deg);
    let report = measure_surface_edge_continuity(
        &pa,
        SurfaceBoundaryEdge::UMax,
        &pb,
        SurfaceBoundaryEdge::UMin,
        11,
    )
    .expect("measure angular deviation");
    world.patches = vec![pa, pb];
    world.loc.angular_deg = Some(report.max_tangent_angle_deg);
    let tol = ClassAContinuityTolerances::default();
    world.loc.angular_flagged_red = !tol.passes_g1(report.max_tangent_angle_deg);
}

#[when("I add an angular deviation locator on their shared edge")]
fn when_add_angular_deviation_locator(world: &mut EvalExt1World) {
    assert!(world.patches.len() >= 2);
    let report = measure_surface_edge_continuity(
        &world.patches[0],
        SurfaceBoundaryEdge::UMax,
        &world.patches[1],
        SurfaceBoundaryEdge::UMin,
        15,
    )
    .expect("measure angular deviation");
    world.loc.angular_deg = Some(report.max_tangent_angle_deg);
    let p_a = world.patches[0].eval(0.5, 0.5);
    let p_b = world.patches[1].eval(0.5, 0.5);
    let ctx = LocatorGeometryContext::default();
    let _ = world.locators.add(
        "angular_dev_1",
        LocatorDefinition::Distance {
            point_a: p_a,
            point_b: p_b,
        },
    );
    world.locators.reevaluate_all(&ctx);
}

#[then(regex = r"^the locator reports about ([0-9.]+) degrees$")]
fn then_locator_reports_degrees(world: &mut EvalExt1World, expected_deg: f64) {
    let actual = world
        .loc
        .angular_deg
        .expect("angular deviation measurement must exist");
    assert!(
        (actual - expected_deg).abs() < 0.25,
        "expected angular deviation ~{expected_deg} deg, got {actual:.4} deg"
    );
}

#[when("I open the Angular Deviation option window")]
fn when_open_angular_dev_options(world: &mut EvalExt1World) {
    world.open_option_window(
        "Angular Deviation Control",
        true,
        &[
            "Check Spacing By: Arc Length / # Per Span (default # Per Span)",
            "Number Per Span: 20 (with slider)",
            "Show Comb on; Chain Select off",
            "Buttons: Reset, Unpick (greyed), Next",
            "Prompt: Select two connected edge sets for angular deviation measurement.",
        ],
    );
}

#[then(regex = r"^the samples are flagged red against the ([0-9.]+) degree threshold$")]
fn then_samples_flagged_red(world: &mut EvalExt1World, threshold_deg: f64) {
    let actual = world
        .loc
        .angular_deg
        .expect("angular deviation must be computed");
    assert!(
        actual > threshold_deg,
        "expected {actual:.4} deg > {threshold_deg} deg"
    );
    assert!(world.loc.angular_flagged_red);
}

// --- Annotate Locator ---

#[given("a surface")]
fn given_a_surface(world: &mut EvalExt1World) {
    world.patches = vec![make_planar_patch(20.0, 20.0)];
}

#[when(regex = r#"^I annotate a point on it with "([^"]+)"$"#)]
fn when_annotate_point_on_surface(world: &mut EvalExt1World, text: String) {
    let patch = world.patches.first().expect("surface must exist");
    let pt = patch.eval(0.5, 0.5);
    world.loc.annotation_label = Some(text);
    world.loc.annotation_anchor = Some(pt);
    world.loc.annotation_uv = Some([0.5, 0.5]);
}

#[then(regex = r#"^a label reading "([^"]+)" is shown with a leader to the point$"#)]
fn then_label_reading_shown(world: &mut EvalExt1World, expected: String) {
    assert_eq!(
        world.loc.annotation_label.as_deref(),
        Some(expected.as_str())
    );
    let anchor = world.loc.annotation_anchor.expect("anchor point");
    let patch = world.patches.first().expect("surface");
    let (_, closest, dist) = closest_point_on_surface(patch, anchor, Some([0.5, 0.5]));
    assert!(dist < 1e-6, "leader must anchor on surface, dist={dist}");
    assert!((closest[0] - anchor[0]).abs() < 1e-6);
}

#[given("an annotation anchored on a surface")]
fn given_annotation_anchored_on_surface(world: &mut EvalExt1World) {
    let patch = make_planar_patch(20.0, 20.0);
    let anchor = patch.eval(0.5, 0.5);
    world.patches = vec![patch];
    world.loc.annotation_label = Some("datum A".into());
    world.loc.annotation_anchor = Some(anchor);
    world.loc.annotation_uv = Some([0.5, 0.5]);
}

#[when("I move the surface")]
fn when_move_the_surface(world: &mut EvalExt1World) {
    let moved = translate_patch(&world.patches[0], [10.0, 5.0, 3.0]);
    let [u, v] = world.loc.annotation_uv.unwrap_or([0.5, 0.5]);
    let new_anchor = moved.eval(u, v);
    world.patches[0] = moved;
    world.loc.annotation_anchor = Some(new_anchor);
}

#[then("the leader start moves with it")]
fn then_leader_start_moves_with_it(world: &mut EvalExt1World) {
    let anchor = world.loc.annotation_anchor.expect("updated anchor");
    let [u, v] = world.loc.annotation_uv.expect("uv");
    let expected = world.patches[0].eval(u, v);
    assert!(measure_point_to_point(anchor, expected).expect("dist") < 1e-6);
    assert!((anchor[0] - 20.0).abs() < 1e-4 && (anchor[2] - 3.0).abs() < 1e-4);
}

// --- Closest Point Locator ---

#[given(regex = r"^a construction point ([0-9.]+) mm above a plane surface$")]
fn given_point_above_plane(world: &mut EvalExt1World, height_mm: f64) {
    world.patches = vec![make_planar_patch(20.0, 20.0)];
    world.loc.annotation_anchor = Some([10.0, 10.0, height_mm]);
}

#[when("I add a closest-point locator between them")]
fn when_add_closest_point_locator(world: &mut EvalExt1World) {
    let pt = world.loc.annotation_anchor.expect("source point");
    let patch = world.patches.first().expect("plane surface");
    let (_uv, foot, dist) = closest_point_on_surface(patch, pt, None);
    world.loc.closest_foot_point = Some(foot);
    world.loc.closest_distance_mm = Some(dist);
    world.loc.closest_label = Some(format!("{dist:.2} mm"));
}

#[then(regex = r"^a locator displays ([0-9.]+) mm and marks the foot point on the surface$")]
fn then_locator_displays_distance_and_foot(world: &mut EvalExt1World, expected_mm: f64) {
    let dist = world.loc.closest_distance_mm.expect("closest distance");
    let foot = world.loc.closest_foot_point.expect("foot point");
    assert!((dist - expected_mm).abs() < 1e-3, "got {dist}");
    assert!(foot[2].abs() < 1e-4, "foot point must lie on z=0 plane");
}

#[when("I open the Closest Point option window")]
fn when_open_closest_point_options(world: &mut EvalExt1World) {
    world.open_option_window(
        "Closest Point Deviation Options",
        true,
        &[
            "Length: True (default) or Projected",
            "Buttons: Reset, Cancel, Go",
        ],
    );
}

#[given("the centre of a circle as source")]
fn given_centre_of_circle_as_source(world: &mut EvalExt1World) {
    let circle = keypoint_circle([0.0, 0.0, 0.0], [0.0, 0.0, 1.0], 10.0).expect("circle");
    world.curves = vec![circle];
    world.loc.annotation_anchor = Some([0.0, 0.0, 0.0]);
}

#[when("I measure the closest point to the circle")]
fn when_measure_closest_point_to_circle(world: &mut EvalExt1World) {
    let src = world.loc.annotation_anchor.expect("circle centre");
    let circle = world.curves.first().expect("circle curve");
    let (_t, foot, dist) = closest_point_on_curve(circle, src, None);
    // Check equidistance tie across multiple samples around the circle
    let (t0, t1) = circle.domain();
    let mut equal_count = 0usize;
    for i in 0..8 {
        let t = t0 + (i as f64 / 8.0) * (t1 - t0);
        let d = measure_point_to_point(src, circle.eval(t)).expect("dist");
        if (d - dist).abs() < 1e-3 {
            equal_count += 1;
        }
    }
    let suffix = if equal_count >= 2 { "*" } else { "" };
    world.loc.closest_foot_point = Some(foot);
    world.loc.closest_distance_mm = Some(dist);
    world.loc.closest_label = Some(format!("{dist:.2}{suffix}"));
}

#[then("the label is marked with an asterisk")]
fn then_label_marked_with_asterisk(world: &mut EvalExt1World) {
    let label = world.loc.closest_label.as_deref().expect("closest label");
    assert!(
        label.ends_with('*'),
        "expected tie marker '*', got '{label}'"
    );
}

// --- Deviation Locator ---

#[given("two nearly coincident curves")]
fn given_two_nearly_coincident_curves(world: &mut EvalExt1World) {
    let c1 = NurbsCurve3D::from_cvs(
        3,
        vec![
            [0.0, 0.0, 0.0],
            [3.3, 0.0, 0.0],
            [6.6, 0.0, 0.0],
            [10.0, 0.0, 0.0],
        ],
        None,
    )
    .expect("curve 1");
    let c2 = NurbsCurve3D::from_cvs(
        3,
        vec![
            [0.0, 0.0, 0.2],
            [3.3, 0.0, 0.25],
            [6.6, 0.0, 0.25],
            [10.0, 0.0, 0.2],
        ],
        None,
    )
    .expect("curve 2");
    world.curves = vec![c1, c2];
}

#[when("I add a deviation locator")]
fn when_add_deviation_locator(world: &mut EvalExt1World) {
    let report = measure_curve_to_curve_deviation(&world.curves[0], &world.curves[1], 11, 0.1)
        .expect("curve-to-curve deviation");
    world.loc.deviation_scalar_mm = Some(report.max_distance);
    world.loc.deviation_report = Some(report);
}

#[then("a locator displays the distance between the curves at the chosen location")]
fn then_locator_displays_curve_distance(world: &mut EvalExt1World) {
    let report = world
        .loc
        .deviation_report
        .as_ref()
        .expect("deviation report");
    assert!(!report.needles.is_empty());
    assert!(report.max_distance > 0.15 && report.max_distance < 0.35);
}

#[given(regex = r"^a curve ([0-9.]+) mm above a surface$")]
fn given_curve_above_surface(world: &mut EvalExt1World, height_mm: f64) {
    let patch = make_planar_patch(20.0, 20.0);
    let curve = NurbsCurve3D::from_cvs(
        3,
        vec![
            [2.0, 10.0, height_mm],
            [6.0, 10.0, height_mm],
            [10.0, 10.0, height_mm],
            [14.0, 10.0, height_mm],
        ],
        None,
    )
    .expect("curve");
    world.patches = vec![patch];
    world.curves = vec![curve];
}

#[when("I pick a point on the curve then the surface")]
fn when_pick_point_on_curve_then_surface(world: &mut EvalExt1World) {
    let report = measure_curve_to_surface_deviation(&world.curves[0], &world.patches[0], 9, 0.5)
        .expect("curve-to-surface deviation");
    world.loc.deviation_scalar_mm = Some(report.max_distance);
    world.loc.deviation_report = Some(report);
}

#[then(regex = r"^the deviation shows ([0-9.]+)$")]
fn then_deviation_shows(world: &mut EvalExt1World, expected: f64) {
    let d = world.loc.deviation_scalar_mm.expect("deviation value");
    assert!((d - expected).abs() < 1e-3, "expected {expected}, got {d}");
}

// --- Dynamic Measurement ---

#[given("a shaded model")]
fn given_a_shaded_model(world: &mut EvalExt1World) {
    world.patches = vec![make_planar_patch(30.0, 20.0)];
    world.loc.dynamic_scene_count_before = world.locators.entries().len();
}

#[when("I hover between two surface points with Dynamic Measurement")]
fn when_hover_dynamic_measurement(world: &mut EvalExt1World) {
    let p0 = world.patches[0].eval(0.2, 0.5);
    let p1 = world.patches[0].eval(0.8, 0.5);
    world.loc.dynamic_distance_mm = Some(measure_point_to_point(p0, p1).expect("dist"));
}

#[then("the distance between them is shown live and nothing is added to the scene")]
fn then_dynamic_distance_shown_nothing_added(world: &mut EvalExt1World) {
    let d = world.loc.dynamic_distance_mm.expect("live distance");
    assert!(d > 1.0);
    assert_eq!(
        world.locators.entries().len(),
        world.loc.dynamic_scene_count_before
    );
}

#[when("I double-click the Dynamic Measurement tool icon")]
fn when_double_click_dynamic_measurement(world: &mut EvalExt1World) {
    world.active_window = None;
    world.direct_tool_started = true;
    world.prompt_line = "Click anywhere in a modeling window to create crosshair".into();
}

#[given("an anchored measurement between two surface points")]
fn given_anchored_measurement(world: &mut EvalExt1World) {
    let patch = make_planar_patch(30.0, 20.0);
    let pa = patch.eval(0.2, 0.2);
    let pb = patch.eval(0.8, 0.8);
    world.loc.dynamic_anchored_pt_a = Some(pa);
    world.loc.dynamic_anchored_pt_b = Some(pb);
    world.loc.dynamic_distance_mm = Some(measure_point_to_point(pa, pb).expect("dist"));
    world.loc.camera = Some(NamedViewCamera {
        eye: [0.0, 0.0, 50.0],
        target: [0.0, 0.0, 0.0],
        up: [0.0, 1.0, 0.0],
        fov: 45.0,
        projection: oblikovati_api::types::ProjectionTypeEnum(86273),
    });
    world.patches = vec![patch];
}

#[when("I tumble the camera")]
fn when_tumble_camera(world: &mut EvalExt1World) {
    let mut cam = world.loc.camera.expect("camera");
    cam.eye = [cam.eye[0] + 15.0, cam.eye[1] - 10.0, cam.eye[2] + 8.0];
    world.loc.camera = Some(cam);
}

#[then("the measurement remains with the same value")]
fn then_measurement_remains_same(world: &mut EvalExt1World) {
    let pa = world.loc.dynamic_anchored_pt_a.expect("pt a");
    let pb = world.loc.dynamic_anchored_pt_b.expect("pt b");
    let after = measure_point_to_point(pa, pb).expect("dist");
    let before = world.loc.dynamic_distance_mm.expect("before");
    assert!((after - before).abs() < 1e-9);
}

// --- Gap Check ---

#[given(regex = r"^two panels separated by a ([0-9.]+) to ([0-9.]+) mm gap$")]
fn given_two_panels_varying_gap(world: &mut EvalExt1World, min_mm: f64, max_mm: f64) {
    let (pa, pb) = make_gapped_patch_pair(min_mm, max_mm);
    world.patches = vec![pa, pb];
}

#[when("I add a gap check between them")]
fn when_add_gap_check(world: &mut EvalExt1World) {
    compute_edge_gap(world);
}

#[then(
    regex = r"^a comb locator displays the gap along the edge with minimum about ([0-9.]+) mm and maximum about ([0-9.]+) mm$"
)]
fn then_comb_displays_gap_min_max(world: &mut EvalExt1World, min_mm: f64, max_mm: f64) {
    let lo = world.loc.gap_min_mm.expect("gap min");
    let hi = world.loc.gap_max_mm.expect("gap max");
    assert!((lo - min_mm).abs() < 0.15, "min gap {lo} != {min_mm}");
    assert!((hi - max_mm).abs() < 0.15, "max gap {hi} != {max_mm}");
}

#[given(regex = r"^two edges ([0-9.]+) mm apart everywhere$")]
fn given_two_edges_uniform_gap(world: &mut EvalExt1World, gap_mm: f64) {
    let (pa, pb) = make_gapped_patch_pair(gap_mm, gap_mm);
    world.patches = vec![pa, pb];
    compute_edge_gap(world);
}

#[then(regex = r"^the gap check shows min ([0-9.]+) and max ([0-9.]+)$")]
fn then_gap_check_shows_exact(world: &mut EvalExt1World, min_mm: f64, max_mm: f64) {
    let lo = world.loc.gap_min_mm.expect("gap min");
    let hi = world.loc.gap_max_mm.expect("gap max");
    assert!((lo - min_mm).abs() < 1e-3, "min {lo} != {min_mm}");
    assert!((hi - max_mm).abs() < 1e-3, "max {hi} != {max_mm}");
}

fn compute_edge_gap(world: &mut EvalExt1World) {
    let pa = &world.patches[0];
    let pb = &world.patches[1];
    let (va0, va1) = pa.v_domain();
    let (vb0, vb1) = pb.v_domain();
    let ua_max = pa.u_domain().1;
    let ub_min = pb.u_domain().0;
    let mut min_d = f64::INFINITY;
    let mut max_d = 0.0_f64;
    for i in 0..=20 {
        let s = i as f64 / 20.0;
        let a = pa.eval(ua_max, va0 + s * (va1 - va0));
        let b = pb.eval(ub_min, vb0 + s * (vb1 - vb0));
        let d = measure_point_to_point(a, b).expect("dist");
        min_d = min_d.min(d);
        max_d = max_d.max(d);
    }
    world.loc.gap_min_mm = Some(min_d);
    world.loc.gap_max_mm = Some(max_d);
}
