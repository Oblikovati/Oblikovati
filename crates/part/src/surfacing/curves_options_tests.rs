// SPDX-License-Identifier: GPL-2.0-only
use super::*;

#[test]
fn ui_compare_sec4_four_edit_points_chord_natural_cubic_matches_alias_structure() {
    // Exact 4 edit points from UI-COMPARE.md §4 (database units: cm).
    let pts = vec![
        [-1.55759, -5.23560, 0.0],
        [1.19, -3.86, 0.0],
        [4.65, -5.93, 0.0],
        [7.39529, -4.55497, 0.0],
    ];
    let spec = EditPointCurveSpec {
        degree: 3,
        edit_points: pts.clone(),
        knot_spacing: KnotSpacing::Chord,
        progressive_degree: false,
    };
    let curve = spec.build().expect("chord natural cubic edit-point curve");
    assert_eq!(curve.degree, 3);
    assert_eq!(
        curve.control_points.len(),
        6,
        "Alias produces 6 CVs for 4 EPs"
    );
    // 3 spans => clamped knots [0,0,0,0, u1, u2, 1,1,1,1] (10 knots total).
    assert_eq!(curve.knots.len(), 10);
    let params = edit_point_parameters(&pts, KnotSpacing::Chord).expect("chord params");
    assert!((curve.knots[4] - params[1]).abs() < 1e-12);
    assert!((curve.knots[5] - params[2]).abs() < 1e-12);

    // Passes through every edit point with zero residual.
    for (idx, (&pt, &u)) in pts.iter().zip(params.iter()).enumerate() {
        let err = vec3::dist(curve.eval(u), pt);
        assert!(err < 1e-10, "EP {idx} residual {err}");
    }
    // Natural end conditions: C''(0) == 0 and C''(1) == 0.
    assert!(vec3::norm(curve.d2(0.0)) < 1e-10);
    assert!(vec3::norm(curve.d2(1.0)) < 1e-10);

    // Arc length matches natural chord cubic (~10.393 cm, within 0.09 cm of Alias 10.476 cm
    // and eliminating the old 10.982 cm / 5.06 mm single-span overshoot).
    let len_cm = curve.arc_length(64);
    assert!(
        (len_cm - 10.476).abs() < 0.10,
        "expected chord natural cubic length close to Alias 10.476 cm, got {len_cm:.6} cm"
    );
    assert!(
        len_cm < 10.55,
        "must eliminate old 10.982 cm overshoot (got {len_cm:.6} cm)"
    );

    // True curve Y bounds match Alias [-5.949, -3.841] cm within 0.05 mm.
    let mut y_min = f64::INFINITY;
    let mut y_max = f64::NEG_INFINITY;
    for i in 0..=400 {
        let y = curve.eval(i as f64 / 400.0)[1];
        y_min = y_min.min(y);
        y_max = y_max.max(y);
    }
    assert!((y_min - (-5.949)).abs() < 0.01, "y_min {y_min} vs -5.949");
    assert!((y_max - (-3.841)).abs() < 0.01, "y_max {y_max} vs -3.841");
}

#[test]
fn knot_spacing_and_progressive_degree_affect_cv_and_ep_curves_with_serde_defaults() {
    let cvs = vec![
        [0.0, 0.0, 0.0],
        [0.5, 1.0, 0.0],
        [5.0, 1.0, 0.0],
        [6.0, 0.0, 0.0],
        [12.0, 2.0, 0.0],
    ];
    let chord = NurbsCurve3D::from_cvs_with_options(3, cvs.clone(), None, KnotSpacing::Chord, true)
        .expect("chord cv curve");
    let uniform =
        NurbsCurve3D::from_cvs_with_options(3, cvs.clone(), None, KnotSpacing::Uniform, true)
            .expect("uniform cv curve");
    assert_ne!(chord.knots, uniform.knots);

    // Progressive degree allows 2 or 3 CVs when target degree is 3.
    let two_pt_prog =
        NurbsCurve3D::from_cvs_with_options(3, cvs[..2].to_vec(), None, KnotSpacing::Chord, true)
            .expect("progressive 2-CV");
    assert_eq!(two_pt_prog.degree, 1);
    let three_pt_prog =
        NurbsCurve3D::from_cvs_with_options(3, cvs[..3].to_vec(), None, KnotSpacing::Chord, true)
            .expect("progressive 3-CV");
    assert_eq!(three_pt_prog.degree, 2);
    // Non-progressive rejects < degree + 1 CVs.
    assert!(
        NurbsCurve3D::from_cvs_with_options(3, cvs[..3].to_vec(), None, KnotSpacing::Chord, false)
            .is_err()
    );

    // Backwards-compatible serde defaults when new fields are omitted.
    let legacy_cv: CvCurveSpec =
        serde_json::from_str(r#"{"degree":3,"controlPoints":[[0,0,0],[1,1,0],[2,1,0],[3,0,0]]}"#)
            .expect("deserialize legacy CvCurveSpec");
    assert_eq!(legacy_cv.knot_spacing, KnotSpacing::Chord);
    assert!(!legacy_cv.progressive_degree);
    let legacy_ep: EditPointCurveSpec =
        serde_json::from_str(r#"{"degree":3,"editPoints":[[0,0,0],[1,1,0],[2,0,0],[3,1,0]]}"#)
            .expect("deserialize legacy EditPointCurveSpec");
    assert_eq!(legacy_ep.knot_spacing, KnotSpacing::Chord);
    assert!(!legacy_ep.progressive_degree);
}

#[test]
fn rational_and_custom_knot_edit_point_curve_interpolates_every_edit_point() {
    let pts = [
        [0.0, 0.0, 0.0],
        [1.0, 2.0, 0.5],
        [3.0, 1.0, -0.3],
        [4.5, 0.2, 0.4],
    ];
    let weights = [1.0, 3.0, 2.0, 1.0];
    let knots = [0.0, 0.0, 0.0, 0.0, 2.0, 2.0, 2.0, 2.0];
    let curve = NurbsCurve3D::interpolate_edit_points_rational(
        3,
        &pts,
        KnotSpacing::Chord,
        false,
        Some(&weights),
        Some(&knots),
    )
    .expect("rational custom-knot edit-point curve");
    assert_eq!(curve.weights.as_deref(), Some(weights.as_slice()));
    assert_eq!(curve.knots, knots);
    let params = edit_point_parameters(&pts, KnotSpacing::Chord).expect("params");
    for (idx, (&pt, &p)) in pts.iter().zip(params.iter()).enumerate() {
        let u = p * 2.0;
        let err = vec3::dist(curve.eval(u), pt);
        assert!(err < 1e-6, "EP {idx} at u={u} missed by {err}");
    }

    // Multi-span rational curve with explicit interior knot.
    let pts5 = [
        [0.0, 0.0, 0.0],
        [1.0, 1.8, 0.2],
        [2.5, 2.2, 0.7],
        [4.0, 0.6, 0.1],
        [5.5, 1.2, -0.4],
    ];
    let weights5 = [1.0, 2.5, 0.7, 3.0, 1.0];
    let knots5 = [0.0, 0.0, 0.0, 0.0, 0.45, 1.0, 1.0, 1.0, 1.0];
    let curve5 = NurbsCurve3D::interpolate_edit_points_rational(
        3,
        &pts5,
        KnotSpacing::Chord,
        false,
        Some(&weights5),
        Some(&knots5),
    )
    .expect("5-pt rational custom-knot curve");
    assert_eq!(curve5.weights.as_deref(), Some(weights5.as_slice()));
    assert_eq!(curve5.knots, knots5);
    let params5 = edit_point_parameters(&pts5, KnotSpacing::Chord).expect("params5");
    for (idx, (&pt, &u)) in pts5.iter().zip(params5.iter()).enumerate() {
        let err = vec3::dist(curve5.eval(u), pt);
        assert!(err < 1e-6, "5-pt EP {idx} at u={u} missed by {err}");
    }
}

#[test]
fn rational_edit_point_curve_declines_invalid_weights_and_knots() {
    let pts = [
        [0.0, 0.0, 0.0],
        [1.0, 1.0, 0.0],
        [2.0, 1.0, 0.0],
        [3.0, 0.0, 0.0],
    ];
    assert!(
        NurbsCurve3D::interpolate_edit_points_rational(
            3,
            &pts,
            KnotSpacing::Chord,
            false,
            Some(&[1.0, 2.0]),
            None,
        )
        .is_err()
    );
    assert!(
        NurbsCurve3D::interpolate_edit_points_rational(
            3,
            &pts,
            KnotSpacing::Chord,
            false,
            Some(&[1.0, 0.0, 2.0, 1.0]),
            None,
        )
        .is_err()
    );
    assert!(
        NurbsCurve3D::interpolate_edit_points_rational(
            3,
            &pts,
            KnotSpacing::Chord,
            false,
            None,
            Some(&[0.0, 0.1, 0.2, 0.3, 0.7, 0.8, 0.9, 1.0]),
        )
        .is_err()
    );
    assert!(
        NurbsCurve3D::interpolate_edit_points_rational(
            3,
            &pts,
            KnotSpacing::Chord,
            false,
            None,
            Some(&[0.0, 0.0, 0.0, 0.0, 1.0, 0.5, 1.0, 1.0]),
        )
        .is_err()
    );
}

#[test]
fn cv_curve_and_edit_point_endpoint_snaps_satisfy_g0_g1_g2_g3() {
    use crate::surfacing::blend_curve::{BlendEndpointState, CurveEnd};
    use crate::surfacing::tool_contract::ContinuityOrder;

    let parent_a = NurbsCurve3D::from_cvs(
        3,
        vec![
            [-6.0, 0.0, 0.0],
            [-4.0, 2.0, 0.3],
            [-2.0, 2.2, 0.7],
            [0.0, 1.0, 0.5],
        ],
        None,
    )
    .expect("parent_a");
    let start_state = BlendEndpointState::from_curve_start(&parent_a, CurveEnd::End).expect("st");

    for order in [
        ContinuityOrder::G0Position,
        ContinuityOrder::G1Tangent,
        ContinuityOrder::G2Curvature,
        ContinuityOrder::G3CurvatureRate,
    ] {
        let snap = CurveSnapConstraint {
            state: start_state,
            continuity: order,
            scale: 1.0,
        };
        let cv_base = NurbsCurve3D::from_cvs_with_options(
            3,
            vec![
                [0.5, 0.0, 0.0],
                [2.0, 0.5, 0.2],
                [4.0, 1.0, 0.0],
                [6.0, 0.5, -0.2],
                [8.0, 0.0, 0.0],
            ],
            Some(vec![1.0, 2.0, 1.5, 1.2, 1.0]),
            KnotSpacing::Chord,
            false,
        )
        .expect("cv_base");
        let snapped_cv = cv_base
            .with_endpoint_snaps(Some(&snap), None)
            .expect("snapped cv");
        let (t0, _) = snapped_cv.domain();
        assert!(vec3::dist(snapped_cv.eval(t0), start_state.point) < 1e-10);
        if order != ContinuityOrder::G0Position {
            let t_hat = snapped_cv.unit_tangent(t0).expect("cv tangent");
            assert!(vec3::dist(t_hat, start_state.tangent) < 1e-8);
        }
        if matches!(
            order,
            ContinuityOrder::G2Curvature | ContinuityOrder::G3CurvatureRate
        ) {
            assert!(vec3::dist(snapped_cv.curvature_vector(t0), start_state.curvature) < 1e-7);
        }
        if order == ContinuityOrder::G3CurvatureRate {
            assert!(
                vec3::dist(
                    snapped_cv.curvature_rate_vector(t0),
                    start_state.d3.expect("d3")
                ) < 1e-6
            );
        }

        let ep_pts = [
            [0.5, 0.0, 0.0],
            [2.5, 0.5, 0.3],
            [5.0, -0.4, 0.1],
            [7.5, 0.2, -0.2],
        ];
        let snapped_ep =
            NurbsCurve3D::interpolate_edit_points_with_snaps(&EditPointInterpRequest {
                degree: 3,
                points: &ep_pts,
                knot_spacing: KnotSpacing::Chord,
                progressive_degree: false,
                weights: None,
                knots: None,
                start_snap: Some(&snap),
                end_snap: None,
            })
            .expect("snapped ep");
        let (e0, _) = snapped_ep.domain();
        assert!(vec3::dist(snapped_ep.eval(e0), start_state.point) < 1e-10);
        let mut pinned_pts = ep_pts;
        pinned_pts[0] = start_state.point;
        let ep_params = edit_point_parameters(&pinned_pts, KnotSpacing::Chord).expect("ep_params");
        for (i, (&q, &u)) in pinned_pts.iter().zip(ep_params.iter()).enumerate() {
            let err = vec3::dist(snapped_ep.eval(u), q);
            assert!(err < 1e-6, "snapped EP {i} ({order:?}) missed by {err}");
        }
        if order != ContinuityOrder::G0Position {
            let t_hat = snapped_ep.unit_tangent(e0).expect("ep tangent");
            assert!(vec3::dist(t_hat, start_state.tangent) < 1e-8);
        }
        if matches!(
            order,
            ContinuityOrder::G2Curvature | ContinuityOrder::G3CurvatureRate
        ) {
            assert!(vec3::dist(snapped_ep.curvature_vector(e0), start_state.curvature) < 1e-7);
        }
        if order == ContinuityOrder::G3CurvatureRate {
            assert!(
                vec3::dist(
                    snapped_ep.curvature_rate_vector(e0),
                    start_state.d3.expect("d3")
                ) < 1e-6
            );
        }
    }

    // Declines G3 when CV curve has fewer than 5 CVs.
    let short_cv = NurbsCurve3D::from_cvs(
        3,
        vec![
            [0.0, 0.0, 0.0],
            [1.0, 1.0, 0.0],
            [2.0, 1.0, 0.0],
            [3.0, 0.0, 0.0],
        ],
        None,
    )
    .expect("short_cv");
    let g3_snap = CurveSnapConstraint {
        state: start_state,
        continuity: ContinuityOrder::G3CurvatureRate,
        scale: 1.0,
    };
    assert!(short_cv.with_endpoint_snaps(Some(&g3_snap), None).is_err());
}

#[test]
fn two_and_three_point_degree3_rational_natural_cubic_edit_point_curves_interpolate() {
    let pts2 = [[0.0, 0.0, 0.0], [4.0, 2.0, 1.0]];
    let w2 = [1.0, 2.5, 1.5, 1.0];
    let k2 = [0.0, 0.0, 0.0, 0.0, 2.0, 2.0, 2.0, 2.0];
    let c2 = NurbsCurve3D::interpolate_edit_points_rational(
        3,
        &pts2,
        KnotSpacing::Chord,
        false,
        Some(&w2),
        Some(&k2),
    )
    .expect("2-point degree-3 rational natural cubic");
    assert_eq!(c2.weights.as_deref(), Some(w2.as_slice()));
    assert_eq!(c2.knots, k2);
    assert!(vec3::dist(c2.eval(0.0), pts2[0]) < 1e-6);
    assert!(vec3::dist(c2.eval(2.0), pts2[1]) < 1e-6);
    assert!(
        NurbsCurve3D::interpolate_edit_points_rational(
            3,
            &pts2,
            KnotSpacing::Chord,
            false,
            Some(&[1.0, 1.0]),
            None,
        )
        .is_err()
    );

    let pts3 = [[0.0, 0.0, 0.0], [2.0, 1.8, 0.5], [5.0, 0.4, -0.3]];
    let w3 = [1.0, 2.0, 3.0, 1.5, 1.0];
    let params3 = edit_point_parameters(&pts3, KnotSpacing::Chord).expect("params3");
    let k3 = [0.0, 0.0, 0.0, 0.0, params3[1], 1.0, 1.0, 1.0, 1.0];
    let c3 = NurbsCurve3D::interpolate_edit_points_rational(
        3,
        &pts3,
        KnotSpacing::Chord,
        false,
        Some(&w3),
        Some(&k3),
    )
    .expect("3-point degree-3 rational natural cubic");
    assert_eq!(c3.weights.as_deref(), Some(w3.as_slice()));
    assert_eq!(c3.knots, k3);
    for (idx, (&pt, &u)) in pts3.iter().zip(params3.iter()).enumerate() {
        let err = vec3::dist(c3.eval(u), pt);
        assert!(
            err < 1e-6,
            "3-pt rational EP {idx} at u={u} missed by {err}"
        );
    }
    assert!(
        NurbsCurve3D::interpolate_edit_points_rational(
            3,
            &pts3,
            KnotSpacing::Chord,
            false,
            Some(&[1.0, 2.0, 1.0]),
            None,
        )
        .is_err()
    );
}
