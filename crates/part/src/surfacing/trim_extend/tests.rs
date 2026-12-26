// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for M49 P2 surface COS projection/intersection, trim/untrim, extend, and
//! orientation/shell normal unification (#4253).

use super::{
    ExtendMode, TrimKeepRegion, extend_surface_edge, project_curve_onto_surface,
    reverse_surface_orientation, surface_plane_intersection_cos, trim_convert_uv_region,
    trim_surface_by_3d_curve, trim_surface_by_plane, trim_surface_with_uv_loop,
    unify_shell_normals, untrim_surface,
};
use crate::surfacing::curves::NurbsCurve3D;
use crate::surfacing::primary_surfaces::{NurbsSurfacePatch, primitive_plane, primitive_sphere};
use crate::surfacing::symmetry::SurfaceBoundaryEdge;
use crate::vec3;

fn curved_crown_patch(x_offset: f64) -> NurbsSurfacePatch {
    let mut grid = vec![vec![[0.0; 3]; 4]; 4];
    for (iu, row) in grid.iter_mut().enumerate() {
        let x = x_offset + (iu as f64) * (10.0 / 3.0);
        for (iv, pt) in row.iter_mut().enumerate() {
            let y = (iv as f64) * (10.0 / 3.0);
            let z = if (iu == 1 || iu == 2) && (iv == 1 || iv == 2) {
                1.5
            } else if iu == 1 || iu == 2 || iv == 1 || iv == 2 {
                0.5
            } else {
                0.0
            };
            *pt = [x, y, z];
        }
    }
    let knots = vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0];
    NurbsSurfacePatch::new(3, 3, knots.clone(), knots, grid, None).expect("curved crown")
}

#[test]
fn project_curve_normal_and_vector_produce_verified_cos() {
    let patch = curved_crown_patch(0.0);
    let curve = NurbsCurve3D::from_cvs(
        3,
        vec![
            [1.0, 1.0, 5.0],
            [4.0, 3.0, 5.5],
            [6.0, 7.0, 5.2],
            [9.0, 9.0, 5.0],
        ],
        None,
    )
    .expect("3d curve");

    // Normal projection
    let cos_normal = project_curve_onto_surface(&curve, &patch, None).expect("normal COS");
    assert!(
        cos_normal.max_3d_residual < 1e-5,
        "normal COS residual too high: {}",
        cos_normal.max_3d_residual
    );
    let pcurve = cos_normal.to_bspline_curve2d_model();
    assert_eq!(pcurve.poles.len(), cos_normal.control_points.len());

    // Vector (ray) projection along -Z
    let cos_ray =
        project_curve_onto_surface(&curve, &patch, Some([0.0, 0.0, -1.0])).expect("ray COS");
    assert!(
        cos_ray.max_3d_residual < 1e-5,
        "ray COS residual too high: {}",
        cos_ray.max_3d_residual
    );
    let (t0, t1) = cos_ray.domain();
    for i in 0..=8 {
        let a = i as f64 / 8.0;
        let [u, v] = cos_ray.eval(t0 + a * (t1 - t0));
        let p = patch.eval(u, v);
        let q = curve.eval(a);
        assert!(
            (p[0] - q[0]).hypot(p[1] - q[1]) < 1e-5,
            "ray projection XY mismatch at a={a}: p={p:?}, q={q:?}"
        );
    }

    let body = cos_ray.to_brep_body_with_patch(&patch);
    assert_eq!(body.faces[0].curves_on_surface.len(), 1);
}

/// A line through a sphere meets it two times at the same distance from the line. On Windows,
/// rounding put the curve on the far side.
#[test]
fn a_projection_takes_the_side_nearest_to_the_curve() {
    let sphere = primitive_sphere([0.0; 3], 5.0).expect("sphere");
    for (height, along) in [(8.0, 1.0), (8.0, -1.0), (-8.0, 1.0), (-8.0, -1.0)] {
        let ends = vec![[1.0, 1.0, height], [2.0, 3.0, height]];
        let curve = NurbsCurve3D::from_cvs(1, ends, None).expect("line");
        let cos = project_curve_onto_surface(&curve, &sphere, Some([0.0, 0.0, along])).unwrap();
        for step in 0..=8 {
            let [u, v] = cos.eval(f64::from(step) / 8.0);
            let point = sphere.eval(u, v);
            assert!(point[2] * height > 0.0, "{point:?} for z = {height}");
        }
    }
}

#[test]
fn surface_plane_intersection_traces_clean_uv_contour() {
    let patch = curved_crown_patch(0.0);
    // Horizontal plane at z = 0.5 cuts cleanly through the crown dome.
    let cos = surface_plane_intersection_cos(&patch, [0.0, 0.0, 0.5], [0.0, 0.0, 1.0])
        .expect("plane intersection");
    assert!(
        cos.max_3d_residual < 1e-5,
        "plane intersection residual too high: {}",
        cos.max_3d_residual
    );
    let (t0, t1) = cos.domain();
    for i in 0..=16 {
        let t = t0 + (i as f64 / 16.0) * (t1 - t0);
        let [u, v] = cos.eval(t);
        let pt = patch.eval(u, v);
        assert!(
            (pt[2] - 0.5).abs() < 1e-5,
            "intersection point z={} != 0.5 at ({u}, {v})",
            pt[2]
        );
    }
}

#[test]
fn trim_and_untrim_build_valid_adr0044_loops_for_all_modes() {
    let plane =
        primitive_plane([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 10.0, 4.0).expect("plane");
    // Pass CW order intentionally to verify automatic orientation normalization.
    let uv_cw = [[0.2, 0.2], [0.2, 0.8], [0.8, 0.8], [0.8, 0.2]];

    let inside =
        trim_surface_with_uv_loop(&plane, &uv_cw, TrimKeepRegion::KeepInside).expect("keep inside");
    assert_eq!(inside.faces.len(), 1);
    assert_eq!(inside.faces[0].loops.len(), 1);
    assert_eq!(inside.faces[0].loops[0].uses.len(), 4);

    let outside = trim_surface_with_uv_loop(&plane, &uv_cw, TrimKeepRegion::KeepOutside)
        .expect("keep outside");
    assert_eq!(outside.faces.len(), 1);
    assert_eq!(outside.faces[0].loops.len(), 2);

    let divided =
        trim_surface_with_uv_loop(&plane, &uv_cw, TrimKeepRegion::Divide).expect("divide");
    assert_eq!(divided.faces.len(), 2);
    assert_eq!(divided.faces[0].loops.len(), 1);
    assert_eq!(divided.faces[1].loops.len(), 2);

    let restored = untrim_surface(&inside, 0).expect("untrim");
    assert!(restored.faces[0].loops.is_empty());
    assert_eq!(restored.faces[0].surface, inside.faces[0].surface);
}

#[test]
fn extend_surface_edge_preserves_continuity_and_exact_distance() {
    let plane =
        primitive_plane([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 10.0, 4.0).expect("plane");

    for mode in [
        ExtendMode::Linear,
        ExtendMode::Extrapolate,
        ExtendMode::Merge,
    ] {
        let ext =
            extend_surface_edge(&plane, SurfaceBoundaryEdge::UMax, 3.0, mode).expect("extend UMax");
        let (u0, u1) = ext.u_domain();
        let p_start = ext.eval(u0, 0.5);
        let p_end = ext.eval(u1, 0.5);
        assert!(
            (p_start[0] - 0.0).abs() < 1e-9,
            "{mode:?}: start x changed to {}",
            p_start[0]
        );
        assert!(
            (p_end[0] - 13.0).abs() < 1e-6,
            "{mode:?}: extended x={} != 13.0",
            p_end[0]
        );
        if mode == ExtendMode::Merge {
            assert_eq!(ext.poles_u(), plane.poles_u());
        }
    }

    // Verify all 4 edges on a curved bicubic patch preserve boundary position & tangent.
    let crown = curved_crown_patch(0.0);
    for edge in [
        SurfaceBoundaryEdge::UMin,
        SurfaceBoundaryEdge::UMax,
        SurfaceBoundaryEdge::VMin,
        SurfaceBoundaryEdge::VMax,
    ] {
        let ext =
            extend_surface_edge(&crown, edge, 2.5, ExtendMode::Extrapolate).expect("extend curved");
        let p_orig = crown.eval(0.5, 0.5);
        let p_ext = ext.eval(0.5, 0.5);
        assert!(
            vec3::norm(vec3::sub(p_orig, p_ext)) < 1e-8,
            "curved {edge:?}: interior geometry altered"
        );
    }
}

#[test]
fn reverse_and_unify_shell_normals_align_multi_patch_shell() {
    let p0 = curved_crown_patch(0.0);
    let p1_raw = curved_crown_patch(10.0);
    let p2 = curved_crown_patch(20.0);

    // Flip p1 so it opposes p0 and p2.
    let p1_flipped = reverse_surface_orientation(&p1_raw).expect("reverse p1");
    let n_orig = p1_raw.normal(0.5, 0.5).expect("orig normal");
    let n_rev = p1_flipped.normal(0.5, 0.5).expect("rev normal");
    assert!(
        vec3::dot(n_orig, n_rev) < -0.999999,
        "reversed normal should oppose original: {n_orig:?} vs {n_rev:?}"
    );
    // Geometry must be undistorted at center.
    let c_orig = p1_raw.eval(0.5, 0.5);
    let c_rev = p1_flipped.eval(0.5, 0.5);
    assert!(vec3::norm(vec3::sub(c_orig, c_rev)) < 1e-12);

    let unified = unify_shell_normals(&[p0, p1_flipped, p2], 1e-4).expect("unify shell");
    assert_eq!(unified.shared_edge_count, 2);
    assert_eq!(unified.flipped, vec![false, true, false]);
    for (idx, patch) in unified.patches.iter().enumerate() {
        let n = patch.normal(0.5, 0.5).expect("normal");
        assert!(
            n[2] > 0.9,
            "unified patch[{idx}] normal should point +Z, got {n:?}"
        );
    }
}

#[test]
fn trim_by_3d_curve_open_and_closed_builds_valid_loops() {
    let plane =
        primitive_plane([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 10.0, 4.0).expect("plane");

    // Open 3D line elevated at z = 3.0 spanning x = 4.0 across y in [0, 4].
    let open_curve = NurbsCurve3D::line([4.0, 0.0, 3.0], [4.0, 4.0, 3.0]);
    let kept = trim_surface_by_3d_curve(
        &plane,
        &open_curve,
        Some([0.0, 0.0, -1.0]),
        TrimKeepRegion::KeepInside,
    )
    .expect("open KeepInside");
    assert_eq!(kept.faces.len(), 1);
    assert_eq!(kept.faces[0].loops.len(), 1);

    let divided = trim_surface_by_3d_curve(
        &plane,
        &open_curve,
        Some([0.0, 0.0, -1.0]),
        TrimKeepRegion::Divide,
    )
    .expect("open Divide");
    assert_eq!(divided.faces.len(), 2);

    // Closed 3D circle elevated at z = 2.0 above the center (5, 2) with radius 1.0.
    let circle = crate::surfacing::keypoint_circle([5.0, 2.0, 2.0], [0.0, 0.0, 1.0], 1.0)
        .expect("3D circle");
    let hole = trim_surface_by_3d_curve(
        &plane,
        &circle,
        Some([0.0, 0.0, -1.0]),
        TrimKeepRegion::KeepOutside,
    )
    .expect("closed KeepOutside");
    assert_eq!(hole.faces.len(), 1);
    assert_eq!(hole.faces[0].loops.len(), 2);
}

#[test]
fn trim_by_plane_open_and_closed_contours_produce_trimmed_bodies() {
    let plane =
        primitive_plane([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 10.0, 4.0).expect("plane");
    let split_open = trim_surface_by_plane(
        &plane,
        [4.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        TrimKeepRegion::Divide,
    )
    .expect("plane split open");
    assert_eq!(split_open.faces.len(), 2);

    let crown = curved_crown_patch(0.0);
    let dome_cap = trim_surface_by_plane(
        &crown,
        [0.0, 0.0, 0.5],
        [0.0, 0.0, 1.0],
        TrimKeepRegion::KeepInside,
    )
    .expect("plane trim crown cap");
    assert_eq!(dome_cap.faces.len(), 1);
    assert_eq!(dome_cap.faces[0].loops.len(), 1);
}

#[test]
fn trim_convert_uv_region_matches_original_patch_to_machine_precision() {
    let crown = curved_crown_patch(0.0);
    let (u0, u1, v0, v1) = (0.2, 0.85, 0.15, 0.75);
    let sub = trim_convert_uv_region(&crown, u0, u1, v0, v1).expect("trim convert crown");
    assert_eq!(sub.u_domain(), (0.0, 1.0));
    assert_eq!(sub.v_domain(), (0.0, 1.0));

    let mut max_err = 0.0f64;
    for iu in 0..=10 {
        let s = iu as f64 / 10.0;
        let u = u0 + s * (u1 - u0);
        for iv in 0..=10 {
            let t = iv as f64 / 10.0;
            let v = v0 + t * (v1 - v0);
            let err = vec3::norm(vec3::sub(sub.eval(s, t), crown.eval(u, v)));
            max_err = max_err.max(err);
        }
    }
    assert!(
        max_err < 1e-12,
        "trim_convert polynomial max error {max_err:.3e} >= 1e-12"
    );

    // Also verify a rational NURBS surface (primitive cylinder).
    let cyl =
        crate::surfacing::primary_surfaces::primitive_cylinder([0.0; 3], [0.0, 0.0, 1.0], 3.0, 8.0)
            .expect("cylinder");
    let sub_cyl = trim_convert_uv_region(&cyl, 0.1, 0.6, 0.25, 0.9).expect("trim convert cyl");
    let mut max_rat_err = 0.0f64;
    for iu in 0..=10 {
        let s = iu as f64 / 10.0;
        let u = 0.1 + s * 0.5;
        for iv in 0..=10 {
            let t = iv as f64 / 10.0;
            let v = 0.25 + t * 0.65;
            let err = vec3::norm(vec3::sub(sub_cyl.eval(s, t), cyl.eval(u, v)));
            max_rat_err = max_rat_err.max(err);
        }
    }
    assert!(
        max_rat_err < 1e-12,
        "trim_convert rational max error {max_rat_err:.3e} >= 1e-12"
    );

    assert!(trim_convert_uv_region(&crown, 0.8, 0.2, 0.0, 1.0).is_err());
    assert!(trim_convert_uv_region(&crown, -0.1, 0.5, 0.0, 1.0).is_err());
}

#[test]
fn plane_trim_keep_inside_keeps_negative_side_and_keep_outside_keeps_positive_side() {
    let plane =
        primitive_plane([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 10.0, 4.0).expect("plane");
    let origin = [4.0, 0.0, 0.0];
    let normal = [1.0, 0.0, 0.0];

    let inside = trim_surface_by_plane(&plane, origin, normal, TrimKeepRegion::KeepInside)
        .expect("keepInside");
    let outside = trim_surface_by_plane(&plane, origin, normal, TrimKeepRegion::KeepOutside)
        .expect("keepOutside");

    let eval_signed_dists =
        |body: &crate::feature::non_parametric_base::BrepBodyModel| -> Vec<f64> {
            body.faces[0].loops[0]
                .uses
                .iter()
                .map(|u| {
                    let p0 = &u.pcurve.as_ref().expect("pcurve").poles[0];
                    let pt = plane.eval(p0.x, p0.y);
                    vec3::dot(vec3::sub(pt, origin), normal)
                })
                .collect()
        };

    let in_dists = eval_signed_dists(&inside);
    assert!(
        in_dists.iter().all(|&d| d <= 1e-4) && in_dists.iter().any(|&d| d < -1.0),
        "CAR-04: KeepInside must keep dot(p - origin, normal) <= 0, got {in_dists:?}"
    );
    let out_dists = eval_signed_dists(&outside);
    assert!(
        out_dists.iter().all(|&d| d >= -1e-4) && out_dists.iter().any(|&d| d > 1.0),
        "CAR-04: KeepOutside must keep dot(p - origin, normal) >= 0, got {out_dists:?}"
    );
}
