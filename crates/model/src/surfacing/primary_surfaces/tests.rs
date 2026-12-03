// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for M49 P1 primary Class-A NURBS surface builders (#4251).

use super::*;
use std::f64::consts::{FRAC_PI_2, PI, TAU};

fn approx_pt(a: [f64; 3], b: [f64; 3], tol: f64, label: &str) {
    let d = vec_dist(a, b);
    assert!(
        d <= tol,
        "{label}: expected {b:?}, got {a:?} (distance {d:.3e} > tol {tol:.3e})"
    );
}

#[test]
fn patch_eval_derivatives_and_normal_match_finite_differences() {
    let patch = primitive_sphere([1.0, -2.0, 0.5], 3.0).expect("sphere");
    let eps = 1e-6;
    for &u in &[0.12, 0.37, 0.63, 0.88] {
        for &v in &[0.2, 0.45, 0.75] {
            let p = patch.eval(u, v);
            let r = vec_dist(p, [1.0, -2.0, 0.5]);
            assert!((r - 3.0).abs() < 1e-10, "point ({u},{v}) radius {r} != 3.0");

            let du_ana = patch.du(u, v);
            let du_fd = vec_scale(
                vec_sub(patch.eval(u + eps, v), patch.eval(u - eps, v)),
                0.5 / eps,
            );
            approx_pt(du_ana, du_fd, 1e-5, "du vs fd");

            let dv_ana = patch.dv(u, v);
            let dv_fd = vec_scale(
                vec_sub(patch.eval(u, v + eps), patch.eval(u, v - eps)),
                0.5 / eps,
            );
            approx_pt(dv_ana, dv_fd, 1e-5, "dv vs fd");

            let n = patch.normal(u, v).expect("non-degenerate sphere normal");
            let radial = vec_normalize(vec_sub(p, [1.0, -2.0, 0.5])).expect("radial");
            assert!(
                vec_dot(n, radial).abs() > 1.0 - 1e-9,
                "normal {n:?} should align with radial {radial:?}"
            );
        }
    }
    let body = patch.to_brep_body_model();
    assert!(!body.solid);
    assert_eq!(body.faces.len(), 1);
    assert_eq!(body.faces[0].surface.kind, "bspline");
    let bs = body.faces[0].surface.bspline.as_ref().expect("bspline");
    assert_eq!(bs.poles_u, 9);
    assert_eq!(bs.poles_v, 5);
    assert_eq!(bs.poles.len(), 45);
    assert_eq!(bs.weights.as_ref().map(Vec::len), Some(45));
}

#[test]
fn skin_surface_two_section_ruled_and_multi_section_exact_interpolation() {
    // 2 sections with different degrees (linear + quadratic) -> auto-compatible ruled surface.
    let s0 = NurbsCurve3d::line([0.0, 0.0, 0.0], [10.0, 0.0, 0.0]);
    let s1 = NurbsCurve3d::from_bezier(vec![[0.0, 5.0, 0.0], [5.0, 5.0, 2.0], [10.0, 5.0, 0.0]])
        .expect("quad");
    let ruled = skin_surface(&[s0.clone(), s1.clone()]).expect("ruled skin");
    assert_eq!(ruled.v_degree, 1);
    assert_eq!(ruled.u_degree, 2);
    for &u in &[0.0, 0.25, 0.5, 0.75, 1.0] {
        approx_pt(ruled.eval(u, 0.0), s0.eval(u), 1e-10, "ruled v=0");
        approx_pt(ruled.eval(u, 1.0), s1.eval(u), 1e-10, "ruled v=1");
        let mid_expected = vec_scale(vec_add(s0.eval(u), s1.eval(u)), 0.5);
        approx_pt(ruled.eval(u, 0.5), mid_expected, 1e-10, "ruled v=0.5");
    }

    // 4 sections -> cubic clamped skinning interpolating all 4 sections.
    let sections: Vec<NurbsCurve3d> = (0..4)
        .map(|k| {
            let y = (k as f64) * 3.0;
            let crown = if k == 1 || k == 2 { 1.5 } else { 0.0 };
            NurbsCurve3d::from_bezier(vec![
                [0.0, y, 0.0],
                [3.333, y, crown],
                [6.667, y, crown],
                [10.0, y, 0.0],
            ])
            .expect("cubic section")
        })
        .collect();
    let loft = skin_surface(&sections).expect("4-section skin");
    assert_eq!(loft.u_degree, 3);
    assert_eq!(loft.v_degree, 3);
    for &u in &[0.0, 0.3, 0.5, 0.8, 1.0] {
        approx_pt(loft.eval(u, 0.0), sections[0].eval(u), 1e-9, "loft s0");
        approx_pt(loft.eval(u, 1.0), sections[3].eval(u), 1e-9, "loft s3");
    }
    // Single section must error.
    assert!(skin_surface(&sections[..1]).is_err());
}

#[test]
fn square_coons_patch_interpolates_boundaries_and_rejects_open_corners() {
    let c0 = NurbsCurve3d::from_bezier(vec![
        [0.0, 0.0, 0.0],
        [3.333, 0.0, 0.6],
        [6.667, 0.0, 0.6],
        [10.0, 0.0, 0.0],
    ])
    .expect("c0");
    let c1 = NurbsCurve3d::from_bezier(vec![
        [0.0, 10.0, 0.0],
        [3.333, 10.0, 0.4],
        [6.667, 10.0, 0.4],
        [10.0, 10.0, 0.0],
    ])
    .expect("c1");
    let d0 = NurbsCurve3d::from_bezier(vec![[0.0, 0.0, 0.0], [0.0, 5.0, 1.2], [0.0, 10.0, 0.0]])
        .expect("d0");
    let d1 = NurbsCurve3d::from_bezier(vec![[10.0, 0.0, 0.0], [10.0, 5.0, 0.8], [10.0, 10.0, 0.0]])
        .expect("d1");

    let coons = square_coons_patch(&c0, &c1, &d0, &d1).expect("valid coons");
    for &t in &[0.0, 0.2, 0.5, 0.8, 1.0] {
        approx_pt(coons.eval(t, 0.0), c0.eval(t), 1e-10, "coons v=0");
        approx_pt(coons.eval(t, 1.0), c1.eval(t), 1e-10, "coons v=1");
        approx_pt(coons.eval(0.0, t), d0.eval(t), 1e-10, "coons u=0");
        approx_pt(coons.eval(1.0, t), d1.eval(t), 1e-10, "coons u=1");
    }

    // Open corner by 1e-3 (> 1e-6) must fail with CornerMismatch.
    let bad_d1 =
        NurbsCurve3d::from_bezier(vec![[10.0, 0.0, 1e-3], [10.0, 5.0, 0.8], [10.0, 10.0, 0.0]])
            .expect("bad_d1");
    let err = square_coons_patch(&c0, &c1, &d0, &bad_d1).expect_err("open corner must error");
    assert!(
        matches!(err, PrimarySurfaceError::CornerMismatch { .. }),
        "expected CornerMismatch, got {err:?}"
    );
}

#[test]
fn rail_surface_monorail_and_birail_track_rails_and_scale_profile() {
    let profile =
        NurbsCurve3d::from_bezier(vec![[0.0, 0.0, 0.0], [2.0, 0.0, 1.0], [4.0, 0.0, 0.0]])
            .expect("profile");
    let rail1 = NurbsCurve3d::from_bezier(vec![[0.0, 0.0, 0.0], [0.0, 5.0, 1.0], [0.0, 10.0, 0.0]])
        .expect("rail1");

    let mono = rail_surface(&profile, &rail1, None).expect("monorail");
    for &u in &[0.0, 0.5, 1.0] {
        approx_pt(mono.eval(u, 0.0), profile.eval(u), 1e-9, "mono v=0");
    }
    approx_pt(mono.eval(0.0, 1.0), rail1.eval(1.0), 1e-9, "mono rail1 end");

    // Birail: rail2 widens from x=4 at y=0 to x=8 at y=10 -> profile scales 2x at v=1.
    let rail2 = NurbsCurve3d::line([4.0, 0.0, 0.0], [8.0, 10.0, 0.0]);
    let bi = rail_surface(&profile, &rail1, Some(&rail2)).expect("birail");
    approx_pt(bi.eval(0.0, 0.0), rail1.eval(0.0), 1e-9, "bi r1 start");
    approx_pt(bi.eval(1.0, 0.0), rail2.eval(0.0), 1e-9, "bi r2 start");
    approx_pt(bi.eval(0.0, 1.0), rail1.eval(1.0), 1e-9, "bi r1 end");
    approx_pt(bi.eval(1.0, 1.0), rail2.eval(1.0), 1e-9, "bi r2 end");
    // Mid-profile at v=1 should have z-crown scaled by 2x (from 0.5 to 1.0).
    let apex0 = profile.eval(0.5)[2];
    let apex1 = bi.eval(0.5, 1.0)[2];
    assert!(
        (apex1 - 2.0 * apex0).abs() < 1e-4,
        "expected birail crown to scale 2x ({}), got {apex1}",
        2.0 * apex0
    );
}

#[test]
fn revolve_and_primitives_have_exact_analytic_geometry() {
    let plane = primitive_plane([1.0, 2.0, 3.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 6.0, 4.0)
        .expect("plane");
    approx_pt(plane.eval(0.0, 0.0), [1.0, 2.0, 3.0], 1e-12, "plane (0,0)");
    approx_pt(plane.eval(1.0, 1.0), [7.0, 6.0, 3.0], 1e-12, "plane (1,1)");
    approx_pt(
        plane.normal(0.5, 0.5).expect("n"),
        [0.0, 0.0, 1.0],
        1e-12,
        "plane normal",
    );

    let cyl = primitive_cylinder([0.0, 0.0, 0.0], [0.0, 0.0, 1.0], 2.5, 8.0).expect("cyl");
    for &u in &[0.0, 0.125, 0.25, 0.5, 0.75, 1.0] {
        for &v in &[0.0, 0.5, 1.0] {
            let p = cyl.eval(u, v);
            let r = (p[0] * p[0] + p[1] * p[1]).sqrt();
            assert!((r - 2.5).abs() < 1e-10, "cyl radius at ({u},{v}) = {r}");
            assert!(
                (p[2] - 8.0 * v).abs() < 1e-10,
                "cyl z at ({u},{v}) = {}",
                p[2]
            );
        }
    }

    // Partial revolve (90 deg) and half revolve (180 deg).
    let line = NurbsCurve3d::line([3.0, 0.0, 0.0], [3.0, 0.0, 5.0]);
    let q90 = revolve_nurbs_surface(&line, [0.0; 3], [0.0, 0.0, 1.0], FRAC_PI_2).expect("90deg");
    approx_pt(q90.eval(0.0, 0.0), [3.0, 0.0, 0.0], 1e-10, "q90 u=0");
    approx_pt(q90.eval(1.0, 0.0), [0.0, 3.0, 0.0], 1e-10, "q90 u=1");

    let q180 = revolve_nurbs_surface(&line, [0.0; 3], [0.0, 0.0, 1.0], PI).expect("180deg");
    approx_pt(q180.eval(0.5, 1.0), [0.0, 3.0, 5.0], 1e-10, "q180 mid");
    approx_pt(q180.eval(1.0, 1.0), [-3.0, 0.0, 5.0], 1e-10, "q180 end");

    // Reject invalid revolve angle.
    assert!(revolve_nurbs_surface(&line, [0.0; 3], [0.0, 0.0, 1.0], 0.0).is_err());
    assert!(revolve_nurbs_surface(&line, [0.0; 3], [0.0, 0.0, 1.0], TAU + 1.0).is_err());
}
