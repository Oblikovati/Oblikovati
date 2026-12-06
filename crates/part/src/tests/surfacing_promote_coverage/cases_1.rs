// SPDX-License-Identifier: GPL-2.0-only
use super::*;

#[test]
fn sketch_curves_2d_and_3d_extraction_and_extrude_curve_promotion() {
    let mut snap = empty_snapshot();
    add_rich_2d_and_3d_sketches(&mut snap);

    let c_line = resolve_curve_ref(
        &snap,
        &SurfacingGeometryRef::sketch_curve("Rich2D", Some(0)),
    )
    .unwrap();
    assert!(
        vec3::dist(c_line.eval(0.0), [0.0; 3]) < 1e-9
            && vec3::dist(c_line.eval(1.0), [4.0, 0.0, 0.0]) < 1e-9
    );
    let c_spline = resolve_curve_ref(
        &snap,
        &SurfacingGeometryRef::sketch_curve("Rich2D", Some(1)),
    )
    .unwrap();
    assert!(
        vec3::dist(c_spline.eval(0.0), [0.0, 1.0, 0.0]) < 1e-9
            && vec3::dist(c_spline.eval(1.0), [4.0, 1.0, 0.0]) < 1e-9
    );
    let c_ccw = resolve_curve_ref(
        &snap,
        &SurfacingGeometryRef::sketch_curve("Rich2D", Some(2)),
    )
    .unwrap();
    assert!(
        (vec3::norm(c_ccw.eval(0.5)) - 2.0).abs() < 1e-6
            && c_ccw.eval(0.5)[0] > 0.0
            && c_ccw.eval(0.5)[1] > 0.0
    );
    let c_cw = resolve_curve_ref(
        &snap,
        &SurfacingGeometryRef::sketch_curve("Rich2D", Some(3)),
    )
    .unwrap();
    assert!((vec3::norm(c_cw.eval(0.5)) - 2.0).abs() < 1e-6 && c_cw.eval(0.5)[0] < 0.0);
    let c_circ = resolve_curve_ref(
        &snap,
        &SurfacingGeometryRef::sketch_curve("Rich2D", Some(4)),
    )
    .unwrap();
    for i in 0..=8 {
        assert!((vec3::dist(c_circ.eval(i as f64 / 8.0), [5.0, 5.0, 0.0]) - 1.5).abs() < 1e-6);
    }
    assert!(
        resolve_curve_ref(
            &snap,
            &SurfacingGeometryRef::sketch_curve("Rich2D", Some(9))
        )
        .is_err()
    );

    // 3D SpatialSketch extraction by sketch_id and by name
    for (idx, expected_r, center) in [(2, 2.0, [0.0, 0.0, 1.0]), (3, 1.5, [0.0, 0.0, 3.0])] {
        let r = SurfacingGeometryRef::SketchCurve {
            sketch: "Renamed".into(),
            sketch_id: Some(DocumentSketchId(10)),
            entity_index: Some(idx),
            reference_key: None,
        };
        assert!(
            (vec3::dist(resolve_curve_ref(&snap, &r).unwrap().eval(0.5), center) - expected_r)
                .abs()
                < 1e-6
        );
    }
    assert!(
        resolve_curve_ref(
            &snap,
            &SurfacingGeometryRef::sketch_curve("Spatial3D", Some(0))
        )
        .is_ok()
    );
    assert!(
        resolve_curve_ref(
            &snap,
            &SurfacingGeometryRef::sketch_curve("Spatial3D", Some(1))
        )
        .is_ok()
    );
    assert!(
        resolve_curve_ref(
            &snap,
            &SurfacingGeometryRef::sketch_curve("Spatial3D", Some(9))
        )
        .is_err()
    );
    assert!(
        resolve_curve_ref(
            &snap,
            &SurfacingGeometryRef::sketch_curve("Missing", Some(0))
        )
        .is_err()
    );
    assert!(resolve_curve_ref(&snap, &SurfacingGeometryRef::work_plane("XY")).is_err());

    // extrude_curve_to_nurbs_patch (rational circle with weights + zero displacement refusal)
    let cyl_patch = extrude_curve_to_nurbs_patch(&c_circ, [0.0, 0.0, 3.0]).unwrap();
    let mid = cyl_patch.eval(0.25, 0.5);
    assert!((mid[2] - 1.5).abs() < 1e-6 && ((mid[0] - 5.0).hypot(mid[1] - 5.0) - 1.5).abs() < 1e-6);
    assert!(extrude_curve_to_nurbs_patch(&c_line, [0.0; 3]).is_err());
}

#[test]
fn promote_non_parametric_base_and_all_freeform_primitives() {
    let mut snap = empty_snapshot();
    let wp_id = append_feat(
        &mut snap,
        1,
        "OffsetZ2",
        PartFeatureDefinition::Offset {
            base: WorkPlaneReference::Origin(WorkPlaneOrigin::XY),
            distance: DatumLength::Constant(2.0),
        },
    );

    let bs_model = sample_patch(1.0).to_brep_body_model().faces[0]
        .surface
        .bspline
        .clone()
        .unwrap();
    let mk_face = |surface, loops| BrepFaceModel {
        surface,
        loops,
        ..Default::default()
    };
    let npb_body = BrepBodyModel {
        solid: false,
        vertices: vec![
            BrepVertexModel {
                position: vec![0.0, 0.0, 0.0],
                associative_id: 1,
            },
            BrepVertexModel {
                position: vec![4.0, 3.0, 5.0],
                associative_id: 2,
            },
        ],
        faces: vec![
            mk_face(
                BrepSurfaceModel {
                    kind: "plane".into(),
                    origin: Some(vec![0.0, 0.0, 1.0]),
                    normal: Some(vec![0.0, 0.0, 1.0]),
                    ..Default::default()
                },
                vec![],
            ),
            mk_face(
                BrepSurfaceModel {
                    kind: "cylinder".into(),
                    origin: Some(vec![0.0; 3]),
                    axis: Some(vec![0.0, 0.0, 1.0]),
                    radius: 2.0,
                    ..Default::default()
                },
                vec![],
            ),
            mk_face(
                BrepSurfaceModel {
                    kind: "cone".into(),
                    origin: Some(vec![0.0; 3]),
                    axis: Some(vec![0.0, 0.0, 1.0]),
                    radius: 2.0,
                    half_angle: 0.2,
                    ..Default::default()
                },
                vec![],
            ),
            mk_face(
                BrepSurfaceModel {
                    kind: "sphere".into(),
                    origin: Some(vec![1.0, 2.0, 3.0]),
                    radius: 1.5,
                    ..Default::default()
                },
                vec![],
            ),
            mk_face(
                BrepSurfaceModel {
                    kind: "torus".into(),
                    origin: Some(vec![0.0; 3]),
                    axis: Some(vec![0.0, 0.0, 1.0]),
                    major_radius: 4.0,
                    minor_radius: 1.0,
                    ..Default::default()
                },
                vec![],
            ),
            mk_face(
                BrepSurfaceModel {
                    kind: "bspline".into(),
                    bspline: Some(bs_model.clone()),
                    ..Default::default()
                },
                vec![],
            ),
            mk_face(
                BrepSurfaceModel {
                    kind: "hyperboloid".into(),
                    ..Default::default()
                },
                vec![],
            ),
        ],
        ..Default::default()
    };
    let npb_id = append_feat(
        &mut snap,
        2,
        "BaseAnalytic",
        PartFeatureDefinition::NonParametricBase(Box::new(
            NonParametricBaseDefinition::new(npb_body, NonParametricBaseOutputType::Surface)
                .unwrap(),
        )),
    );
    let npb_rec = snap.work_geometry.get(npb_id).unwrap().clone();
    for idx in 0..6 {
        let (patch, body) = promote_feature_face(&snap, &npb_rec, idx, None).unwrap();
        assert!((vec3::norm(patch.normal(0.5, 0.5).unwrap()) - 1.0).abs() < 1e-4 && body.is_none());
    }
    assert!(promote_feature_face(&snap, &npb_rec, 6, None).is_err());
    assert!(promote_feature_face(&snap, &npb_rec, 99, None).is_err());

    // Trimmed bspline NonParametricBase returns Some(BrepBodyModel)
    let trimmed_npb = BrepBodyModel {
        faces: vec![mk_face(
            BrepSurfaceModel {
                kind: "bspline".into(),
                bspline: Some(bs_model),
                ..Default::default()
            },
            vec![BrepLoopModel::default()],
        )],
        ..Default::default()
    };
    let t_id = append_feat(
        &mut snap,
        3,
        "TrimmedNpb",
        PartFeatureDefinition::NonParametricBase(Box::new(
            NonParametricBaseDefinition::new(trimmed_npb, NonParametricBaseOutputType::Surface)
                .unwrap(),
        )),
    );
    assert!(
        promote_feature_face(&snap, snap.work_geometry.get(t_id).unwrap(), 0, None)
            .unwrap()
            .1
            .is_some()
    );

    // All 6 Freeform primitives (OneSide + Symmetric + Feature WorkPlane)
    let ff_cases = [
        FreeformPrimitive::Box(FreeformBoxSpec {
            plane: WorkPlaneReference::Feature(wp_id),
            direction: FreeformBoxDirection::OneSide,
            length_faces: 3,
            width_faces: 3,
            height_faces: 3,
            ..Default::default()
        }),
        FreeformPrimitive::Box(FreeformBoxSpec {
            direction: FreeformBoxDirection::Symmetric,
            length_faces: 3,
            width_faces: 3,
            height_faces: 3,
            ..Default::default()
        }),
        FreeformPrimitive::Sphere(FreeformSphereSpec::default()),
        FreeformPrimitive::Quadball(FreeformQuadballSpec {
            faces: 4,
            ..Default::default()
        }),
        FreeformPrimitive::Cylinder(FreeformCylinderSpec {
            direction: FreeformCylinderDirection::OneSide,
            height_faces: 3,
            ..Default::default()
        }),
        FreeformPrimitive::Cylinder(FreeformCylinderSpec {
            direction: FreeformCylinderDirection::Symmetric,
            height_faces: 3,
            ..Default::default()
        }),
        FreeformPrimitive::Torus(FreeformTorusSpec::default()),
        FreeformPrimitive::Plane(FreeformPlaneSpec {
            length_faces: 4,
            width_faces: 4,
            ..Default::default()
        }),
    ];
    for (i, prim) in ff_cases.into_iter().enumerate() {
        let def = FreeformDefinition::from_recipe(FreeformRecipe {
            version: 1,
            finished: true,
            primitives: vec![prim],
            thickens: vec![],
        })
        .unwrap();
        assert!(!freeform_to_subd_cage(&snap, &def).unwrap().faces.is_empty());
        let fid = append_feat(
            &mut snap,
            10 + i as u64,
            &format!("Form{i}"),
            PartFeatureDefinition::Freeform(Box::new(def)),
        );
        let rec = snap.work_geometry.get(fid).unwrap().clone();
        if matches!(i, 4 | 5) {
            // Single-ring open cylinder cage has boundary-only vertices after 1 CC subdivision.
            assert!(promote_feature_face(&snap, &rec, 0, None).is_err());
            continue;
        }
        let (patch, body) = promote_feature_face(&snap, &rec, 0, None).unwrap();
        assert!(body.is_some() && patch.eval(0.5, 0.5).iter().all(|v| v.is_finite()));
        if i == 0 {
            assert!(
                patch.eval(0.5, 0.5)[2] >= 1.9
                    && promote_feature_face(&snap, &rec, 9999, None).is_err()
            );
        }
    }
    assert!(promote_feature_face(&snap, snap.work_geometry.get(wp_id).unwrap(), 0, None).is_err());
}
