// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for M49 P2 curve editing, surface continuity alignment, rebuild, and fairing (#4254).

use super::*;
use crate::surfacing::curves::NurbsCurve3D;
use crate::surfacing::keypoint_curves::{keypoint_arc_three_point, keypoint_line};
use crate::surfacing::primary_surfaces::NurbsSurfacePatch;
use crate::surfacing::symmetry::SurfaceBoundaryEdge;
use crate::surfacing::tool_contract::{ClassAContinuityTolerances, ContinuityOrder};
use crate::vec3;

fn sample_cubic_curve(rational: bool) -> NurbsCurve3D {
    let cvs = vec![
        [0.0, 0.0, 0.0],
        [2.0, 3.0, 0.5],
        [5.0, 2.5, -0.8],
        [8.0, 0.2, 0.4],
        [10.0, -1.0, 1.0],
    ];
    let weights = rational.then(|| vec![1.0, 1.4, 0.85, 1.2, 1.0]);
    NurbsCurve3D::from_cvs(3, cvs, weights).expect("cubic curve")
}

fn curvature_variation(curve: &NurbsCurve3D, samples: usize) -> f64 {
    let (t0, t1) = curve.domain();
    let ks: Vec<f64> = (0..samples)
        .map(|i| curve.curvature(t0 + (t1 - t0) * (i as f64 / (samples - 1) as f64)))
        .collect();
    ks.windows(2).map(|w| (w[1] - w[0]).abs()).sum()
}

fn curved_patch(x_offset: f64, z_tilt: f64, z_gap: f64) -> NurbsSurfacePatch {
    // 5x4 quartic-in-U, cubic-in-V patch so G0..G3 alignment leaves opposite edge untouched.
    let u_knots = vec![0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0, 1.0];
    let v_knots = vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0];
    let mut grid = Vec::with_capacity(5);
    for iu in 0..5 {
        let u = iu as f64 / 4.0;
        let x = x_offset + u * 8.0;
        let mut row = Vec::with_capacity(4);
        for iv in 0..4 {
            let v = iv as f64 / 3.0;
            let y = v * 6.0;
            let z = z_gap
                + 1.2 * (u * std::f64::consts::PI).sin()
                + 0.4 * (v * std::f64::consts::PI).sin()
                + z_tilt * u * u;
            row.push([x, y, z]);
        }
        grid.push(row);
    }
    NurbsSurfacePatch::new(4, 3, u_knots, v_knots, grid, None).expect("curved patch")
}

#[test]
fn boehm_knot_insertion_preserves_exact_geometry_rational_and_non_rational() {
    for rational in [false, true] {
        let curve = sample_cubic_curve(rational);
        let refined = insert_curve_knot(&curve, 0.35, 2).expect("insert knot");
        assert_eq!(refined.control_points.len(), curve.control_points.len() + 2);
        let (t0, t1) = curve.domain();
        for i in 0..=40 {
            let t = t0 + (t1 - t0) * (i as f64 / 40.0);
            let err = vec3::dist(curve.eval(t), refined.eval(t));
            assert!(err < 1e-12, "rational={rational} t={t}: err={err:.3e}");
        }
    }
}

#[test]
fn detach_curve_splits_into_two_exact_subcurves() {
    for rational in [false, true] {
        let curve = sample_cubic_curve(rational);
        let u_split = 0.6;
        let (left, right) = detach_curve_at(&curve, u_split).expect("detach curve");
        assert_eq!(left.domain(), (0.0, u_split));
        assert_eq!(right.domain(), (u_split, 1.0));
        assert!(vec3::dist(left.eval(u_split), right.eval(u_split)) < 1e-12);
        for i in 0..=20 {
            let tl = u_split * (i as f64 / 20.0);
            assert!(vec3::dist(curve.eval(tl), left.eval(tl)) < 1e-12);
            let tr = u_split + (1.0 - u_split) * (i as f64 / 20.0);
            assert!(vec3::dist(curve.eval(tr), right.eval(tr)) < 1e-12);
        }
    }
}

#[test]
fn elevate_curve_degree_preserves_exact_geometry() {
    for rational in [false, true] {
        let curve = sample_cubic_curve(rational);
        let elevated = elevate_curve_degree(&curve, 5).expect("elevate to degree 5");
        assert_eq!(elevated.degree, 5);
        for i in 0..=40 {
            let t = i as f64 / 40.0;
            let err = vec3::dist(curve.eval(t), elevated.eval(t));
            assert!(err < 1e-11, "rational={rational} t={t}: err={err:.3e}");
        }
    }
}

#[test]
fn rebuild_curve_produces_uniform_spans_with_small_deviation() {
    let curve = sample_cubic_curve(false);
    let res = rebuild_curve(&curve, 3, 8).expect("rebuild curve");
    assert_eq!(res.curve.degree, 3);
    assert_eq!(res.curve.control_points.len(), 11);
    assert!(
        res.max_deviation < 1e-2,
        "expected tight rebuild deviation, got {}",
        res.max_deviation
    );
    assert!(vec3::dist(res.curve.eval(0.0), curve.eval(0.0)) < 1e-10);
    assert!(vec3::dist(res.curve.eval(1.0), curve.eval(1.0)) < 1e-10);
}

#[test]
fn offset_curve_planar_offsets_line_and_arc_accurately() {
    let line = keypoint_line([0.0, 0.0, 0.0], [10.0, 0.0, 0.0]).expect("line");
    let off_line = offset_curve_planar(&line, [0.0, 0.0, 1.0], 2.5).expect("offset line");
    for i in 0..=10 {
        let t = i as f64 / 10.0;
        let p = off_line.eval(t);
        assert!((p[1] - 2.5).abs() < 1e-12);
        assert!(p[2].abs() < 1e-12);
    }

    // Semicircle of radius 5 in XY plane; inward offset (+1.0 along Z x T) gives radius 4.0.
    let arc = keypoint_arc_three_point([5.0, 0.0, 0.0], [0.0, 5.0, 0.0], [-5.0, 0.0, 0.0])
        .expect("semicircle");
    let off_arc = offset_curve_planar(&arc, [0.0, 0.0, 1.0], 1.0).expect("offset arc");
    for i in 0..=20 {
        let t = i as f64 / 20.0;
        let p = off_arc.eval(t);
        let r = (p[0] * p[0] + p[1] * p[1]).sqrt();
        assert!((r - 4.0).abs() < 1e-3, "t={t}: expected r=4.0, got {r}");
    }
}

#[test]
fn fair_curve_reduces_curvature_variation_while_locking_endpoints() {
    let noisy = NurbsCurve3D::from_cvs(
        3,
        vec![
            [0.0, 0.0, 0.0],
            [1.0, 0.8, 0.0],
            [2.0, -0.7, 0.1],
            [3.0, 1.1, -0.1],
            [4.0, -0.6, 0.1],
            [5.0, 0.9, 0.0],
            [6.0, 0.0, 0.0],
        ],
        None,
    )
    .expect("noisy curve");

    let before_var = curvature_variation(&noisy, 65);
    let faired = fair_curve(&noisy, 0.5, 12).expect("fair curve");
    let after_var = curvature_variation(&faired, 65);

    assert!(vec3::dist(faired.eval(0.0), noisy.eval(0.0)) < 1e-12);
    assert!(vec3::dist(faired.eval(1.0), noisy.eval(1.0)) < 1e-12);
    assert!(
        after_var < before_var * 0.5,
        "expected fairing to reduce curvature variation: before={before_var}, after={after_var}"
    );

    let tangent_locked =
        fair_curve_with_tangent_lock(&noisy, 0.5, 12, true).expect("tangent-locked fairing");
    assert_eq!(tangent_locked.control_points[1], noisy.control_points[1]);
    assert_eq!(tangent_locked.control_points[5], noisy.control_points[5]);
}

#[test]
fn align_surface_edge_achieves_g0_g1_g2_and_g3_within_class_a_tolerances() {
    let master = curved_patch(0.0, 0.4, 0.0);
    let slave = curved_patch(8.0, -0.9, 0.35);
    let tol = ClassAContinuityTolerances::default();

    let before = measure_surface_edge_continuity(
        &master,
        SurfaceBoundaryEdge::UMax,
        &slave,
        SurfaceBoundaryEdge::UMin,
        17,
    )
    .expect("measure before");
    assert!(!before.meets(ContinuityOrder::G0Position, tol));

    for order in [
        ContinuityOrder::G0Position,
        ContinuityOrder::G1Tangent,
        ContinuityOrder::G2Curvature,
        ContinuityOrder::G3CurvatureRate,
    ] {
        let aligned = align_surface_edge(
            &master,
            SurfaceBoundaryEdge::UMax,
            &slave,
            SurfaceBoundaryEdge::UMin,
            order,
        )
        .unwrap_or_else(|e| panic!("align {order:?} failed: {e}"));
        let report = measure_surface_edge_continuity(
            &master,
            SurfaceBoundaryEdge::UMax,
            &aligned,
            SurfaceBoundaryEdge::UMin,
            17,
        )
        .expect("measure after");
        assert!(
            report.meets(order, tol),
            "order {order:?} did not meet tolerances: {report:?}"
        );
        // Opposite boundary row (iu == 4) stays untouched.
        assert_eq!(aligned.cv_grid[4], slave.cv_grid[4]);
    }
}

#[test]
fn rebuild_detach_and_fair_surface_preserve_geometry_and_reduce_energy() {
    let patch = curved_patch(0.0, 0.5, 0.0);

    // 1. Rebuild surface.
    let rebuilt = rebuild_surface(&patch, 4, 3, 2, 2).expect("rebuild surface");
    assert_eq!(rebuilt.patch.u_degree, 4);
    assert_eq!(rebuilt.patch.v_degree, 3);
    assert_eq!(rebuilt.patch.poles_u(), 6);
    assert_eq!(rebuilt.patch.poles_v(), 5);
    assert!(
        rebuilt.max_deviation < 1e-10,
        "polynomial rebuild should be exact, got {}",
        rebuilt.max_deviation
    );

    // 2. Detach surface in U and V.
    let (u_left, u_right) = detach_surface(&patch, true, 0.45).expect("detach U");
    for iv in 0..=8 {
        let v = iv as f64 / 8.0;
        assert!(vec3::dist(patch.eval(0.2, v), u_left.eval(0.2, v)) < 1e-12);
        assert!(vec3::dist(patch.eval(0.8, v), u_right.eval(0.8, v)) < 1e-12);
    }
    let seam = measure_surface_edge_continuity(
        &u_left,
        SurfaceBoundaryEdge::UMax,
        &u_right,
        SurfaceBoundaryEdge::UMin,
        13,
    )
    .expect("seam continuity");
    assert!(seam.meets(
        ContinuityOrder::G2Curvature,
        ClassAContinuityTolerances::default()
    ));

    let (v_left, v_right) = detach_surface(&patch, false, 0.5).expect("detach V");
    for iu in 0..=8 {
        let u = iu as f64 / 8.0;
        assert!(vec3::dist(patch.eval(u, 0.25), v_left.eval(u, 0.25)) < 1e-12);
        assert!(vec3::dist(patch.eval(u, 0.75), v_right.eval(u, 0.75)) < 1e-12);
    }

    // 3. Fair noisy surface with boundary locked.
    let mut noisy = patch.clone();
    noisy.cv_grid[2][1][2] += 1.5;
    noisy.cv_grid[2][2][2] -= 1.4;
    let e_before = surface_bending_energy(&noisy);
    let faired = fair_surface(&noisy, 0.5, 15, true).expect("fair surface");
    let e_after = surface_bending_energy(&faired);
    assert!(
        e_after < e_before * 0.5,
        "expected fairing energy drop: before={e_before}, after={e_after}"
    );
    // Boundary CVs remain strictly locked.
    assert_eq!(faired.cv_grid[0], noisy.cv_grid[0]);
    assert_eq!(faired.cv_grid[4], noisy.cv_grid[4]);
    for iu in 0..5 {
        assert_eq!(faired.cv_grid[iu][0], noisy.cv_grid[iu][0]);
        assert_eq!(faired.cv_grid[iu][3], noisy.cv_grid[iu][3]);
    }
}

#[test]
fn gap20_align_surface_edge_with_report_measures_before_after_and_cv_delta() {
    let master = curved_patch(0.0, 0.5, 0.0);
    let slave = curved_patch(10.0, -0.3, 1.5);
    let (_aligned, report) = super::align_surface_edge_with_report(
        &master,
        SurfaceBoundaryEdge::UMax,
        &slave,
        SurfaceBoundaryEdge::UMin,
        ContinuityOrder::G1Tangent,
        super::AlignSurfaceOptions::default(),
    )
    .expect("align with report");

    assert!(
        report.gap_before > 1.0,
        "expected gap_before > 1.0, got {}",
        report.gap_before
    );
    assert!(
        report.gap_after < 1e-6,
        "expected gap_after < 1e-6, got {}",
        report.gap_after
    );
    assert!(
        report.angle_before_deg > 1.0,
        "expected angle_before_deg > 1.0, got {}",
        report.angle_before_deg
    );
    assert!(
        report.angle_after_deg < 1e-3,
        "expected angle_after_deg < 1e-3, got {}",
        report.angle_after_deg
    );
    assert!(
        report.max_cv_delta >= report.gap_before - 1e-6,
        "expected max_cv_delta >= gap_before: {report:?}"
    );
}

fn make_skin_sections(xs: &[f64], y_start: f64, y_dir: f64, z_scale: f64) -> Vec<NurbsCurve3D> {
    xs.iter()
        .map(|&x| {
            let z_base = 280.0 + (1150.0 - x) * 0.52;
            NurbsCurve3D::from_cvs(
                3,
                vec![
                    [x, y_start, z_base],
                    [x, y_start + y_dir * 40.0, z_base + 12.0 * z_scale],
                    [x, y_start + y_dir * 90.0, z_base + 18.0 * z_scale],
                    [x, y_start + y_dir * 150.0, z_base + 5.0 * z_scale],
                ],
                None,
            )
            .expect("section curve")
        })
        .collect()
}

#[test]
fn b4_nearest_point_continuity_handles_reparameterized_and_reversed_edges() {
    use crate::surfacing::primary_surfaces::skin_surface;
    let xs_8 = [1200.0, 1150.0, 1080.0, 1000.0, 920.0, 840.0, 780.0, 720.0];
    let xs_7 = [1150.0, 1080.0, 1000.0, 920.0, 840.0, 780.0, 720.0];
    let xs_7_rev = [720.0, 780.0, 840.0, 920.0, 1000.0, 1080.0, 1150.0];

    let hood = skin_surface(&make_skin_sections(&xs_8, 440.0, -1.0, 1.0)).expect("hood");
    let fender_fwd = skin_surface(&make_skin_sections(&xs_7, 440.0, 1.0, -1.0)).expect("fender");
    let fender_rev =
        skin_surface(&make_skin_sections(&xs_7_rev, 440.0, 1.0, -1.0)).expect("fender rev");

    for (label, fender) in [("forward", &fender_fwd), ("reversed", &fender_rev)] {
        let rep = measure_surface_edge_continuity(
            &hood,
            SurfaceBoundaryEdge::UMin,
            fender,
            SurfaceBoundaryEdge::UMin,
            33,
        )
        .expect("continuity");
        assert!(
            rep.max_position_gap_mm < 1e-4,
            "{label}: expected ~0 gap on coincident differently-parameterized edge, got {rep:?}"
        );
        assert!(
            rep.max_tangent_angle_deg < 1e-3,
            "{label}: expected ~0 angle on coincident edge, got {rep:?}"
        );
    }
}

#[test]
fn b2_b3_mismatched_span_align_g1_g2_and_low_cross_degree_elevation() {
    use crate::surfacing::primary_surfaces::skin_surface;
    let xs_8 = [1200.0, 1150.0, 1080.0, 1000.0, 920.0, 840.0, 780.0, 720.0];
    let xs_7 = [1150.0, 1080.0, 1000.0, 920.0, 840.0, 780.0, 720.0];
    let hood = skin_surface(&make_skin_sections(&xs_8, 436.0, -1.0, 1.0)).expect("hood");
    let fender = skin_surface(&make_skin_sections(&xs_7, 442.5, 1.0, 2.2)).expect("fender");
    let tol = ClassAContinuityTolerances::default();

    let (aligned_g1, rep_g1) = align_surface_edge_with_report(
        &hood,
        SurfaceBoundaryEdge::UMin,
        &fender,
        SurfaceBoundaryEdge::UMin,
        ContinuityOrder::G1Tangent,
        AlignSurfaceOptions::default(),
    )
    .expect("align G1");
    assert!(
        rep_g1.gap_after < 0.01,
        "B2: expected gap_after < 0.01 mm, got {}",
        rep_g1.gap_after
    );
    assert!(
        rep_g1.angle_after_deg < 0.1,
        "B2: expected angle_after_deg < 0.1 deg, got {}",
        rep_g1.angle_after_deg
    );
    let cont_g1 = measure_surface_edge_continuity(
        &hood,
        SurfaceBoundaryEdge::UMin,
        &aligned_g1,
        SurfaceBoundaryEdge::UMin,
        33,
    )
    .expect("cont G1");
    assert!(
        cont_g1.meets(ContinuityOrder::G1Tangent, tol),
        "{cont_g1:?}"
    );

    let (aligned_g2, rep_g2) = align_surface_edge_with_report(
        &hood,
        SurfaceBoundaryEdge::UMin,
        &aligned_g1,
        SurfaceBoundaryEdge::UMin,
        ContinuityOrder::G2Curvature,
        AlignSurfaceOptions::default(),
    )
    .expect("align G2");
    assert!(rep_g2.gap_after < 0.01, "{rep_g2:?}");
    assert!(rep_g2.angle_after_deg < 0.1, "{rep_g2:?}");
    let cont_g2 = measure_surface_edge_continuity(
        &hood,
        SurfaceBoundaryEdge::UMin,
        &aligned_g2,
        SurfaceBoundaryEdge::UMin,
        33,
    )
    .expect("cont G2");
    assert!(
        cont_g2.meets(ContinuityOrder::G2Curvature, tol),
        "B3: expected G2 after align, got {cont_g2:?}"
    );
    assert!(
        cont_g2.max_curvature_rel_err < cont_g1.max_curvature_rel_err,
        "B3: expected G2 to reduce curvature error: g1={}, g2={}",
        cont_g1.max_curvature_rel_err,
        cont_g2.max_curvature_rel_err
    );

    // Bilinear (degree 1, 2 cross-CVs) slave must auto-elevate to satisfy G2.
    let bilinear = NurbsSurfacePatch::new(
        1,
        1,
        vec![0.0, 0.0, 1.0, 1.0],
        vec![0.0, 0.0, 1.0, 1.0],
        vec![
            vec![[8.0, 0.0, 0.5], [8.0, 6.0, 0.5]],
            vec![[16.0, 0.0, 1.0], [16.0, 6.0, 1.0]],
        ],
        None,
    )
    .expect("bilinear");
    let master = curved_patch(0.0, 0.4, 0.0);
    let elevated_g2 = align_surface_edge(
        &master,
        SurfaceBoundaryEdge::UMax,
        &bilinear,
        SurfaceBoundaryEdge::UMin,
        ContinuityOrder::G2Curvature,
    )
    .expect("align bilinear to G2");
    let cont_bi = measure_surface_edge_continuity(
        &master,
        SurfaceBoundaryEdge::UMax,
        &elevated_g2,
        SurfaceBoundaryEdge::UMin,
        17,
    )
    .expect("cont bilinear G2");
    assert!(
        cont_bi.meets(ContinuityOrder::G2Curvature, tol),
        "bilinear G2 failed: {cont_bi:?}"
    );
}
