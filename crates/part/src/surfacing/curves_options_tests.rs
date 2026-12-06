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
    assert_eq!(curve.control_points.len(), 6, "Alias produces 6 CVs for 4 EPs");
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
    assert!(len_cm < 10.55, "must eliminate old 10.982 cm overshoot (got {len_cm:.6} cm)");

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
    let two_pt_prog = NurbsCurve3D::from_cvs_with_options(
        3,
        cvs[..2].to_vec(),
        None,
        KnotSpacing::Chord,
        true,
    )
    .expect("progressive 2-CV");
    assert_eq!(two_pt_prog.degree, 1);
    let three_pt_prog = NurbsCurve3D::from_cvs_with_options(
        3,
        cvs[..3].to_vec(),
        None,
        KnotSpacing::Chord,
        true,
    )
    .expect("progressive 3-CV");
    assert_eq!(three_pt_prog.degree, 2);
    // Non-progressive rejects < degree + 1 CVs.
    assert!(
        NurbsCurve3D::from_cvs_with_options(3, cvs[..3].to_vec(), None, KnotSpacing::Chord, false)
            .is_err()
    );

    // Backwards-compatible serde defaults when new fields are omitted.
    let legacy_cv: CvCurveSpec = serde_json::from_str(
        r#"{"degree":3,"controlPoints":[[0,0,0],[1,1,0],[2,1,0],[3,0,0]]}"#,
    )
    .expect("deserialize legacy CvCurveSpec");
    assert_eq!(legacy_cv.knot_spacing, KnotSpacing::Chord);
    assert!(!legacy_cv.progressive_degree);
    let legacy_ep: EditPointCurveSpec = serde_json::from_str(
        r#"{"degree":3,"editPoints":[[0,0,0],[1,1,0],[2,0,0],[3,1,0]]}"#,
    )
    .expect("deserialize legacy EditPointCurveSpec");
    assert_eq!(legacy_ep.knot_spacing, KnotSpacing::Chord);
    assert!(!legacy_ep.progressive_degree);
}
