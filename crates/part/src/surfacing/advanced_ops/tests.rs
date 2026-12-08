// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for M49 Step 6B-1 advanced surface tools (`advanced_ops`).

use super::*;
use crate::surfacing::{
    ClassAContinuityTolerances, ContinuityOrder, NurbsCurve3D,
    fillets_blends::{SurfaceEdgeSide, measure_surface_junction_continuity},
    keypoint_curves::keypoint_circle,
    primary_surfaces::{NurbsSurfacePatch, primitive_cylinder, primitive_plane},
};
use crate::vec3;

fn curved_panel(x_offset: f64, z_sign: f64) -> NurbsSurfacePatch {
    let mut grid = vec![vec![[0.0; 3]; 4]; 4];
    for (iu, row) in grid.iter_mut().enumerate() {
        let s = iu as f64 / 3.0;
        let x = x_offset + 4.0 * s;
        let camber_x = z_sign * 0.4 * (s - 0.5) * (s - 0.5);
        for (iv, pt) in row.iter_mut().enumerate() {
            let t = iv as f64 / 3.0;
            let y = 6.0 * t;
            let camber_y = 0.25 * (t - 0.5) * (t - 0.5);
            *pt = [x, y, camber_x + camber_y];
        }
    }
    let knots = vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0];
    NurbsSurfacePatch::new(3, 3, knots.clone(), knots, grid, None).expect("curved panel")
}

#[test]
fn set_planar_accepts_closed_planar_circle_and_rejects_non_planar() {
    let circle = keypoint_circle([1.0, 2.0, 3.0], [0.0, 0.0, 1.0], 2.5).expect("circle");
    let body = set_planar(&circle, 1e-4).expect("planar circle body");
    assert_eq!(body.faces.len(), 1);
    assert_eq!(body.faces[0].loops.len(), 1);
    assert!(!body.faces[0].loops[0].uses.is_empty());

    // Non-planar closed loop should fail.
    let warped = NurbsCurve3D::from_cvs(
        1,
        vec![
            [0.0, 0.0, 0.0],
            [2.0, 0.0, 0.0],
            [2.0, 2.0, 0.5],
            [0.0, 2.0, 0.0],
            [0.0, 0.0, 0.0],
        ],
        None,
    )
    .expect("warped");
    assert!(set_planar(&warped, 1e-3).is_err());

    // Open curve should fail.
    let open = NurbsCurve3D::line([0.0, 0.0, 0.0], [2.0, 0.0, 0.0]);
    assert!(set_planar(&open, 1e-3).is_err());
}

#[test]
fn offset_and_variable_offset_preserve_degrees_knots_and_distances() {
    let plane =
        primitive_plane([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 6.0, 4.0).expect("plane");
    let off = offset_surface(&plane, 1.75).expect("offset plane");
    assert_eq!(off.u_degree, plane.u_degree);
    assert_eq!(off.v_degree, plane.v_degree);
    assert_eq!(off.u_knots, plane.u_knots);
    assert_eq!(off.v_knots, plane.v_knots);
    for &u in &[0.0, 0.5, 1.0] {
        for &v in &[0.0, 0.5, 1.0] {
            let p0 = plane.eval(u, v);
            let p1 = off.eval(u, v);
            assert!((p1[2] - p0[2] - 1.75).abs() < 1e-11);
        }
    }

    let var = variable_offset_surface(&plane, [[0.5, 1.5], [2.5, 3.5]]).expect("var offset");
    assert!((var.eval(0.0, 0.0)[2] - 0.5).abs() < 1e-11);
    assert!((var.eval(0.0, 1.0)[2] - 1.5).abs() < 1e-11);
    assert!((var.eval(1.0, 0.0)[2] - 2.5).abs() < 1e-11);
    assert!((var.eval(1.0, 1.0)[2] - 3.5).abs() < 1e-11);
    assert!((var.eval(0.5, 0.5)[2] - 2.0).abs() < 1e-11);
}

#[test]
fn multi_surface_draft_builds_coordinated_chain() {
    let p0 =
        primitive_plane([0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 4.0, 3.0).expect("p0");
    let p1 =
        primitive_plane([4.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 4.0, 3.0).expect("p1");
    let flanges = multi_surface_draft(
        &[p0, p1],
        &[SurfaceEdgeSide::VMax, SurfaceEdgeSide::VMax],
        [0.0, 0.0, 1.0],
        8.0,
        2.5,
    )
    .expect("multi_surface_draft");
    assert_eq!(flanges.len(), 2);
    // Shared seam at x = 4.0 should match between flanges[0] (u=1) and flanges[1] (u=0).
    let gap = vec3::norm(vec3::sub(
        flanges[0].eval(1.0, 1.0),
        flanges[1].eval(0.0, 1.0),
    ));
    assert!(gap < 1e-10, "seam gap {gap:.3e}");
}

#[test]
fn bridge_fillet_achieves_g2_continuity() {
    let sa = curved_panel(-6.0, 1.0);
    let sb = curved_panel(2.0, -1.0);
    let bridge = bridge_fillet(
        &sa,
        SurfaceEdgeSide::UMax,
        &sb,
        SurfaceEdgeSide::UMin,
        ContinuityOrder::G2Curvature,
        ContinuityOrder::G2Curvature,
        1.0,
        1.0,
    )
    .expect("bridge");
    let tol = ClassAContinuityTolerances::default();
    let j_a = measure_surface_junction_continuity(
        &sa,
        SurfaceEdgeSide::UMax,
        &bridge,
        SurfaceEdgeSide::VMin,
        false,
        10,
    )
    .expect("j_a");
    let j_b = measure_surface_junction_continuity(
        &sb,
        SurfaceEdgeSide::UMin,
        &bridge,
        SurfaceEdgeSide::VMax,
        false,
        10,
    )
    .expect("j_b");
    assert!(
        j_a.satisfies(ContinuityOrder::G2Curvature, tol),
        "j_a={j_a:?}"
    );
    assert!(
        j_b.satisfies(ContinuityOrder::G2Curvature, tol),
        "j_b={j_b:?}"
    );
}

#[test]
fn ball_corner_lies_on_exact_sphere_for_orthogonal_fillets() {
    let r = 2.0;
    let fa = primitive_cylinder([0.0, 0.0, 0.0], [0.0, 0.0, 1.0], r, 4.0).expect("fa");
    let fb = primitive_cylinder([0.0, 0.0, 0.0], [1.0, 0.0, 0.0], r, 4.0).expect("fb");
    let fc = primitive_cylinder([0.0, 0.0, 0.0], [0.0, 1.0, 0.0], r, 4.0).expect("fc");
    // Build 3 quarter-cylinder fillet patches meeting at (r,0,0), (0,r,0), (0,0,r).
    let _ = (fa, fb, fc);
    let make_fillet = |u0: [f64; 3], u1: [f64; 3], axis: [f64; 3]| {
        let w = std::f64::consts::FRAC_1_SQRT_2;
        let mid = vec3::add(u0, u1);
        let shift = vec3::scale(axis, 3.0);
        let grid = vec![
            vec![vec3::scale(u0, r), vec3::add(vec3::scale(u0, r), shift)],
            vec![vec3::scale(mid, r), vec3::add(vec3::scale(mid, r), shift)],
            vec![vec3::scale(u1, r), vec3::add(vec3::scale(u1, r), shift)],
        ];
        let weights = vec![vec![1.0, 1.0], vec![w, w], vec![1.0, 1.0]];
        NurbsSurfacePatch::new(
            2,
            1,
            vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
            vec![0.0, 0.0, 1.0, 1.0],
            grid,
            Some(weights),
        )
        .expect("fillet")
    };
    let f_xy = make_fillet([1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, -1.0]);
    let f_yz = make_fillet([0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [-1.0, 0.0, 0.0]);
    let f_zx = make_fillet([0.0, 0.0, 1.0], [1.0, 0.0, 0.0], [0.0, -1.0, 0.0]);

    let corner = ball_corner(&f_xy, &f_yz, &f_zx, [0.0, 0.0, 0.0], r).expect("ball_corner");
    for iu in 0..=8 {
        let u = iu as f64 / 8.0;
        for iv in 0..=8 {
            let v = iv as f64 / 8.0;
            let p = corner.eval(u, v);
            let dist = vec3::norm(p);
            assert!(
                (dist - r).abs() < 1e-11,
                "ball corner radial err at ({u},{v}): {dist} != {r}"
            );
        }
    }
}

#[test]
fn planarize_hull_flattens_wobble_and_preserves_endpoints() {
    let mut patch = curved_panel(0.0, 1.0);
    // Inject out-of-plane wobble into interior CVs of row 1.
    patch.cv_grid[1][1][0] += 0.35;
    patch.cv_grid[1][2][0] -= 0.25;
    let flat = planarize_hull(&patch, true).expect("planarize_hull");

    for iu in 0..patch.poles_u() {
        assert_eq!(flat.cv_grid[iu][0], patch.cv_grid[iu][0]);
        assert_eq!(
            flat.cv_grid[iu][patch.poles_v() - 1],
            patch.cv_grid[iu][patch.poles_v() - 1]
        );
        // Verify all 4 CVs in each row are coplanar (volume of tetrahedron == 0).
        let p0 = flat.cv_grid[iu][0];
        let a = vec3::sub(flat.cv_grid[iu][1], p0);
        let b = vec3::sub(flat.cv_grid[iu][2], p0);
        let c = vec3::sub(flat.cv_grid[iu][3], p0);
        let vol = vec3::dot(vec3::cross(a, b), c).abs();
        assert!(vol < 1e-12, "row {iu} not coplanar: det={vol:.3e}");
    }
}

#[test]
fn nurbs_to_bezier_patches_matches_multi_span_geometry_to_1e11() {
    // 2x2 span bicubic multi-span patch (5x5 CVs, interior knot 0.5 in U and V).
    let mut grid = vec![vec![[0.0; 3]; 5]; 5];
    for (iu, row) in grid.iter_mut().enumerate() {
        for (iv, pt) in row.iter_mut().enumerate() {
            let x = iu as f64 * 1.5;
            let y = iv as f64 * 1.2;
            let z = 0.3 * (x * 0.7).sin() + 0.25 * (y * 0.9).cos();
            *pt = [x, y, z];
        }
    }
    let knots = vec![0.0, 0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0, 1.0];
    let patch = NurbsSurfacePatch::new(3, 3, knots.clone(), knots, grid, None).expect("multi-span");
    let beziers = nurbs_to_bezier_patches(&patch).expect("bezier patches");
    assert_eq!(beziers.len(), 4);

    let mut max_err = 0.0_f64;
    for bez in &beziers {
        assert_eq!(bez.poles_u(), patch.u_degree + 1);
        assert_eq!(bez.poles_v(), patch.v_degree + 1);
        let (u0, u1) = bez.u_domain();
        let (v0, v1) = bez.v_domain();
        for iu in 0..=6 {
            let u = u0 + (u1 - u0) * (iu as f64 / 6.0);
            for iv in 0..=6 {
                let v = v0 + (v1 - v0) * (iv as f64 / 6.0);
                let err = vec3::norm(vec3::sub(bez.eval(u, v), patch.eval(u, v)));
                max_err = max_err.max(err);
            }
        }
    }
    assert!(max_err < 1e-11, "max bezier mismatch {max_err:.3e}");
}
