// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for M49 P1 primary Class-A NURBS surface builders (#4251).

use super::*;
use crate::surfacing::NurbsCurve3D;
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
    let s0 = NurbsCurve3D::line([0.0, 0.0, 0.0], [10.0, 0.0, 0.0]);
    let s1 = NurbsCurve3D::from_bezier(vec![[0.0, 5.0, 0.0], [5.0, 5.0, 2.0], [10.0, 5.0, 0.0]])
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
    let sections: Vec<NurbsCurve3D> = (0..4)
        .map(|k| {
            let y = (k as f64) * 3.0;
            let crown = if k == 1 || k == 2 { 1.5 } else { 0.0 };
            NurbsCurve3D::from_bezier(vec![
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
    let c0 = NurbsCurve3D::from_bezier(vec![
        [0.0, 0.0, 0.0],
        [3.333, 0.0, 0.6],
        [6.667, 0.0, 0.6],
        [10.0, 0.0, 0.0],
    ])
    .expect("c0");
    let c1 = NurbsCurve3D::from_bezier(vec![
        [0.0, 10.0, 0.0],
        [3.333, 10.0, 0.4],
        [6.667, 10.0, 0.4],
        [10.0, 10.0, 0.0],
    ])
    .expect("c1");
    let d0 = NurbsCurve3D::from_bezier(vec![[0.0, 0.0, 0.0], [0.0, 5.0, 1.2], [0.0, 10.0, 0.0]])
        .expect("d0");
    let d1 = NurbsCurve3D::from_bezier(vec![[10.0, 0.0, 0.0], [10.0, 5.0, 0.8], [10.0, 10.0, 0.0]])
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
        NurbsCurve3D::from_bezier(vec![[10.0, 0.0, 1e-3], [10.0, 5.0, 0.8], [10.0, 10.0, 0.0]])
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
        NurbsCurve3D::from_bezier(vec![[0.0, 0.0, 0.0], [2.0, 0.0, 1.0], [4.0, 0.0, 0.0]])
            .expect("profile");
    let rail1 = NurbsCurve3D::from_bezier(vec![[0.0, 0.0, 0.0], [0.0, 5.0, 1.0], [0.0, 10.0, 0.0]])
        .expect("rail1");

    let mono = rail_surface(&profile, &rail1, None).expect("monorail");
    for &u in &[0.0, 0.5, 1.0] {
        approx_pt(mono.eval(u, 0.0), profile.eval(u), 1e-9, "mono v=0");
    }
    approx_pt(mono.eval(0.0, 1.0), rail1.eval(1.0), 1e-9, "mono rail1 end");

    // Birail: rail2 widens from x=4 at y=0 to x=8 at y=10 -> profile scales 2x at v=1.
    let rail2 = NurbsCurve3D::line([4.0, 0.0, 0.0], [8.0, 10.0, 0.0]);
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
    let line = NurbsCurve3D::line([3.0, 0.0, 0.0], [3.0, 0.0, 5.0]);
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

#[test]
fn brep_body_and_bspline_surface_model_round_trip_preserves_exact_patch() {
    // 1. Rational patch (sphere) preserves exact CVs, weights, knots, and degrees.
    let sphere = primitive_sphere([1.5, -2.0, 0.25], 3.5).expect("sphere");
    let sphere_bs = sphere.to_bspline_surface_model();
    let from_bs = NurbsSurfacePatch::from_bspline_surface_model(&sphere_bs).expect("from bs");
    assert_eq!(from_bs, sphere);

    let sphere_body = sphere.to_brep_body_model();
    let from_body =
        NurbsSurfacePatch::from_brep_body_first_surface(&sphere_body).expect("from body");
    assert_eq!(from_body, sphere);

    // 2. Non-rational patch (skin) preserves exact CVs, None weights, knots, and degrees.
    let s0 = NurbsCurve3D::line([0.0, 0.0, 0.0], [10.0, 0.0, 0.0]);
    let s1 = NurbsCurve3D::from_bezier(vec![[0.0, 5.0, 0.0], [5.0, 5.0, 2.0], [10.0, 5.0, 0.0]])
        .expect("s1");
    let skin = skin_surface(&[s0, s1]).expect("skin");
    let skin_body = skin.to_brep_body_model();
    let skin_rt = NurbsSurfacePatch::from_brep_body_first_surface(&skin_body).expect("skin rt");
    assert_eq!(skin_rt, skin);

    // 3. Error cases: empty body and mismatched pole count.
    let empty_body = crate::feature::non_parametric_base::BrepBodyModel::default();
    assert!(NurbsSurfacePatch::from_brep_body_first_surface(&empty_body).is_err());

    let mut bad_bs = sphere_bs;
    bad_bs.poles.pop();
    assert!(NurbsSurfacePatch::from_bspline_surface_model(&bad_bs).is_err());
}

#[test]
fn unified_nurbs_curve_and_surface_chaining_works_without_conversion_glue() {
    use crate::surfacing::{
        BlendCurveSpec, BlendEndpointState, ClassAContinuityTolerances, ContinuityOrder,
        SurfaceBoundaryEdge,
        align_rebuild::{align_surface_edge, measure_surface_edge_continuity},
        build_blend_curve, keypoint_arc_three_point, keypoint_line,
    };

    // 1. Keypoint 3-point arcs directly into `skin_surface` (zero glue).
    let arc0 =
        keypoint_arc_three_point([0.0, 0.0, 0.0], [5.0, 0.0, 1.5], [10.0, 0.0, 0.0]).expect("arc0");
    let arc1 =
        keypoint_arc_three_point([0.0, 5.0, 0.0], [5.0, 5.0, 2.5], [10.0, 5.0, 0.0]).expect("arc1");
    let arc2 = keypoint_arc_three_point([0.0, 10.0, 0.0], [5.0, 10.0, 1.5], [10.0, 10.0, 0.0])
        .expect("arc2");
    let skinned = skin_surface(&[arc0.clone(), arc1, arc2.clone()]).expect("skin from arcs");
    approx_pt(skinned.eval(0.5, 0.0), arc0.eval(0.5), 1e-8, "skin arc0");
    approx_pt(skinned.eval(0.5, 1.0), arc2.eval(0.5), 1e-8, "skin arc2");

    // 2. Keypoint arc + blend curve directly into `rail_surface` (zero glue).
    let rail_blend = build_blend_curve(&BlendCurveSpec {
        start: BlendEndpointState {
            point: [0.0, 0.0, 0.0],
            tangent: [0.0, 1.0, 0.2],
            curvature: [0.0; 3],
            d3: None,
        },
        end: BlendEndpointState {
            point: [0.0, 10.0, 0.0],
            tangent: [0.0, 1.0, -0.2],
            curvature: [0.0; 3],
            d3: None,
        },
        continuity_a: ContinuityOrder::G1Tangent,
        continuity_b: ContinuityOrder::G1Tangent,
        scale_a: 1.0,
        scale_b: 1.0,
    })
    .expect("rail blend");
    let swept = rail_surface(&arc0, &rail_blend, None).expect("rail from arc+blend");
    approx_pt(swept.eval(0.0, 1.0), rail_blend.eval(1.0), 1e-8, "rail end");

    // 3. `build_blend_curve` + `keypoint_line` -> `square_coons_patch` -> `BrepBodyModel`
    //    -> `NurbsSurfacePatch::from_brep_body_first_surface` -> `align_surface_edge`.
    let make_u_blend = |y: f64, z_start: f64, z_end: f64| {
        build_blend_curve(&BlendCurveSpec {
            start: BlendEndpointState {
                point: [0.0, y, z_start],
                tangent: [1.0, 0.0, 0.15],
                curvature: [0.0; 3],
                d3: None,
            },
            end: BlendEndpointState {
                point: [10.0, y, z_end],
                tangent: [1.0, 0.0, -0.15],
                curvature: [0.0; 3],
                d3: None,
            },
            continuity_a: ContinuityOrder::G1Tangent,
            continuity_b: ContinuityOrder::G1Tangent,
            scale_a: 1.0,
            scale_b: 1.0,
        })
        .expect("u blend")
    };
    let c0 = make_u_blend(0.0, 0.0, 0.0);
    let c1 = make_u_blend(10.0, 0.0, 0.0);
    let d0 = keypoint_line([0.0, 0.0, 0.0], [0.0, 10.0, 0.0]).expect("d0");
    let d1 = keypoint_line([10.0, 0.0, 0.0], [10.0, 10.0, 0.0]).expect("d1");
    let master_patch = square_coons_patch(&c0, &c1, &d0, &d1).expect("master coons");

    // Round-trip master through ADR-0044 BrepBodyModel.
    let master_body = master_patch.to_brep_body_model();
    let master_reloaded =
        NurbsSurfacePatch::from_brep_body_first_surface(&master_body).expect("reload master");
    assert_eq!(master_reloaded, master_patch);

    // Build an adjacent cubic slave patch starting slightly offset from master's UMax edge,
    // round-trip through BrepBodyModel, and align G1 to master's UMax edge.
    let s_c0 = NurbsCurve3D::from_bezier(vec![
        [10.2, 0.0, 0.1],
        [13.3, 0.0, 0.2],
        [16.6, 0.0, 0.1],
        [20.0, 0.0, 0.0],
    ])
    .expect("s_c0");
    let s_c1 = NurbsCurve3D::from_bezier(vec![
        [10.2, 10.0, 0.1],
        [13.3, 10.0, 0.2],
        [16.6, 10.0, 0.1],
        [20.0, 10.0, 0.0],
    ])
    .expect("s_c1");
    let s_d0 = keypoint_line([10.2, 0.0, 0.1], [10.2, 10.0, 0.1]).expect("s_d0");
    let s_d1 = keypoint_line([20.0, 0.0, 0.0], [20.0, 10.0, 0.0]).expect("s_d1");
    let slave_body = square_coons_patch(&s_c0, &s_c1, &s_d0, &s_d1)
        .expect("slave coons")
        .to_brep_body_model();
    let slave_reloaded =
        NurbsSurfacePatch::from_brep_body_first_surface(&slave_body).expect("reload slave");

    let aligned = align_surface_edge(
        &master_reloaded,
        SurfaceBoundaryEdge::UMax,
        &slave_reloaded,
        SurfaceBoundaryEdge::UMin,
        ContinuityOrder::G1Tangent,
    )
    .expect("align G1");
    let report = measure_surface_edge_continuity(
        &master_reloaded,
        SurfaceBoundaryEdge::UMax,
        &aligned,
        SurfaceBoundaryEdge::UMin,
        17,
    )
    .expect("measure continuity");
    assert!(
        report.meets(
            ContinuityOrder::G1Tangent,
            ClassAContinuityTolerances::default()
        ),
        "aligned surface must satisfy G1 continuity, got {report:?}"
    );
}

#[test]
fn skin_options_crown_closed_and_rebuild_parity() {
    let s0 = NurbsCurve3D::line([0.0, 0.0, 0.0], [10.0, 0.0, 0.0]);
    let s1 = NurbsCurve3D::line([0.0, 8.0, 0.0], [10.0, 8.0, 0.0]);

    // Proportional crown (0.25 * 8.0 = 2.0 cm) and Absolute crown (1.25 cm + rebuild_spans).
    let prop = skin_surface_with_options(
        &[s0.clone(), s1.clone()],
        &SkinOptions {
            crown: SkinCrownMode::Proportional(0.25),
            ..Default::default()
        },
    )
    .expect("proportional crown");
    assert_eq!(prop.v_degree, 2);
    approx_pt(prop.eval(0.5, 0.0), [5.0, 0.0, 0.0], 1e-10, "prop v=0");
    approx_pt(prop.eval(0.5, 1.0), [5.0, 8.0, 0.0], 1e-10, "prop v=1");
    approx_pt(
        prop.eval(0.5, 0.5),
        [5.0, 4.0, 2.0],
        1e-9,
        "prop crown apex",
    );

    let abs = skin_surface_with_options(
        &[s0, s1],
        &SkinOptions {
            crown: SkinCrownMode::Absolute(1.25),
            rebuild_spans: Some(4),
            min_span_length: 0.01,
            ..Default::default()
        },
    )
    .expect("absolute crown");
    assert_eq!(abs.v_degree, 2);
    approx_pt(abs.eval(0.5, 0.5), [5.0, 4.0, 1.25], 1e-7, "abs crown apex");

    // Closed periodic loop skinning of 4 longitudinal rails around a square tube.
    let loop_secs = vec![
        NurbsCurve3D::line([0.0, 0.0, 0.0], [10.0, 0.0, 0.0]),
        NurbsCurve3D::line([0.0, 4.0, 0.0], [10.0, 4.0, 0.0]),
        NurbsCurve3D::line([0.0, 4.0, 4.0], [10.0, 4.0, 4.0]),
        NurbsCurve3D::line([0.0, 0.0, 4.0], [10.0, 0.0, 4.0]),
    ];
    let closed = skin_surface_with_options(
        &loop_secs,
        &SkinOptions {
            topology: SkinTopology::Closed,
            ..Default::default()
        },
    )
    .expect("closed skin");
    for &u in &[0.0, 0.5, 1.0] {
        approx_pt(
            closed.eval(u, 0.0),
            closed.eval(u, 1.0),
            1e-10,
            "closed seam",
        );
    }
}

#[test]
fn rail_multi_generation_non_proportional_preserves_height() {
    let g0 =
        NurbsCurve3D::from_bezier(vec![[0.0, 0.0, 0.0], [2.0, 0.0, 1.0], [4.0, 0.0, 0.0]]).unwrap();
    let g1 = NurbsCurve3D::from_bezier(vec![[0.0, 10.0, 0.0], [4.0, 10.0, 2.0], [8.0, 10.0, 0.0]])
        .unwrap();
    let rail1 = NurbsCurve3D::line([0.0, 0.0, 0.0], [0.0, 10.0, 0.0]);
    let rail2 = NurbsCurve3D::line([4.0, 0.0, 0.0], [8.0, 10.0, 0.0]);
    let np_opts = RailOptions {
        transform_control: RailTransformControl::NonProportional,
        ..Default::default()
    };

    // Single gen NonProportional: rail widens 2x, orthogonal Z-height stays 0.5 (not 1.0).
    let np_single =
        rail_surface_multi(std::slice::from_ref(&g0), &rail1, Some(&rail2), &np_opts).unwrap();
    assert!((np_single.eval(0.5, 1.0)[2] - 0.5).abs() < 1e-4);

    // Multi-generation NonProportional: matches g0 at v=0, g1 at v=1, blends smoothly at v=0.5.
    let np_multi =
        rail_surface_multi(&[g0.clone(), g1.clone()], &rail1, Some(&rail2), &np_opts).unwrap();
    approx_pt(np_multi.eval(0.5, 0.0), g0.eval(0.5), 1e-8, "multi v=0");
    approx_pt(np_multi.eval(0.5, 1.0), g1.eval(0.5), 1e-8, "multi v=1");
    assert!((np_multi.eval(0.5, 0.5)[2] - 0.75).abs() < 1e-3);
}

#[test]
fn square_two_three_boundaries_and_cube_primitive_area() {
    use crate::surfacing::ContinuityOrder;
    let bz = |pts: Vec<[f64; 3]>| NurbsCurve3D::from_bezier(pts).unwrap();
    let c0 = bz(vec![[0.0, 0.0, 0.0], [5.0, 0.0, 1.0], [10.0, 0.0, 0.0]]);
    let c1 = bz(vec![[0.0, 6.0, 0.0], [5.0, 6.0, 0.5], [10.0, 6.0, 0.0]]);
    let d0 = bz(vec![[0.0, 0.0, 0.0], [0.0, 3.0, 0.8], [0.0, 6.0, 0.0]]);
    let cont = [ContinuityOrder::G0Position; 4];

    let sq2 = square_patch_from_boundaries(&SquareBoundarySpec {
        curves: vec![c0.clone(), c1.clone()],
        continuities: cont,
    })
    .unwrap();
    approx_pt(sq2.eval(0.5, 0.0), c0.eval(0.5), 1e-10, "sq2 c0");
    approx_pt(sq2.eval(0.5, 1.0), c1.eval(0.5), 1e-10, "sq2 c1");
    approx_pt(sq2.eval(0.0, 0.5), [0.0, 3.0, 0.0], 1e-10, "sq2 chord d0");

    let sq3 = square_patch_from_boundaries(&SquareBoundarySpec {
        curves: vec![c0, c1, d0.clone()],
        continuities: cont,
    })
    .unwrap();
    approx_pt(sq3.eval(0.0, 0.5), d0.eval(0.5), 1e-10, "sq3 d0");
    approx_pt(sq3.eval(1.0, 0.5), [10.0, 3.0, 0.0], 1e-10, "sq3 auto d1");

    let (dx, dy, dz) = (4.0, 3.0, 2.0);
    let faces = primitive_cube([1.0, -1.0, 0.5], dx, dy, dz).unwrap();
    assert_eq!(faces.len(), 6);
    let area: f64 = faces
        .iter()
        .map(|f| vec_norm(vec_cross(f.du(0.5, 0.5), f.dv(0.5, 0.5))))
        .sum();
    assert!((area - 2.0 * (dx * dy + dy * dz + dz * dx)).abs() < 1e-10);
    let body = primitive_cube_brep_body([1.0, -1.0, 0.5], dx, dy, dz).unwrap();
    assert_eq!(body.faces.len(), 6);
    assert_eq!(body.lumps[0].shells[0].faces, vec![0, 1, 2, 3, 4, 5]);
}
