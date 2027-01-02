// SPDX-License-Identifier: GPL-2.0-only
//! Mathematical unit tests for M49 Step 6B-2 curve editing & keypoint join tools.

use super::*;
use crate::surfacing::curves::NurbsCurve3D;
use crate::surfacing::keypoint_curves::{keypoint_arc_three_point, keypoint_line};
use crate::vec3;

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

/// The nearest plane without a condition moves the ends of a curve (#4405).
#[test]
fn locked_ends_stay_at_their_places() {
    let bent = [[0.0; 3], [2.0, 3.0, 0.4], [5.0, 2.0, 0.6], [8.0, 0.0, 1.0]];
    let looped = [[0.0; 3], [4.0, 3.0, 0.4], [8.0, -2.0, -0.6], [0.0; 3]];
    for points in [bent, looped] {
        let curve = NurbsCurve3D::from_cvs(3, points.to_vec(), None).expect("curve");
        let flat = planarize_with_locked_ends(&curve).expect("flat curve");
        for end in [0.0, 1.0] {
            assert!(vec3::dist(flat.eval(end), curve.eval(end)) < 1e-12);
        }
        let [start, first, second] = [0.0, 0.3, 0.6].map(|at| flat.eval(at));
        let normal = vec3::cross(vec3::sub(first, start), vec3::sub(second, start));
        for point in &flat.control_points {
            assert!(vec3::dot(vec3::sub(*point, start), normal).abs() < 1e-11);
        }
    }
}

/// The result was a curve with all its points at one place (#4405).
#[test]
fn planarize_refuses_a_line_along_the_plane_normal() {
    let along_z = keypoint_line([1.0, 2.0, 0.0], [1.0, 2.0, 5.0]).expect("line");
    let onto = |normal| planarize_curve(&along_z, Some([0.0; 3]), Some(normal));
    let refused = onto([0.0, 0.0, 1.0]).unwrap_err();
    assert!(refused.contains("curve would collapse"), "{refused}");
    let seen_from_the_side = onto([1.0, 0.0, 0.0]).expect("the plane has the line direction");
    assert!(vec3::dist(seen_from_the_side.eval(1.0), [0.0, 2.0, 5.0]) < 1e-12);
}

#[test]
fn keypoint_join_curves_joins_line_and_arc_cleanly() {
    let arc =
        keypoint_arc_three_point([0.0, 0.0, 0.0], [3.0, 1.0, 0.0], [5.0, 5.0, 0.0]).expect("arc");
    let line = keypoint_line([-5.0, 0.0, 0.0], [0.0, 0.0, 0.0]).expect("line");
    let joined = keypoint_join_curves(&line, &arc, 1e-6).expect("join");
    assert_eq!(joined.degree, 2);
    assert!(vec3::dist(joined.eval(0.0), [-5.0, 0.0, 0.0]) < 1e-12);
    assert!(vec3::dist(joined.eval(1.0), [5.0, 5.0, 0.0]) < 1e-12);
}

#[test]
fn a_conic_round_touches_a_bent_curve() {
    let cubic = |points: [[f64; 3]; 4]| NurbsCurve3D::from_cvs(3, points.to_vec(), None);
    let line = cubic([[0.0; 3], [2.0, 0.0, 0.0], [4.0, 0.0, 0.0], [6.0, 0.0, 0.0]]);
    let bent = cubic([[0.0; 3], [0.2, 2.0, 0.0], [0.6, 4.0, 0.0], [1.4, 6.0, 0.0]]);
    let (line, bent) = (line.expect("line"), bent.expect("bent"));
    let made = conic_fillet((&line, &bent), 0.8, 2.0, true).expect("conic");
    let [start, end] = [0.0, 1.0].map(|at| made.fillet_arc.eval(at));
    assert!(vec3::dist(start, made.tangent_point_a) < 1e-9);
    assert!(vec3::dist(end, made.tangent_point_b) < 1e-9);
    let along = made.fillet_arc.unit_tangent(1.0).expect("tangent");
    let of_curve = bent.unit_tangent(made.param_b).expect("tangent");
    assert!(vec3::norm(vec3::cross(along, of_curve)) < 1e-9);
    for wrong in [0.0, 11.0, f64::NAN] {
        let refused = conic_fillet((&line, &bent), 0.8, wrong, true).unwrap_err();
        assert!(refused.contains("0.1..=10"), "{refused}");
    }
}
