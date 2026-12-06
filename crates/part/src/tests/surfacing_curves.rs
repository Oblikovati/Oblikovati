// SPDX-License-Identifier: GPL-2.0-only
//! Integration tests converting M49 3D NURBS, keypoint, and Class-A blend curves
//! to ADR-0044 `BrepBodyModel` and building certified Martensite B-Rep edges (#4250).

#[allow(unused_imports)]
use crate::tests::harness::TestSnapshotExt as _;
use crate::tests::harness::oblikovati_martensite::TransientBrepRegistry;
use crate::tests::harness::oblikovati_model::feature::non_parametric_base::{
    BrepBodyModel, BrepEdgeModel, BrepLumpModel, BrepVertexModel, BrepWireModel,
};
use crate::tests::harness::oblikovati_model::surfacing::{
    BlendCurveSpec, BlendEndpointState, ClassAContinuityTolerances, ContinuityOrder, CurveEnd,
    NurbsCurve3D, keypoint_arc_three_point, keypoint_circle, keypoint_ellipse, keypoint_line,
    measure_curve_junction_continuity,
};

#[test]
fn nurbs_cv_and_edit_point_curves_build_certified_martensite_edges() {
    let cv_curve = NurbsCurve3D::from_cvs(
        3,
        vec![
            [0.0, 0.0, 0.0],
            [2.0, 3.0, 1.0],
            [5.0, 2.5, -1.0],
            [8.0, 0.0, 0.5],
        ],
        Some(vec![1.0, 1.3, 0.9, 1.0]),
    )
    .expect("rational CV curve");

    let ep_curve = NurbsCurve3D::interpolate_edit_points(
        3,
        &[
            [0.0, 0.0, 0.0],
            [1.5, 2.0, 0.5],
            [3.5, 1.2, 1.4],
            [6.0, -0.5, 0.2],
            [8.5, 0.8, -0.3],
        ],
    )
    .expect("edit point curve");

    let mut reg = TransientBrepRegistry::new();
    for (label, curve) in [("cv", &cv_curve), ("edit_point", &ep_curve)] {
        let body = curve.to_brep_body_model();
        let res = reg
            .create_from_model_definition(&body)
            .unwrap_or_else(|e| panic!("{label} curve failed: {e}"));
        assert!(res.issues.is_none(), "{label} issues: {:?}", res.issues);
        assert!(res.handle > 0, "{label} handle");
        assert_eq!(res.stats.edges, 1, "{label} edge count");
        assert_eq!(res.stats.wires, 1, "{label} wire count");
    }
}

#[test]
fn keypoint_primitives_build_certified_martensite_edges() {
    let line = keypoint_line([0.0, 0.0, 0.0], [5.0, 2.0, 1.0]).expect("keypoint line");
    let arc = keypoint_arc_three_point([4.0, 0.0, 0.0], [0.0, 4.0, 0.0], [-4.0, 0.0, 0.0])
        .expect("keypoint arc");
    let circle = keypoint_circle([1.0, -1.0, 2.0], [0.0, 0.0, 1.0], 3.5).expect("keypoint circle");
    let ellipse = keypoint_ellipse([0.0, 0.0, 0.0], [5.0, 0.0, 0.0], [0.0, 2.5, 0.0])
        .expect("keypoint ellipse");

    let mut reg = TransientBrepRegistry::new();
    for (label, curve) in [
        ("line", &line),
        ("arc", &arc),
        ("circle", &circle),
        ("ellipse", &ellipse),
    ] {
        let body = curve.to_brep_body_model();
        let res = reg
            .create_from_model_definition(&body)
            .unwrap_or_else(|e| panic!("keypoint {label} failed: {e}"));
        assert!(
            res.issues.is_none(),
            "keypoint {label} issues: {:?}",
            res.issues
        );
        assert!(res.handle > 0, "keypoint {label} handle");
        assert_eq!(res.stats.edges, 1, "keypoint {label} edge count");
        assert_eq!(res.stats.wires, 1, "keypoint {label} wire count");
    }
}

#[test]
fn class_a_blend_curve_chain_builds_certified_martensite_edges() {
    let curve_a = NurbsCurve3D::from_cvs(
        3,
        vec![
            [-6.0, 0.0, 0.0],
            [-4.0, 1.5, 0.3],
            [-2.0, 2.0, 0.6],
            [0.0, 1.0, 0.2],
        ],
        None,
    )
    .expect("curve_a");
    let curve_b = NurbsCurve3D::from_cvs(
        3,
        vec![
            [5.0, -0.5, -0.4],
            [7.0, -1.8, -0.1],
            [9.5, -1.0, 0.5],
            [12.0, 0.5, 0.8],
        ],
        None,
    )
    .expect("curve_b");

    let spec = BlendCurveSpec {
        start: BlendEndpointState::from_curve_start(&curve_a, CurveEnd::End).expect("start"),
        end: BlendEndpointState::from_curve_end(&curve_b, CurveEnd::Start).expect("end"),
        continuity_a: ContinuityOrder::G3CurvatureRate,
        continuity_b: ContinuityOrder::G3CurvatureRate,
        scale_a: 1.0,
        scale_b: 1.0,
    };
    let blend = spec.build().expect("g3 blend");
    assert_eq!(blend.degree, 7);

    let tol = ClassAContinuityTolerances::default();
    let ja = measure_curve_junction_continuity(&curve_a, CurveEnd::End, &blend, CurveEnd::Start);
    let jb = measure_curve_junction_continuity(&blend, CurveEnd::End, &curve_b, CurveEnd::Start);
    assert!(ja.satisfies(ContinuityOrder::G3CurvatureRate, tol));
    assert!(jb.satisfies(ContinuityOrder::G3CurvatureRate, tol));

    let body = BrepBodyModel {
        solid: false,
        vertices: vec![
            BrepVertexModel {
                position: curve_a.eval(0.0).to_vec(),
                associative_id: 0,
            },
            BrepVertexModel {
                position: curve_a.eval(1.0).to_vec(),
                associative_id: 0,
            },
            BrepVertexModel {
                position: curve_b.eval(0.0).to_vec(),
                associative_id: 0,
            },
            BrepVertexModel {
                position: curve_b.eval(1.0).to_vec(),
                associative_id: 0,
            },
        ],
        edges: vec![
            BrepEdgeModel {
                curve: curve_a.to_brep_curve_definition(),
                start_vertex: 0,
                end_vertex: 1,
                associative_id: 0,
            },
            BrepEdgeModel {
                curve: blend.to_brep_curve_definition(),
                start_vertex: 1,
                end_vertex: 2,
                associative_id: 0,
            },
            BrepEdgeModel {
                curve: curve_b.to_brep_curve_definition(),
                start_vertex: 2,
                end_vertex: 3,
                associative_id: 0,
            },
        ],
        faces: Vec::new(),
        lumps: vec![BrepLumpModel {
            shells: Vec::new(),
            wires: vec![BrepWireModel {
                edges: vec![0, 1, 2],
            }],
        }],
    };

    let mut reg = TransientBrepRegistry::new();
    let res = reg
        .create_from_model_definition(&body)
        .expect("g3 blend chain body");
    assert!(res.issues.is_none(), "issues: {:?}", res.issues);
    assert!(res.handle > 0);
    assert_eq!(res.stats.edges, 3);
    assert_eq!(res.stats.wires, 1);
}
