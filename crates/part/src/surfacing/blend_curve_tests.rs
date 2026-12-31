// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::surfacing::tool_contract::ClassAContinuityTolerances;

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
        let blend = build_blend_curve(&spec).expect("blend curve");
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
    let ja = measure_curve_junction_continuity(&curve_a, CurveEnd::End, &blend, CurveEnd::Start);
    let jb = measure_curve_junction_continuity(&blend, CurveEnd::End, &curve_b, CurveEnd::Start);
    assert!(ja.satisfies(ContinuityOrder::G1Tangent, tol));
    assert!(jb.satisfies(ContinuityOrder::G2Curvature, tol));
}

#[test]
fn blend_between_curves_param_mode_matches_interior_points_and_g1_g2() {
    let (curve_a, curve_b) = parent_curves();
    let opts = BlendBetweenCurvesOptions {
        start_continuity: Some(ContinuityOrder::G2Curvature),
        end_continuity: Some(ContinuityOrder::G2Curvature),
        param_a: Some(0.5),
        param_b: Some(0.25),
        ..Default::default()
    };
    let built = build_blend_between_curves(&curve_a, &curve_b, &opts).expect("param blend");
    let (b0, b1) = built.curve.domain();
    assert!(vec3::dist(built.curve.eval(b0), curve_a.eval(0.5)) < 1e-10);
    assert!(vec3::dist(built.curve.eval(b1), curve_b.eval(0.25)) < 1e-10);
    assert!(
        vec3::dist(
            built.curve.unit_tangent(b0).expect("start tan"),
            curve_a.unit_tangent(0.5).expect("a tan"),
        ) < 1e-8
    );
    assert!(
        vec3::dist(
            built.curve.unit_tangent(b1).expect("end tan"),
            curve_b.unit_tangent(0.25).expect("b tan"),
        ) < 1e-8
    );
    assert!(
        vec3::dist(
            built.curve.curvature_vector(b0),
            curve_a.curvature_vector(0.5)
        ) < 1e-7
    );
    assert!(
        vec3::dist(
            built.curve.curvature_vector(b1),
            curve_b.curvature_vector(0.25)
        ) < 1e-7
    );

    // Flip start reverses the tangent at param_a.
    let flipped_opts = BlendBetweenCurvesOptions {
        flip_start: true,
        ..opts
    };
    let flipped =
        build_blend_between_curves(&curve_a, &curve_b, &flipped_opts).expect("flipped param blend");
    let t_flip = flipped.curve.unit_tangent(b0).expect("flipped tan");
    let t_a = curve_a.unit_tangent(0.5).expect("a tan");
    assert!(vec3::dot(t_flip, t_a) < -0.999_999);

    // Out-of-range parameters are rejected cleanly.
    let bad_a = BlendBetweenCurvesOptions {
        param_a: Some(1.25),
        ..Default::default()
    };
    assert!(build_blend_between_curves(&curve_a, &curve_b, &bad_a).is_err());
    let bad_b = BlendBetweenCurvesOptions {
        param_b: Some(-0.1),
        ..Default::default()
    };
    assert!(build_blend_between_curves(&curve_a, &curve_b, &bad_b).is_err());
    assert!(BlendEndpointState::from_curve_at_param(&curve_a, 2.0, false).is_err());
}

fn mixed_spec(a: ContinuityOrder, b: ContinuityOrder) -> BlendCurveSpec {
    let (curve_a, curve_b) = parent_curves();
    BlendCurveSpec {
        start: BlendEndpointState::from_curve_start(&curve_a, CurveEnd::End).expect("start"),
        end: BlendEndpointState::from_curve_end(&curve_b, CurveEnd::Start).expect("end"),
        continuity_a: a,
        continuity_b: b,
        scale_a: 0.75,
        scale_b: 1.25,
    }
}

/// The poles that the one common degree gives, with zero for each value that is not asked.
fn common_degree_poles(spec: &BlendCurveSpec) -> Vec<[f64; 3]> {
    let ranks = (
        continuity_rank(spec.continuity_a),
        continuity_rank(spec.continuity_b),
    );
    let max_rank = ranks.0.max(ranks.1);
    let degree = 2 * max_rank + 1;
    let chord = vec3::dist(spec.start.point, spec.end.point);
    let mut poles = vec![[0.0; 3]; degree + 1];
    fill_start_poles(&mut poles, spec, (ranks.0, max_rank, degree), chord).expect("start");
    fill_end_poles(&mut poles, spec, (ranks.1, max_rank, degree), chord).expect("end");
    poles
}

/// Regression test for #4405: the G1 side of a blend on curved parents was flat at its end.
#[test]
fn a_tangent_side_has_a_free_curvature_when_the_other_side_is_g2_or_g3() {
    use ContinuityOrder::{G1Tangent, G2Curvature, G3CurvatureRate};
    let (curve_a, curve_b) = parent_curves();
    let tol = ClassAContinuityTolerances::default();
    for high in [G2Curvature, G3CurvatureRate] {
        for (a, b) in [(G1Tangent, high), (high, G1Tangent)] {
            let blend = build_blend_curve(&mixed_spec(a, b)).expect("blend");
            let start =
                measure_curve_junction_continuity(&curve_a, CurveEnd::End, &blend, CurveEnd::Start);
            let end =
                measure_curve_junction_continuity(&blend, CurveEnd::End, &curve_b, CurveEnd::Start);
            assert!(start.satisfies(a, tol), "{a:?}/{b:?}: {start:?}");
            assert!(end.satisfies(b, tol), "{a:?}/{b:?}: {end:?}");
            let free = if a == G1Tangent {
                start.curvature_b
            } else {
                end.curvature_a
            };
            assert!(free > 1e-3, "{a:?}/{b:?}: the G1 side is flat ({free})");
        }
    }
}

/// Regression test for #4405: the curvature of the G2 side did not change at its end.
#[test]
fn a_curvature_side_has_a_free_curvature_rate_when_the_other_side_is_g3() {
    use ContinuityOrder::{G2Curvature, G3CurvatureRate};
    let (curve_a, curve_b) = parent_curves();
    let tol = ClassAContinuityTolerances::default();
    for (a, b) in [
        (G2Curvature, G3CurvatureRate),
        (G3CurvatureRate, G2Curvature),
    ] {
        let blend = build_blend_curve(&mixed_spec(a, b)).expect("blend");
        let start =
            measure_curve_junction_continuity(&curve_a, CurveEnd::End, &blend, CurveEnd::Start);
        let end =
            measure_curve_junction_continuity(&blend, CurveEnd::End, &curve_b, CurveEnd::Start);
        assert!(start.satisfies(a, tol), "{a:?}/{b:?}: {start:?}");
        assert!(end.satisfies(b, tol), "{a:?}/{b:?}: {end:?}");
        let free = if a == G2Curvature { 0.0 } else { 1.0 };
        let rate = vec3::norm(blend.curvature_rate_vector(free));
        assert!(rate > 1e-3, "{a:?}/{b:?}: the G2 side has the rate {rate}");
        assert_eq!(blend.degree, 7);
    }
}

#[test]
fn all_other_continuity_pairs_keep_their_poles_bit_for_bit() {
    use ContinuityOrder::{G0Position, G1Tangent, G2Curvature, G3CurvatureRate};
    let orders = [G0Position, G1Tangent, G2Curvature, G3CurvatureRate];
    let pairs = orders.iter().flat_map(|&a| orders.map(|b| (a, b)));
    let mut kept = 0;
    for (a, b) in pairs {
        if a != b && a != G0Position && b != G0Position {
            continue;
        }
        let spec = mixed_spec(a, b);
        let built = build_blend_curve(&spec).expect("blend").control_points;
        let bits = |poles: &[[f64; 3]]| -> Vec<u64> {
            poles
                .iter()
                .flatten()
                .map(|value| value.to_bits())
                .collect()
        };
        assert_eq!(
            bits(&built),
            bits(&common_degree_poles(&spec)),
            "{a:?}/{b:?}"
        );
        kept += 1;
    }
    assert_eq!(kept, 10);
}
