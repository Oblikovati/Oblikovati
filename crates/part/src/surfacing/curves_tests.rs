// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for 3D NURBS curve evaluation, derivatives, and edit-point interpolation (#4250).

use super::*;

#[test]
fn cv_curve_derivatives_match_finite_differences_for_rational_cubic() {
    let cvs = vec![
        [0.0, 0.0, 0.0],
        [1.0, 2.0, 0.5],
        [3.0, 2.5, -0.5],
        [4.5, 0.5, 1.0],
        [6.0, 0.0, 0.0],
    ];
    let weights = vec![1.0, 1.4, 0.8, 1.2, 1.0];
    let curve = NurbsCurve3D::from_cvs(3, cvs, Some(weights)).expect("rational cubic");

    let h = 1e-5;
    for &t in &[0.15, 0.4, 0.65, 0.85] {
        let d1 = curve.d1(t);
        let d1_fd = vec3::scale(vec3::sub(curve.eval(t + h), curve.eval(t - h)), 0.5 / h);
        assert!(
            vec3::dist(d1, d1_fd) < 1e-7,
            "d1 mismatch at t={t}: {d1:?} vs {d1_fd:?}"
        );

        let d2 = curve.d2(t);
        let d2_fd = vec3::scale(vec3::sub(curve.d1(t + h), curve.d1(t - h)), 0.5 / h);
        assert!(
            vec3::dist(d2, d2_fd) < 1e-6,
            "d2 mismatch at t={t}: {d2:?} vs {d2_fd:?}"
        );

        let d3 = curve.d3(t);
        let d3_fd = vec3::scale(vec3::sub(curve.d2(t + h), curve.d2(t - h)), 0.5 / h);
        assert!(
            vec3::dist(d3, d3_fd) < 1e-5,
            "d3 mismatch at t={t}: {d3:?} vs {d3_fd:?}"
        );
    }
}

#[test]
fn edit_point_interpolation_passes_exactly_through_all_points() {
    let edit_pts = [
        [0.0, 0.0, 0.0],
        [1.2, 2.1, 0.4],
        [2.8, 1.5, 1.2],
        [4.5, -0.8, 0.9],
        [6.0, 0.3, -0.5],
        [8.2, 2.0, 0.0],
    ];
    for degree in [1, 2, 3, 5] {
        let curve = NurbsCurve3D::interpolate_edit_points(degree, &edit_pts)
            .expect("edit point interpolation");
        let params = centripetal_parameters(&edit_pts).expect("params");
        for (idx, (&pt, &u)) in edit_pts.iter().zip(params.iter()).enumerate() {
            let residual = vec3::dist(curve.eval(u), pt);
            assert!(
                residual < 1e-10,
                "degree {degree} edit point {idx} residual {residual} >= 1e-10"
            );
        }
    }
}

#[test]
fn arc_length_and_uniform_arc_sampling_are_accurate() {
    let curve = NurbsCurve3D::from_cvs(
        3,
        vec![
            [0.0, 0.0, 0.0],
            [2.0, 3.0, 1.0],
            [5.0, -1.0, 2.0],
            [8.0, 1.0, 0.0],
        ],
        None,
    )
    .expect("cubic");
    let len = curve.arc_length(32);
    let pts = curve.sample_by_arc_length(9);
    assert_eq!(pts.len(), 9);
    let expected_chord = len / 8.0;
    for pair in pts.windows(2) {
        let d = vec3::dist(pair[0], pair[1]);
        assert!(
            (d - expected_chord).abs() < 0.08 * expected_chord,
            "arc sample spacing drift: {d} vs {expected_chord}"
        );
    }
    let brep_curve = curve.to_brep_curve_definition();
    assert_eq!(brep_curve.kind, "bspline");
    let bsp = brep_curve.bspline.expect("bspline payload");
    assert_eq!(bsp.degree, 3);
    assert_eq!(bsp.poles.len(), 4);
    assert_eq!(bsp.knots.len(), 8);
}

#[test]
fn twisted_cubic_has_nonzero_curvature_and_torsion() {
    let curve = NurbsCurve3D::from_cvs(
        3,
        vec![
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [1.0, 1.0, 0.0],
            [1.0, 1.0, 1.0],
        ],
        None,
    )
    .expect("twisted cubic");
    let k = curve.curvature(0.5);
    let k_vec = curve.curvature_vector(0.5);
    assert!((vec3::norm(k_vec) - k).abs() < 1e-12);
    assert!(k > 0.1);
    assert!(curve.torsion(0.5).abs() > 0.1);
}

#[test]
fn validates_degree_bounds_and_rejects_invalid_inputs() {
    assert!(NurbsCurve3D::from_cvs(0, vec![[0.0; 3], [1.0, 0.0, 0.0]], None).is_err());
    assert!(NurbsCurve3D::from_cvs(10, vec![[0.0; 3]; 11], None).is_err());
    assert!(NurbsCurve3D::from_cvs(3, vec![[0.0; 3]; 3], None).is_err());
    assert!(
        NurbsCurve3D::from_cvs(1, vec![[0.0; 3], [1.0, 0.0, 0.0]], Some(vec![1.0, 0.0])).is_err()
    );
    let deg7_cvs: Vec<[f64; 3]> = (0..8).map(|i| [i as f64, (i as f64).sin(), 0.0]).collect();
    let c7 = NurbsCurve3D::from_cvs(7, deg7_cvs, None).expect("degree 7 curve");
    assert_eq!(c7.degree, 7);
    assert!(vec3::dist(c7.eval(0.0), [0.0, 0.0, 0.0]) < 1e-12);
}

#[test]
fn g33_deserialize_omitted_knots_defaults_to_clamped_uniform_and_round_trips() {
    let cubic4: NurbsCurve3D = serde_json::from_str(
        r#"{
            "degree": 3,
            "controlPoints": [[0,0,0],[1,1,0],[2,1,0],[3,0,0]]
        }"#,
    )
    .expect("deserialize cubic without knots");
    assert_eq!(cubic4.knots, vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0]);
    assert_eq!(cubic4.weights, None);
    assert!(vec3::dist(cubic4.eval(0.0), [0.0, 0.0, 0.0]) < 1e-12);
    assert!(vec3::dist(cubic4.eval(1.0), [3.0, 0.0, 0.0]) < 1e-12);

    let cubic5: NurbsCurve3D = serde_json::from_str(
        r#"{
            "degree": 3,
            "controlPoints": [[0,0,0],[1,1,0],[2,1,0],[3,1,0],[4,0,0]],
            "weights": []
        }"#,
    )
    .expect("deserialize 5-CV cubic with omitted knots and empty weights");
    assert_eq!(
        cubic5.knots,
        vec![0.0, 0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0, 1.0]
    );
    assert_eq!(cubic5.weights, None);

    // Round-trip serialization always emits explicit knots.
    let serialized = serde_json::to_value(&cubic5).expect("serialize");
    assert_eq!(
        serialized["knots"],
        serde_json::json!([0.0, 0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0, 1.0])
    );
}
