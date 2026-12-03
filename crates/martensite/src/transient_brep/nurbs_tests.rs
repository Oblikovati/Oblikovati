// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for explicit NURBS B-Rep construction and expanded-knot compression (#4246).

use super::{TransientBrepRegistry, nurbs::compress_expanded_knots};
use oblikovati_model::feature::non_parametric_base::{
    BrepBodyModel, BrepCurveModel, BrepEdgeModel, BrepEdgeUseModel, BrepFaceModel, BrepLoopModel,
    BrepLumpModel, BrepShellModel, BrepSurfaceModel, BrepVertexModel, BrepWireModel,
    BsplineCurve2dModel, BsplineCurveModel, BsplinePoint2, BsplinePoint3, BsplineSurfaceModel,
};

fn p3(x: f64, y: f64, z: f64) -> BsplinePoint3 {
    BsplinePoint3 { x, y, z }
}

fn p2(x: f64, y: f64) -> BsplinePoint2 {
    BsplinePoint2 { x, y }
}

fn bicubic_crown_surface() -> BsplineSurfaceModel {
    BsplineSurfaceModel {
        degree_u: 3,
        degree_v: 3,
        poles_u: 4,
        poles_v: 4,
        poles: vec![
            p3(0.0, 0.0, 0.0),
            p3(0.0, 3.333, 0.5),
            p3(0.0, 6.667, 0.5),
            p3(0.0, 10.0, 0.0),
            p3(3.333, 0.0, 0.4),
            p3(3.333, 3.333, 1.0),
            p3(3.333, 6.667, 1.0),
            p3(3.333, 10.0, 0.4),
            p3(6.667, 0.0, 0.4),
            p3(6.667, 3.333, 1.0),
            p3(6.667, 6.667, 1.0),
            p3(6.667, 10.0, 0.4),
            p3(10.0, 0.0, 0.0),
            p3(10.0, 3.333, 0.5),
            p3(10.0, 6.667, 0.5),
            p3(10.0, 10.0, 0.0),
        ],
        weights: None,
        knots_u: vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0],
        knots_v: vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0],
        periodic_u: false,
        periodic_v: false,
    }
}

#[test]
fn compress_knots_handles_clamped_multi_knot_and_periodic() {
    let (u, m) =
        compress_expanded_knots(&[0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3, 4, false, "t")
            .expect("clamped cubic");
    assert_eq!(u, vec![0.0, 1.0]);
    assert_eq!(m, vec![4, 4]);

    let (u2, m2) = compress_expanded_knots(
        &[0.0, 0.0, 0.0, 0.5, 0.5, 1.0, 1.0, 1.0],
        2,
        5,
        false,
        "multi",
    )
    .expect("multi-knot quadratic");
    assert_eq!(u2, vec![0.0, 0.5, 1.0]);
    assert_eq!(m2, vec![3, 2, 3]);

    let (up, mp) = compress_expanded_knots(&[0.0, 0.2, 0.4, 0.6, 0.8, 1.0], 3, 5, true, "periodic")
        .expect("periodic cubic");
    assert_eq!(up.len(), 6);
    assert_eq!(mp, vec![1, 1, 1, 1, 1, 1]);
}

#[test]
fn compress_knots_rejects_invalid_vectors() {
    assert!(compress_expanded_knots(&[0.0, 1.0, 0.5, 1.0], 1, 2, false, "dec").is_err());
    assert!(compress_expanded_knots(&[0.0, 0.0, 1.0], 1, 2, false, "len").is_err());
    assert!(compress_expanded_knots(&[0.0, 0.0, 1.0, 1.0], 0, 2, false, "deg").is_err());
}

#[test]
fn untrimmed_bicubic_patch_and_free_3d_nurbs_curve_build_and_store_definition() {
    let def = BrepBodyModel {
        solid: false,
        vertices: vec![
            BrepVertexModel {
                position: vec![0.0, -2.0, 0.0],
                associative_id: 0,
            },
            BrepVertexModel {
                position: vec![10.0, -2.0, 0.0],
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
                        p3(3.333, -1.0, 0.0),
                        p3(6.667, -3.0, 0.0),
                        p3(10.0, -2.0, 0.0),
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
                bspline: Some(bicubic_crown_surface()),
                ..Default::default()
            },
            ..Default::default()
        }],
        lumps: vec![BrepLumpModel {
            shells: vec![BrepShellModel { faces: vec![0] }],
            wires: vec![BrepWireModel { edges: vec![0] }],
        }],
    };
    let mut reg = TransientBrepRegistry::new();
    let res = reg.create_from_model_definition(&def).expect("create");
    assert!(res.issues.is_none());
    assert!(res.handle > 0);
    assert_eq!(res.stats.faces, 1);
    assert!(res.stats.edges >= 5);
    assert_eq!(reg.definition_for_handle(res.handle).expect("stored"), &def);
}

#[test]
fn rational_and_periodic_nurbs_surfaces_build_cleanly() {
    let mut rational = bicubic_crown_surface();
    rational.weights = Some(vec![
        1.0, 1.2, 1.2, 1.0, 1.2, 2.0, 2.0, 1.2, 1.2, 2.0, 2.0, 1.2, 1.0, 1.2, 1.2, 1.0,
    ]);
    let def_rat = BrepBodyModel {
        faces: vec![BrepFaceModel {
            surface: BrepSurfaceModel {
                kind: "bspline".into(),
                bspline: Some(rational),
                ..Default::default()
            },
            ..Default::default()
        }],
        ..Default::default()
    };
    let mut reg = TransientBrepRegistry::new();
    let r1 = reg
        .create_from_model_definition(&def_rat)
        .expect("rational");
    assert!(r1.issues.is_none());
    assert_eq!(r1.stats.faces, 1);

    // Periodic in U (5 poles around a circle, degree 3) x linear in V (2 poles, degree 1).
    let mut poles = Vec::new();
    for i in 0..5 {
        let theta = 2.0 * std::f64::consts::PI * (i as f64) / 5.0;
        poles.push(p3(2.0 * theta.cos(), 2.0 * theta.sin(), 0.0));
        poles.push(p3(2.0 * theta.cos(), 2.0 * theta.sin(), 4.0));
    }
    let periodic_surf = BsplineSurfaceModel {
        degree_u: 3,
        degree_v: 1,
        poles_u: 5,
        poles_v: 2,
        poles,
        weights: None,
        knots_u: vec![0.0, 0.2, 0.4, 0.6, 0.8, 1.0],
        knots_v: vec![0.0, 0.0, 1.0, 1.0],
        periodic_u: true,
        periodic_v: false,
    };
    let def_per = BrepBodyModel {
        faces: vec![BrepFaceModel {
            surface: BrepSurfaceModel {
                kind: "bspline".into(),
                bspline: Some(periodic_surf),
                ..Default::default()
            },
            ..Default::default()
        }],
        ..Default::default()
    };
    let r2 = reg
        .create_from_model_definition(&def_per)
        .expect("periodic");
    assert!(r2.issues.is_none());
    assert_eq!(r2.stats.faces, 1);
}

#[test]
fn trimmed_nurbs_face_with_pcurves_builds_cleanly() {
    let seg2d = |a: BsplinePoint2, b: BsplinePoint2| BsplineCurve2dModel {
        degree: 1,
        poles: vec![a, b],
        weights: None,
        knots: vec![0.0, 0.0, 1.0, 1.0],
        periodic: false,
    };
    let def = BrepBodyModel {
        faces: vec![BrepFaceModel {
            surface: BrepSurfaceModel {
                kind: "bspline".into(),
                bspline: Some(bicubic_crown_surface()),
                ..Default::default()
            },
            loops: vec![BrepLoopModel {
                uses: vec![
                    BrepEdgeUseModel {
                        edge: 0,
                        opposed: false,
                        pcurve: Some(seg2d(p2(0.2, 0.2), p2(0.8, 0.2))),
                    },
                    BrepEdgeUseModel {
                        edge: 0,
                        opposed: false,
                        pcurve: Some(seg2d(p2(0.8, 0.2), p2(0.8, 0.8))),
                    },
                    BrepEdgeUseModel {
                        edge: 0,
                        opposed: false,
                        pcurve: Some(seg2d(p2(0.8, 0.8), p2(0.2, 0.8))),
                    },
                    BrepEdgeUseModel {
                        edge: 0,
                        opposed: false,
                        pcurve: Some(seg2d(p2(0.2, 0.8), p2(0.2, 0.2))),
                    },
                ],
            }],
            ..Default::default()
        }],
        ..Default::default()
    };
    let mut reg = TransientBrepRegistry::new();
    let res = reg
        .create_from_model_definition(&def)
        .expect("trimmed pcurve face");
    assert!(res.issues.is_none());
    assert_eq!(res.stats.faces, 1);
    assert_eq!(res.stats.edges, 4);
}

#[test]
fn invalid_weights_report_validation_issue() {
    let mut bad = bicubic_crown_surface();
    bad.weights = Some(vec![0.0; 16]);
    let def = BrepBodyModel {
        faces: vec![BrepFaceModel {
            surface: BrepSurfaceModel {
                kind: "bspline".into(),
                bspline: Some(bad),
                ..Default::default()
            },
            ..Default::default()
        }],
        ..Default::default()
    };
    let mut reg = TransientBrepRegistry::new();
    let res = reg.create_from_model_definition(&def).expect("validate");
    assert_eq!(res.handle, 0);
    assert!(res.issues.is_some());
}

#[test]
fn adjacent_untrimmed_nurbs_patches_in_one_shell_stitch_shared_edge() {
    let patch_a = bicubic_crown_surface();
    let mut patch_b = bicubic_crown_surface();
    for p in &mut patch_b.poles {
        p.x += 10.0;
    }
    let def = BrepBodyModel {
        faces: vec![
            BrepFaceModel {
                surface: BrepSurfaceModel {
                    kind: "bspline".into(),
                    bspline: Some(patch_a),
                    ..Default::default()
                },
                ..Default::default()
            },
            BrepFaceModel {
                surface: BrepSurfaceModel {
                    kind: "bspline".into(),
                    bspline: Some(patch_b),
                    ..Default::default()
                },
                ..Default::default()
            },
        ],
        lumps: vec![BrepLumpModel {
            shells: vec![BrepShellModel { faces: vec![0, 1] }],
            wires: vec![],
        }],
        ..Default::default()
    };
    let mut reg = TransientBrepRegistry::new();
    let res = reg.create_from_model_definition(&def).expect("stitched");
    assert!(res.issues.is_none());
    assert!(res.handle > 0);
    assert_eq!(res.stats.faces, 2, "expected 2 faces: {:?}", res.stats);
    assert_eq!(
        res.stats.shells, 1,
        "expected 1 stitched shell: {:?}",
        res.stats
    );
    assert_eq!(
        res.stats.edges, 7,
        "expected 7 unique edges (1 shared boundary): {:?}",
        res.stats
    );
    assert_eq!(
        res.stats.vertices, 6,
        "expected 6 unique vertices: {:?}",
        res.stats
    );
}

#[test]
fn open_curves_on_surface_build_as_exact_free_wires_and_validate() {
    let cos_diag = BsplineCurve2dModel {
        degree: 2,
        poles: vec![p2(0.1, 0.2), p2(0.5, 0.6), p2(0.9, 0.8)],
        weights: None,
        knots: vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
        periodic: false,
    };
    let cos_cross = BsplineCurve2dModel {
        degree: 1,
        poles: vec![p2(0.2, 0.8), p2(0.8, 0.2)],
        weights: None,
        knots: vec![0.0, 0.0, 1.0, 1.0],
        periodic: false,
    };
    let def = BrepBodyModel {
        faces: vec![BrepFaceModel {
            surface: BrepSurfaceModel {
                kind: "bspline".into(),
                bspline: Some(bicubic_crown_surface()),
                ..Default::default()
            },
            curves_on_surface: vec![cos_diag.clone(), cos_cross],
            ..Default::default()
        }],
        lumps: vec![BrepLumpModel {
            shells: vec![BrepShellModel { faces: vec![0] }],
            wires: vec![],
        }],
        ..Default::default()
    };
    let mut reg = TransientBrepRegistry::new();
    let res = reg.create_from_model_definition(&def).expect("cos body");
    assert!(res.issues.is_none());
    assert!(res.handle > 0);
    assert_eq!(res.stats.faces, 1);
    assert_eq!(
        res.stats.wires, 2,
        "expected 2 free COS wires: {:?}",
        res.stats
    );
    assert_eq!(
        res.stats.edges, 6,
        "expected 4 natural boundary + 2 COS edges: {:?}",
        res.stats
    );

    // Reject curvesOnSurface on non-bspline (analytic plane) face.
    let bad_plane = BrepBodyModel {
        faces: vec![BrepFaceModel {
            surface: BrepSurfaceModel {
                kind: "plane".into(),
                origin: Some(vec![0.0, 0.0, 0.0]),
                normal: Some(vec![0.0, 0.0, 1.0]),
                ..Default::default()
            },
            curves_on_surface: vec![cos_diag],
            ..Default::default()
        }],
        ..Default::default()
    };
    let res_bad = reg
        .create_from_model_definition(&bad_plane)
        .expect("validate plane cos");
    assert_eq!(res_bad.handle, 0);
    let issues = res_bad.issues.expect("expected validation issue");
    assert!(
        issues.iter().any(|i| i.path == "faces[0].curvesOnSurface"),
        "expected curvesOnSurface issue: {issues:?}"
    );
}
