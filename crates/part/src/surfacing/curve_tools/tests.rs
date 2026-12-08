// SPDX-License-Identifier: GPL-2.0-only
//! Mathematical unit tests for M49 Step 6B-2 curve editing & keypoint parity tools.

use super::*;
use crate::surfacing::blend_curve::CurveEnd;
use crate::surfacing::curves::NurbsCurve3D;
use crate::surfacing::keypoint_curves::keypoint_line;
use crate::surfacing::tool_contract::ContinuityOrder;
use crate::vec3;
use std::f64::consts::PI;

#[test]
fn reverse_curve_preserves_rational_and_nonrational_geometry() {
    let curve = NurbsCurve3D::from_cvs(
        3,
        vec![
            [0.0, 0.0, 0.0],
            [2.0, 3.5, 1.0],
            [5.0, 2.0, -1.5],
            [8.0, 0.5, 0.25],
            [11.0, -1.0, 2.0],
        ],
        Some(vec![1.0, 1.4, 0.85, 1.2, 1.0]),
    )
    .expect("rational curve");
    let rev = reverse_curve(&curve);
    for i in 0..=40 {
        let u = i as f64 / 40.0;
        let err = vec3::dist(curve.eval(u), rev.eval(1.0 - u));
        assert!(err < 1e-12, "reverse_curve mismatch {err} at u={u}");
    }
    let t_orig = curve.unit_tangent(0.25).expect("t_orig");
    let t_rev = rev.unit_tangent(0.75).expect("t_rev");
    assert!((vec3::dot(t_orig, t_rev) + 1.0).abs() < 1e-12);
}

#[test]
fn curve_fillet_corner_lines_has_exact_radius_tangency_and_trims() {
    let line_a = keypoint_line([0.0, 0.0, 0.0], [10.0, 0.0, 0.0]).expect("line_a");
    let line_b = keypoint_line([10.0, 0.0, 0.0], [10.0, 10.0, 0.0]).expect("line_b");
    let r = 2.5;
    let res = curve_fillet(&line_a, &line_b, r, true).expect("fillet");

    let expected_center = [10.0 - r, r, 0.0];
    assert!(vec3::dist(res.tangent_point_a, [10.0 - r, 0.0, 0.0]) < 1e-10);
    assert!(vec3::dist(res.tangent_point_b, [10.0, r, 0.0]) < 1e-10);
    for i in 0..=32 {
        let t = i as f64 / 32.0;
        let p = res.fillet_arc.eval(t);
        let r_err = (vec3::dist(p, expected_center) - r).abs();
        assert!(r_err < 1e-10, "fillet radius error {r_err} at t={t}");
    }
    let ta_arc = res.fillet_arc.unit_tangent(0.0).expect("arc start tangent");
    let tb_arc = res.fillet_arc.unit_tangent(1.0).expect("arc end tangent");
    assert!((vec3::dot(ta_arc, [1.0, 0.0, 0.0]) - 1.0).abs() < 1e-10);
    assert!((vec3::dot(tb_arc, [0.0, 1.0, 0.0]) - 1.0).abs() < 1e-10);

    let trimmed_a = res.trimmed_a.expect("trimmed_a");
    let trimmed_b = res.trimmed_b.expect("trimmed_b");
    let (_, ta1) = trimmed_a.domain();
    let (tb0, _) = trimmed_b.domain();
    assert!(vec3::dist(trimmed_a.eval(ta1), res.fillet_arc.eval(0.0)) < 1e-10);
    assert!(vec3::dist(trimmed_b.eval(tb0), res.fillet_arc.eval(1.0)) < 1e-10);
}

#[test]
fn curve_fillet_handles_curved_nurbs_input() {
    let line_a = keypoint_line([0.0, 0.0, 0.0], [10.0, 0.0, 0.0]).expect("line_a");
    let curve_b = NurbsCurve3D::from_cvs(
        2,
        vec![[10.0, 0.0, 0.0], [11.0, 5.0, 0.0], [9.0, 10.0, 0.0]],
        None,
    )
    .expect("curve_b");
    let r = 1.5;
    let res = curve_fillet(&line_a, &curve_b, r, true).expect("curved fillet");

    let k_mid = res.fillet_arc.curvature(0.5);
    assert!(
        (k_mid - 1.0 / r).abs() < 1e-6,
        "curved fillet curvature {k_mid} != {}",
        1.0 / r
    );
    let ta = line_a.unit_tangent(res.param_a).expect("ta");
    let tb = curve_b.unit_tangent(res.param_b).expect("tb");
    let t_arc0 = res.fillet_arc.unit_tangent(0.0).expect("arc0");
    let t_arc1 = res.fillet_arc.unit_tangent(1.0).expect("arc1");
    assert!((vec3::dot(ta, t_arc0).abs() - 1.0).abs() < 1e-6);
    assert!((vec3::dot(tb, t_arc1).abs() - 1.0).abs() < 1e-6);
}

#[test]
fn break_curve_at_inflections_splits_planar_s_curve_cleanly() {
    // Symmetric planar cubic Bezier S-curve with exact inflection at t = 0.5.
    let s_curve = NurbsCurve3D::from_cvs(
        3,
        vec![
            [0.0, 0.0, 0.0],
            [2.0, 4.0, 0.0],
            [4.0, -4.0, 0.0],
            [6.0, 0.0, 0.0],
        ],
        None,
    )
    .expect("s_curve");
    let segs = break_curve_at_inflections(&s_curve, 64).expect("inflection split");
    assert_eq!(segs.len(), 2, "expected 2 segments at single inflection");
    let (_, u_split) = segs[0].domain();
    assert!((u_split - 0.5).abs() < 1e-10, "inflection u={u_split}");
    assert!(s_curve.curvature(u_split) < 1e-10);
    for seg in &segs {
        let (a, b) = seg.domain();
        for i in 0..=16 {
            let t = a + (b - a) * (i as f64 / 16.0);
            assert!(vec3::dist(seg.eval(t), s_curve.eval(t)) < 1e-11);
        }
    }

    // Strictly convex arc should not split.
    let convex = NurbsCurve3D::from_cvs(
        2,
        vec![[0.0, 0.0, 0.0], [2.0, 3.0, 0.0], [4.0, 0.0, 0.0]],
        None,
    )
    .expect("convex");
    let convex_segs = break_curve_at_inflections(&convex, 32).expect("convex split");
    assert_eq!(convex_segs.len(), 1);
}

#[test]
fn planarize_curve_projects_onto_explicit_and_pca_planes() {
    let curve_3d = NurbsCurve3D::from_cvs(
        3,
        vec![
            [0.0, 0.0, 0.5],
            [2.0, 3.0, -0.4],
            [5.0, 2.0, 0.6],
            [8.0, 0.0, -0.2],
        ],
        None,
    )
    .expect("3d curve");

    let flat_xy = planarize_curve(&curve_3d, Some([0.0, 0.0, 2.0]), Some([0.0, 0.0, 1.0]))
        .expect("explicit plane");
    for i in 0..=20 {
        let t = i as f64 / 20.0;
        let p = flat_xy.eval(t);
        let orig = curve_3d.eval(t);
        assert!((p[2] - 2.0).abs() < 1e-12);
        assert!((p[0] - orig[0]).abs() < 1e-12);
        assert!((p[1] - orig[1]).abs() < 1e-12);
    }

    let flat_pca = planarize_curve(&curve_3d, None, None).expect("pca plane");
    let p0 = flat_pca.eval(0.0);
    let p1 = flat_pca.eval(0.5);
    let p2 = flat_pca.eval(1.0);
    let n = vec3::normalize(vec3::cross(vec3::sub(p1, p0), vec3::sub(p2, p0)), 1e-12).expect("n");
    for i in 0..=20 {
        let t = i as f64 / 20.0;
        let d = vec3::dot(vec3::sub(flat_pca.eval(t), p0), n).abs();
        assert!(d < 1e-12, "pca planarized out-of-plane error {d}");
    }
}

#[test]
fn combine_curves_reconstructs_exact_3d_sine_parabola_intersection() {
    // XY view: y = 2 * sin(pi * x / 10), x in [0, 10]
    let xy_pts: Vec<[f64; 3]> = (0..=20)
        .map(|i| {
            let x = 10.0 * (i as f64 / 20.0);
            [x, 2.0 * (PI * x / 10.0).sin(), 0.0]
        })
        .collect();
    // XZ view: z = 0.04 * (x - 5)^2, x in [0, 10]
    let xz_pts: Vec<[f64; 3]> = (0..=20)
        .map(|i| {
            let x = 10.0 * (i as f64 / 20.0);
            [x, 0.0, 0.04 * (x - 5.0).powi(2)]
        })
        .collect();
    let curve_xy = NurbsCurve3D::interpolate_edit_points(3, &xy_pts).expect("xy");
    let curve_xz = NurbsCurve3D::interpolate_edit_points(3, &xz_pts).expect("xz");

    let combined = combine_curves(&curve_xy, [0.0, 0.0, 1.0], &curve_xz, [0.0, 1.0, 0.0], 25)
        .expect("combine_curves");

    for i in 0..=30 {
        let t = i as f64 / 30.0;
        let p = combined.eval(t);
        let y_expected = 2.0 * (PI * p[0] / 10.0).sin();
        let z_expected = 0.04 * (p[0] - 5.0).powi(2);
        assert!(
            (p[1] - y_expected).abs() < 1e-3,
            "y mismatch at x={}: {} vs {y_expected}",
            p[0],
            p[1]
        );
        assert!(
            (p[2] - z_expected).abs() < 1e-3,
            "z mismatch at x={}: {} vs {z_expected}",
            p[0],
            p[2]
        );
    }
}

#[test]
fn stretch_curve_maps_endpoints_and_preserves_shape() {
    let curve = NurbsCurve3D::from_cvs(
        3,
        vec![
            [0.0, 0.0, 0.0],
            [1.0, 2.0, 0.0],
            [3.0, 2.0, 0.0],
            [4.0, 0.0, 0.0],
        ],
        None,
    )
    .expect("curve");
    let orig_len = curve.arc_length(32);
    let new_start = [2.0, -3.0, 1.0];
    let new_end = [2.0, 5.0, 1.0]; // length 8 = 2x original chord 4, rotated 90 deg
    let stretched = stretch_curve(&curve, new_start, new_end).expect("stretch");

    assert!(vec3::dist(stretched.eval(0.0), new_start) < 1e-12);
    assert!(vec3::dist(stretched.eval(1.0), new_end) < 1e-12);
    let new_len = stretched.arc_length(32);
    assert!(
        (new_len - 2.0 * orig_len).abs() < 1e-9,
        "arc length should scale 2x: {new_len} vs {}",
        2.0 * orig_len
    );
}

#[test]
fn project_tangent_aligns_g1_and_g2_without_moving_endpoint() {
    let curve = NurbsCurve3D::from_cvs(
        3,
        vec![
            [0.0, 0.0, 0.0],
            [1.0, 2.0, 0.5],
            [3.0, 3.0, -0.5],
            [6.0, 1.0, 0.0],
        ],
        None,
    )
    .expect("curve");

    let target = [1.0, 0.0, 0.0];
    let g1 =
        project_tangent(&curve, CurveEnd::Start, target, ContinuityOrder::G1Tangent).expect("g1");
    assert!(vec3::dist(g1.eval(0.0), curve.eval(0.0)) < 1e-12);
    let t0 = g1.unit_tangent(0.0).expect("t0");
    assert!((vec3::dot(t0, target) - 1.0).abs() < 1e-12);

    let g2 = project_tangent(
        &curve,
        CurveEnd::End,
        [0.0, -1.0, 0.0],
        ContinuityOrder::G2Curvature,
    )
    .expect("g2");
    assert!(vec3::dist(g2.eval(1.0), curve.eval(1.0)) < 1e-12);
    let t1 = g2.unit_tangent(1.0).expect("t1");
    assert!((vec3::dot(t1, [0.0, -1.0, 0.0]) - 1.0).abs() < 1e-12);
    assert!(g2.curvature(1.0) < 1e-10, "G2 endpoint curvature not zero");
}

#[test]
fn fit_curve_to_points_achieves_low_rms_and_exact_endpoints() {
    let pts: Vec<[f64; 3]> = (0..=40)
        .map(|i| {
            let t = i as f64 / 40.0;
            let x = 10.0 * t;
            let y = 1.5 * (PI * t).sin();
            let z = 0.5 * (2.0 * PI * t).sin();
            [x, y, z]
        })
        .collect();
    let report = fit_curve_to_points(&pts, 3, 8).expect("fit");
    assert_eq!(report.curve.degree, 3);
    assert_eq!(report.curve.control_points.len(), 8);
    assert!(vec3::dist(report.curve.eval(0.0), pts[0]) < 1e-12);
    assert!(vec3::dist(report.curve.eval(1.0), *pts.last().unwrap()) < 1e-12);
    assert!(
        report.rms_deviation < 1e-2,
        "rms_deviation too high: {}",
        report.rms_deviation
    );
    assert!(report.max_deviation >= report.rms_deviation);
}

#[test]
fn keypoint_rectangle_and_line_tangent_to_circle_are_exact() {
    let rect = keypoint_rectangle([1.0, 2.0, 3.0], [1.0, 0.0, 0.0], [0.2, 1.0, 0.0], 6.0, 4.0)
        .expect("rect");
    for i in 0..4 {
        let end_i = rect[i].eval(1.0);
        let start_next = rect[(i + 1) % 4].eval(0.0);
        assert!(vec3::dist(end_i, start_next) < 1e-12);
    }
    assert!((rect[0].arc_length(4) - 6.0).abs() < 1e-12);
    assert!((rect[1].arc_length(4) - 4.0).abs() < 1e-12);

    let center = [0.0, 0.0, 0.0];
    let normal = [0.0, 0.0, 1.0];
    let r = 3.0;
    let p_out = [5.0, 0.0, 0.0];
    let tan_pos = keypoint_line_tangent_to_circle(p_out, center, normal, r, 1.0).expect("tan+");
    let tan_neg = keypoint_line_tangent_to_circle(p_out, center, normal, r, -1.0).expect("tan-");
    for tan in [&tan_pos, &tan_neg] {
        let tp = tan.eval(1.0);
        assert!((vec3::dist(tp, center) - r).abs() < 1e-12);
        let radial = vec3::sub(tp, center);
        let line_dir = vec3::sub(tp, p_out);
        assert!(vec3::dot(radial, line_dir).abs() < 1e-12);
        assert!((vec3::dist(p_out, tp) - 4.0).abs() < 1e-12); // 3-4-5 triangle
    }
    assert!(vec3::dist(tan_pos.eval(1.0), tan_neg.eval(1.0)) > 4.0);
}

#[test]
fn keypoint_arc_tangent_and_join_curves_are_exact() {
    let arc = keypoint_arc_tangent([0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [5.0, 5.0, 0.0])
        .expect("tangent arc");
    let center = [0.0, 5.0, 0.0];
    assert!(vec3::dist(arc.eval(0.0), [0.0, 0.0, 0.0]) < 1e-12);
    assert!(vec3::dist(arc.eval(1.0), [5.0, 5.0, 0.0]) < 1e-12);
    let t0 = arc.unit_tangent(0.0).expect("t0");
    assert!((vec3::dot(t0, [1.0, 0.0, 0.0]) - 1.0).abs() < 1e-12);
    for i in 0..=24 {
        let t = i as f64 / 24.0;
        assert!((vec3::dist(arc.eval(t), center) - 5.0).abs() < 1e-12);
    }

    // Join a degree-1 line with the degree-2 rational arc.
    let line = keypoint_line([-5.0, 0.0, 0.0], [0.0, 0.0, 0.0]).expect("line");
    let joined = keypoint_join_curves(&line, &arc, 1e-6).expect("join");
    assert_eq!(joined.degree, 2);
    assert!(vec3::dist(joined.eval(0.0), [-5.0, 0.0, 0.0]) < 1e-12);
    assert!(vec3::dist(joined.eval(1.0), [5.0, 5.0, 0.0]) < 1e-12);
    // Verify exact piecewise geometry on both spans across the C0 junction knot.
    let split = joined.knots[joined.degree + 2];
    assert!(vec3::dist(joined.eval(split), [0.0, 0.0, 0.0]) < 1e-12);
    for i in 0..=10 {
        let f = i as f64 / 10.0;
        assert!(vec3::dist(joined.eval(f * split), line.eval(f)) < 1e-11);
        assert!(vec3::dist(joined.eval(split + f * (1.0 - split)), arc.eval(f)) < 1e-11);
    }
    let expected_len = line.arc_length(8) + arc.arc_length(32);
    assert!((joined.arc_length(128) - expected_len).abs() < 1e-3);

    // Break then re-join roundtrip.
    let (left, right) = keypoint_break_curve(&arc, 0.5).expect("break");
    let rejoined = keypoint_join_curves(&left, &right, 1e-9).expect("rejoin");
    assert!((rejoined.arc_length(32) - arc.arc_length(32)).abs() < 1e-9);
}
