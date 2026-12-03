// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for NURBS CV manipulation, proportional falloff, hull moves, and weight edits (#4249).

use super::cv_edit::{
    CvMoveMode, CvWeightEdit, CvWeightTarget, ProportionalFalloff, ProportionalFalloffConfig,
    move_curve_cv, move_hull_column, move_hull_row, move_surface_cv,
};
use crate::feature::non_parametric_base::{
    BrepBodyModel, BrepCurveModel, BrepEdgeModel, BrepFaceModel, BrepSurfaceModel, BrepVertexModel,
    BsplineCurveModel, BsplinePoint3, BsplineSurfaceModel,
};

fn p3(x: f64, y: f64, z: f64) -> BsplinePoint3 {
    BsplinePoint3 { x, y, z }
}

fn flat_bicubic_body() -> BrepBodyModel {
    let mut poles = Vec::with_capacity(16);
    for iu in 0..4 {
        for iv in 0..4 {
            poles.push(p3(iu as f64 * 2.0, iv as f64 * 2.0, 0.0));
        }
    }
    BrepBodyModel {
        vertices: vec![
            BrepVertexModel {
                position: vec![0.0, -2.0, 0.0],
                associative_id: 0,
            },
            BrepVertexModel {
                position: vec![6.0, -2.0, 0.0],
                associative_id: 0,
            },
        ],
        edges: vec![BrepEdgeModel {
            start_vertex: 0,
            end_vertex: 1,
            associative_id: 0,
            curve: BrepCurveModel {
                kind: "bspline".into(),
                bspline: Some(BsplineCurveModel {
                    degree: 3,
                    poles: vec![
                        p3(0.0, -2.0, 0.0),
                        p3(2.0, -2.0, 0.0),
                        p3(4.0, -2.0, 0.0),
                        p3(6.0, -2.0, 0.0),
                    ],
                    weights: None,
                    knots: vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0],
                    periodic: false,
                }),
                ..Default::default()
            },
        }],
        faces: vec![BrepFaceModel {
            surface: BrepSurfaceModel {
                kind: "bspline".into(),
                bspline: Some(BsplineSurfaceModel {
                    degree_u: 3,
                    degree_v: 3,
                    poles_u: 4,
                    poles_v: 4,
                    poles,
                    weights: None,
                    knots_u: vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0],
                    knots_v: vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0],
                    periodic_u: false,
                    periodic_v: false,
                }),
                ..Default::default()
            },
            ..Default::default()
        }],
        ..Default::default()
    }
}

#[test]
fn move_surface_cv_xyz_nuv_and_slide_preserve_knots_and_degrees() {
    let body = flat_bicubic_body();
    let moved_nuv =
        move_surface_cv(&body, 0, 1, 1, CvMoveMode::Nuv, [1.5, 0.25, -0.5], None).unwrap();
    let surf = moved_nuv.faces[0].surface.bspline.as_ref().unwrap();
    let p = surf.poles[5]; // (1, 1)
    assert!((p.x - 2.25).abs() < 1e-12);
    assert!((p.y - 1.5).abs() < 1e-12);
    assert!((p.z - 1.5).abs() < 1e-12);
    assert_eq!(
        surf.knots_u,
        body.faces[0].surface.bspline.as_ref().unwrap().knots_u
    );
    assert_eq!(surf.degree_u, 3);

    let slid = move_surface_cv(&body, 0, 1, 1, CvMoveMode::Slide, [0.5, -0.25, 0.0], None).unwrap();
    let sp = slid.faces[0].surface.bspline.as_ref().unwrap().poles[5];
    assert!((sp.x - 2.5).abs() < 1e-12);
    assert!((sp.y - 1.75).abs() < 1e-12);
}

#[test]
fn proportional_falloff_curves_and_hull_moves_work() {
    assert!((ProportionalFalloff::Linear.weight(2.0, 4.0) - 0.5).abs() < 1e-12);
    assert!((ProportionalFalloff::Smooth.weight(2.0, 4.0) - 0.5).abs() < 1e-12);
    assert!((ProportionalFalloff::Bell.weight(2.0, 4.0) - 0.5).abs() < 1e-12);
    assert_eq!(ProportionalFalloff::Bell.weight(5.0, 4.0), 0.0);

    let body = flat_bicubic_body();
    let cfg = ProportionalFalloffConfig {
        radius: 4.0,
        falloff: ProportionalFalloff::Linear,
    };
    let edited =
        move_surface_cv(&body, 0, 1, 1, CvMoveMode::Xyz, [0.0, 0.0, 2.0], Some(cfg)).unwrap();
    let poles = &edited.faces[0].surface.bspline.as_ref().unwrap().poles;
    assert!((poles[5].z - 2.0).abs() < 1e-12);
    assert!((poles[1].z - 1.0).abs() < 1e-12);
    assert!((poles[15].z - 0.0).abs() < 1e-12);

    let row_moved = move_hull_row(&body, 0, 2, CvMoveMode::Xyz, [0.0, 0.0, 1.0], None).unwrap();
    for v in 0..4 {
        assert!(
            (row_moved.faces[0].surface.bspline.as_ref().unwrap().poles[2 * 4 + v].z - 1.0).abs()
                < 1e-12
        );
    }
    let col_moved = move_hull_column(&body, 0, 3, CvMoveMode::Xyz, [0.0, 0.0, -0.5], None).unwrap();
    for u in 0..4 {
        assert!(
            (col_moved.faces[0].surface.bspline.as_ref().unwrap().poles[u * 4 + 3].z + 0.5).abs()
                < 1e-12
        );
    }
}

#[test]
fn move_curve_cv_and_weight_edit_validate_and_sync_endpoints() {
    let body = flat_bicubic_body();
    let moved = move_curve_cv(&body, 0, 0, CvMoveMode::Xyz, [0.0, 1.0, 0.5], None).unwrap();
    assert_eq!(moved.vertices[0].position, vec![0.0, -1.0, 0.5]);
    let weighted = CvWeightEdit {
        target: CvWeightTarget::SurfaceCv {
            face_index: 0,
            u_index: 1,
            v_index: 2,
        },
        weight: 2.5,
    }
    .apply(&body)
    .unwrap();
    let weights = weighted.faces[0]
        .surface
        .bspline
        .as_ref()
        .unwrap()
        .weights
        .as_ref()
        .unwrap();
    assert_eq!(weights.len(), 16);
    assert_eq!(weights[6], 2.5);
    assert_eq!(weights[0], 1.0);
    assert!(
        CvWeightEdit {
            target: CvWeightTarget::CurveCv {
                edge_index: 0,
                cv_index: 0
            },
            weight: 0.0
        }
        .apply(&body)
        .is_err()
    );
}
