// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::surfacing::blend_curve::measure_curve_junction_continuity;
use crate::surfacing::tool_contract::ClassAContinuityTolerances;

#[test]
fn closest_endpoint_attachment_avoids_reverse_loop_when_second_curve_is_reversed() {
    // Curve A goes left->right: x in [-6, 0].
    let curve_a = NurbsCurve3D::from_cvs(
        3,
        vec![
            [-6.0, 0.0, 0.0],
            [-4.0, 1.0, 0.0],
            [-2.0, 1.0, 0.0],
            [0.0, 0.0, 0.0],
        ],
        None,
    )
    .expect("curve_a");
    // Curve B goes right->left: x in [10, 4], so its END (x=4) is closest to A's END (x=0)!
    let curve_b = NurbsCurve3D::from_cvs(
        3,
        vec![
            [10.0, 0.5, 0.0],
            [8.0, -0.5, 0.0],
            [6.0, -0.5, 0.0],
            [4.0, 0.0, 0.0],
        ],
        None,
    )
    .expect("curve_b");

    let (ea, eb) = closest_curve_endpoints(&curve_a, &curve_b);
    assert_eq!((ea, eb), (CurveEnd::End, CurveEnd::End));

    let res = build_blend_between_curves(&curve_a, &curve_b, &BlendBetweenCurvesOptions::default())
        .expect("closest-endpoint blend");
    assert_eq!(res.end_a, CurveEnd::End);
    assert_eq!(res.end_b, CurveEnd::End);
    // Default G1/G1 produces a cubic (degree 3) bridge with length close to the 4 cm gap (no loop!).
    assert_eq!(res.curve.degree, 3);
    let len = res.curve.arc_length(32);
    assert!(
        len > 3.9 && len < 5.5,
        "closest-endpoint blend must span the 4 cm gap without looping (got {len:.3} cm)"
    );
    let tol = ClassAContinuityTolerances::default();
    let ja = measure_curve_junction_continuity(&curve_a, res.end_a, &res.curve, CurveEnd::Start);
    let jb = measure_curve_junction_continuity(&res.curve, CurveEnd::End, &curve_b, res.end_b);
    assert!(
        ja.satisfies(ContinuityOrder::G1Tangent, tol),
        "start G1 failed: {ja:?}"
    );
    assert!(
        jb.satisfies(ContinuityOrder::G1Tangent, tol),
        "end G1 failed: {jb:?}"
    );
}

#[test]
fn independent_start_g1_end_g2_and_legacy_serde_fallback_work() {
    let curve_a = NurbsCurve3D::from_cvs(
        3,
        vec![
            [-6.0, 0.0, 0.0],
            [-4.0, 1.5, 0.0],
            [-2.0, 1.5, 0.0],
            [0.0, 0.5, 0.0],
        ],
        None,
    )
    .expect("curve_a");
    let curve_b = NurbsCurve3D::from_cvs(
        3,
        vec![
            [4.0, 0.0, 0.0],
            [6.0, -1.5, 0.0],
            [8.0, -1.0, 0.0],
            [10.0, 0.5, 0.0],
        ],
        None,
    )
    .expect("curve_b");

    let opts = BlendBetweenCurvesOptions {
        start_continuity: Some(ContinuityOrder::G1Tangent),
        end_continuity: Some(ContinuityOrder::G2Curvature),
        start_scale: Some(0.8),
        end_scale: Some(1.3),
        ..Default::default()
    };
    let res = build_blend_between_curves(&curve_a, &curve_b, &opts).expect("G1/G2 blend");
    assert_eq!(res.curve.degree, 5);
    let tol = ClassAContinuityTolerances::default();
    let ja = measure_curve_junction_continuity(&curve_a, res.end_a, &res.curve, CurveEnd::Start);
    let jb = measure_curve_junction_continuity(&res.curve, CurveEnd::End, &curve_b, res.end_b);
    assert!(
        ja.satisfies(ContinuityOrder::G1Tangent, tol),
        "start G1: {ja:?}"
    );
    assert!(
        jb.satisfies(ContinuityOrder::G2Curvature, tol),
        "end G2: {jb:?}"
    );

    // Legacy JSON with single continuity + scale falls back cleanly.
    let legacy: BlendBetweenCurvesOptions =
        serde_json::from_str(r#"{"continuity":"g2Curvature","scale":1.5}"#)
            .expect("deserialize legacy BlendBetweenCurvesOptions");
    assert_eq!(
        legacy.effective_start_continuity(),
        ContinuityOrder::G2Curvature
    );
    assert_eq!(
        legacy.effective_end_continuity(),
        ContinuityOrder::G2Curvature
    );
    assert!((legacy.effective_start_scale() - 1.5).abs() < 1e-12);
    assert!((legacy.effective_end_scale() - 1.5).abs() < 1e-12);

    // Empty JSON defaults to Alias G1Tangent / 1.0 scale.
    let empty: BlendBetweenCurvesOptions = serde_json::from_str("{}").expect("empty defaults");
    assert_eq!(
        empty.effective_start_continuity(),
        ContinuityOrder::G1Tangent
    );
    assert_eq!(empty.effective_end_continuity(), ContinuityOrder::G1Tangent);
    assert!((empty.effective_start_scale() - 1.0).abs() < 1e-12);
    assert!((empty.effective_end_scale() - 1.0).abs() < 1e-12);
}
