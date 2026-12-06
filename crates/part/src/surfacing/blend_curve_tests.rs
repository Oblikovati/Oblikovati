// SPDX-License-Identifier: GPL-2.0-only
use super::*;

fn parent_curves() -> (NurbsCurve3D, NurbsCurve3D) {
    let curve_a = NurbsCurve3D::from_cvs(
        3,
        vec![
            [-8.0, 0.0, 0.0],
            [-5.0, 2.0, 0.4],
            [-2.5, 2.5, 0.8],
            [0.0, 1.0, 0.5],
        ],
        None,
    )
    .expect("curve_a");
    let curve_b = NurbsCurve3D::from_cvs(
        3,
        vec![
            [6.0, 0.0, -0.5],
            [8.5, -1.5, -0.2],
            [11.0, -1.0, 0.6],
            [14.0, 0.5, 1.0],
        ],
        None,
    )
    .expect("curve_b");
    (curve_a, curve_b)
}

#[test]
fn blend_curves_satisfy_g0_g1_g2_g3_within_class_a_tolerances() {
    let (curve_a, curve_b) = parent_curves();
    let start = BlendEndpointState::from_curve_start(&curve_a, CurveEnd::End).expect("start");
    let end = BlendEndpointState::from_curve_end(&curve_b, CurveEnd::Start).expect("end");
    let strict_tol = ClassAContinuityTolerances {
        position_mm: 1e-4,
        tangent_deg: 0.05,
        curvature_ratio: 0.005,
        curvature_rate_ratio: 0.005,
    };

    let cases = [
        (ContinuityOrder::G0Position, 1),
        (ContinuityOrder::G1Tangent, 3),
        (ContinuityOrder::G2Curvature, 5),
        (ContinuityOrder::G3CurvatureRate, 7),
    ];

    for (order, expected_degree) in cases {
        let spec = BlendCurveSpec {
            start,
            end,
            continuity_a: order,
            continuity_b: order,
            scale_a: 1.0,
            scale_b: 1.0,
        };
        let blend = spec.build().expect("blend curve");
        assert_eq!(blend.degree, expected_degree);

        let ja =
            measure_curve_junction_continuity(&curve_a, CurveEnd::End, &blend, CurveEnd::Start);
        let jb =
            measure_curve_junction_continuity(&blend, CurveEnd::End, &curve_b, CurveEnd::Start);
        assert!(
            ja.satisfies(order, strict_tol),
            "start junction failed {order:?}: {ja:?}"
        );
        assert!(
            jb.satisfies(order, strict_tol),
            "end junction failed {order:?}: {jb:?}"
        );
    }
}

#[test]
fn asymmetric_blend_supports_mixed_continuity_and_scales() {
    let (curve_a, curve_b) = parent_curves();
    let spec = BlendCurveSpec {
        start: BlendEndpointState::from_curve_start(&curve_a, CurveEnd::End).expect("start"),
        end: BlendEndpointState::from_curve_end(&curve_b, CurveEnd::Start).expect("end"),
        continuity_a: ContinuityOrder::G1Tangent,
        continuity_b: ContinuityOrder::G2Curvature,
        scale_a: 0.75,
        scale_b: 1.25,
    };
    let blend = build_blend_curve(&spec).expect("mixed blend");
    assert_eq!(blend.degree, 5);
    let tol = ClassAContinuityTolerances::default();
    let ja =
        measure_curve_junction_continuity(&curve_a, CurveEnd::End, &blend, CurveEnd::Start);
    let jb =
        measure_curve_junction_continuity(&blend, CurveEnd::End, &curve_b, CurveEnd::Start);
    assert!(ja.satisfies(ContinuityOrder::G1Tangent, tol));
    assert!(jb.satisfies(ContinuityOrder::G2Curvature, tol));
}
