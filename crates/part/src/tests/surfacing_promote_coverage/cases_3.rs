// SPDX-License-Identifier: GPL-2.0-only
use super::*;

#[test]
fn surfacing_inputs_resolve_chains_parameters_and_end_to_end_evaluation() {
    let doc: DocumentGuid = "00000000-0000-4000-8000-000000005102".parse().unwrap();
    let mut snap = empty_snapshot();
    snap.parameters
        .insert_expression(1, "offDist", oblikovati_api::types::USER_PARAM, "2 cm")
        .unwrap();
    snap.parameters
        .insert_expression(2, "draftAng", oblikovati_api::types::USER_PARAM, "15 deg")
        .unwrap();
    add_rich_2d_and_3d_sketches(&mut snap);

    // Offset YZ plane at x = 2 cuts cleanly through BasePlane (x in [0, 4], y in [0, 4], z = 0)
    let wp_id = append_feat(
        &mut snap,
        1,
        "PlaneX2",
        PartFeatureDefinition::Offset {
            base: WorkPlaneReference::Origin(WorkPlaneOrigin::YZ),
            distance: DatumLength::Constant(2.0),
        },
    );
    assert_eq!(
        resolve_work_plane_ref(&snap, &SurfacingGeometryRef::work_plane("XY Plane"))
            .unwrap()
            .1,
        [0.0, 0.0, 1.0]
    );
    assert_eq!(
        resolve_work_plane_ref(&snap, &SurfacingGeometryRef::work_plane("YZ"))
            .unwrap()
            .1,
        [1.0, 0.0, 0.0]
    );
    assert_eq!(
        resolve_work_plane_ref(&snap, &SurfacingGeometryRef::work_plane("XZ Plane"))
            .unwrap()
            .1,
        [0.0, 1.0, 0.0]
    );
    assert!(
        (resolve_work_plane_ref(&snap, &SurfacingGeometryRef::work_plane("PlaneX2"))
            .unwrap()
            .0[0]
            - 2.0)
            .abs()
            < 1e-9
    );
    assert!(
        (resolve_work_plane_ref(
            &snap,
            &SurfacingGeometryRef::WorkPlane {
                plane: "Renamed".into(),
                feature_id: Some(wp_id)
            }
        )
        .unwrap()
        .0[0]
            - 2.0)
            .abs()
            < 1e-9
    );
    assert!(resolve_work_plane_ref(&snap, &SurfacingGeometryRef::work_plane("Missing")).is_err());
    assert!(
        resolve_work_plane_ref(&snap, &SurfacingGeometryRef::surface_body("PlaneX2", 0)).is_err()
    );

    // Chain: PrimitivePlane -> RebuildSurface (in-place) -> TrimSurface (in-place by PlaneX2) + Curve3D
    let plane_id = append_feat(
        &mut snap,
        2,
        "BasePlane",
        PartFeatureDefinition::Surfacing(Box::new(
            SurfacingFeatureDefinition::new(SurfacingOperation::PrimitivePlane {
                origin: [0.0; 3],
                u_axis: [1.0, 0.0, 0.0],
                v_axis: [0.0, 1.0, 0.0],
                width: 4.0,
                height: 4.0,
                degree: None,
                spans: None,
            })
            .unwrap(),
        )),
    );
    let rebuild_def = SurfacingFeatureDefinition::new_with_refs(
        SurfacingOperation::RebuildSurface {
            base_surface: sample_patch(0.0),
            u_degree: 3,
            v_degree: 3,
            u_spans: 2,
            v_spans: 2,
            non_rational: false,
            max_deviation: None,
        },
        SurfacingInputRefs {
            body_refs: vec![SurfacingGeometryRef::surface_body("BasePlane", 0)],
            ..Default::default()
        },
    )
    .unwrap()
    .with_bound_ids(&snap);
    assert_eq!(
        (
            rebuild_def.in_place_target_feature_id(),
            rebuild_def.in_place_target_feature_name()
        ),
        (Some(plane_id), Some("BasePlane"))
    );
    let rebuild_id = append_feat(
        &mut snap,
        3,
        "Rebuild1",
        PartFeatureDefinition::Surfacing(Box::new(rebuild_def)),
    );

    let trim_def = SurfacingFeatureDefinition::new_with_refs(
        SurfacingOperation::TrimSurface {
            base_surface: sample_patch(0.0),
            base_body: None,
            tool: SurfaceTrimTool::Plane {
                origin: [2.0, 0.0, 0.0],
                normal: [1.0, 0.0, 0.0],
            },
            keep: TrimKeepRegion::KeepInside,
            regions: Default::default(),
        },
        SurfacingInputRefs {
            body_refs: vec![SurfacingGeometryRef::surface_body("BasePlane", 0)],
            face_refs: vec![SurfacingGeometryRef::work_plane("PlaneX2")],
            ..Default::default()
        },
    )
    .unwrap()
    .with_bound_ids(&snap);
    let trim_id = append_feat(
        &mut snap,
        4,
        "Trim1",
        PartFeatureDefinition::Surfacing(Box::new(trim_def)),
    );

    let _curve_id = append_feat(
        &mut snap,
        5,
        "CurveFeat",
        PartFeatureDefinition::Surfacing(Box::new(
            SurfacingFeatureDefinition::new(SurfacingOperation::Curve3D {
                kind: SurfacingCurveKind::CvCurve,
                curve: NurbsCurve3D::line([0.0, 0.0, 2.0], [4.0, 0.0, 2.0]),
            })
            .unwrap(),
        )),
    );

    // Resolve surface chain + ModelEdge on Curve3D and BasePlane boundary edges
    let base_ref = SurfacingGeometryRef::surface_body("BasePlane", 0);
    assert_eq!(
        resolve_surface_body_ref_before(&snap, &base_ref, Some(rebuild_id))
            .unwrap()
            .0
            .u_degree,
        1
    );
    assert_eq!(
        resolve_surface_body_ref_before(&snap, &base_ref, Some(trim_id))
            .unwrap()
            .0
            .u_degree,
        3
    );
    assert!(
        resolve_surface_body_ref(&snap, &base_ref)
            .unwrap()
            .1
            .is_some()
    );
    assert!(resolve_surface_ref(&snap, &base_ref).is_ok());
    assert!(
        resolve_surface_body_ref(&snap, &SurfacingGeometryRef::surface_body("Missing", 0)).is_err()
    );
    assert!(resolve_surface_body_ref(&snap, &SurfacingGeometryRef::work_plane("XY")).is_err());

    let mc = resolve_curve_ref(&snap, &SurfacingGeometryRef::model_edge("CurveFeat", 0)).unwrap();
    assert!((mc.eval(0.5)[2] - 2.0).abs() < 1e-6);
    for edge_idx in 0..4 {
        assert!(
            resolve_curve_ref_before(
                &snap,
                &SurfacingGeometryRef::model_edge("BasePlane", edge_idx),
                Some(rebuild_id)
            )
            .is_ok()
        );
    }

    // Associative SurfaceOffset, AlignSurface (2nd ref = slave), Skin, SectionCurve, and parameter expressions
    let off_def = SurfacingFeatureDefinition::new_with_refs(
        SurfacingOperation::SurfaceOffset {
            base_surface: sample_patch(5.0),
            base_body: None,
            distance: 0.5,
            recipe: Default::default(),
        },
        SurfacingInputRefs {
            body_refs: vec![SurfacingGeometryRef::surface_body("BasePlane", 0)],
            parameter_expressions: BTreeMap::from([("distance".into(), "offDist".into())]),
            ..Default::default()
        },
    )
    .unwrap()
    .with_bound_ids(&snap);
    assert!(
        off_def.in_place_target_feature_id().is_none()
            && off_def.in_place_target_feature_name().is_none()
    );
    let off_reads = off_def.reads();
    assert!(
        off_reads
            .keys()
            .contains(&FeatureReadKey::Feature(plane_id))
            && off_reads.keys().contains(&FeatureReadKey::Parameter(1))
    );
    assert!(
        matches!(off_def.resolve_with_snapshot(&snap, None).unwrap(), SurfacingOperation::SurfaceOffset { distance, .. } if (distance - 2.0).abs() < 1e-6)
    );

    let align_def = SurfacingFeatureDefinition::new_with_refs(
        SurfacingOperation::AlignSurface {
            master_surface: sample_patch(0.0),
            master_edge: SurfaceBoundaryEdge::UMax,
            slave_surface: sample_patch(1.0),
            slave_edge: SurfaceBoundaryEdge::UMin,
            continuity: ContinuityOrder::G1Tangent,
            gap: None,
            options: None,
        },
        SurfacingInputRefs {
            body_refs: vec![
                SurfacingGeometryRef::surface_body("BasePlane", 0),
                SurfacingGeometryRef::surface_body("Trim1", 0),
            ],
            ..Default::default()
        },
    )
    .unwrap()
    .with_bound_ids(&snap);
    assert!(
        align_def.in_place_target_feature_id() == Some(trim_id)
            && align_def.resolve_with_snapshot(&snap, None).is_ok()
    );

    let skin_def = SurfacingFeatureDefinition::new_with_refs(
        SurfacingOperation::Skin {
            sections: vec![
                NurbsCurve3D::line([0.0; 3], [1.0, 0.0, 0.0]),
                NurbsCurve3D::line([0.0, 1.0, 0.0], [1.0, 1.0, 0.0]),
            ],
            options: Some(SkinOptions::default()),
        },
        SurfacingInputRefs {
            sketch_curve_refs: vec![
                SurfacingGeometryRef::sketch_curve("Rich2D", Some(0)),
                SurfacingGeometryRef::sketch_curve("Rich2D", Some(1)),
            ],
            parameter_expressions: BTreeMap::from([("crown".into(), "offDist".into())]),
            ..Default::default()
        },
    )
    .unwrap()
    .with_bound_ids(&snap);
    assert!(skin_def.reads().keys().contains(&FeatureReadKey::Sketch(1)));
    if let SurfacingOperation::Skin { options, .. } =
        skin_def.resolve_with_snapshot(&snap, None).unwrap()
    {
        assert_eq!(options.unwrap().crown, SkinCrownMode::Absolute(2.0));
    }

    let sec_def = SurfacingFeatureDefinition::new_with_refs(
        SurfacingOperation::Curve3D {
            kind: SurfacingCurveKind::SectionCurve,
            curve: NurbsCurve3D::line([0.0; 3], [1.0, 0.0, 0.0]),
        },
        SurfacingInputRefs {
            body_refs: vec![SurfacingGeometryRef::surface_body("BasePlane", 0)],
            face_refs: vec![SurfacingGeometryRef::work_plane("PlaneX2")],
            ..Default::default()
        },
    )
    .unwrap();
    assert!(
        sec_def
            .resolve_with_snapshot(&snap, Some(rebuild_id))
            .is_ok()
    );

    let mut flange_op = SurfacingOperation::Flange {
        spec: Box::new(FlangeSpec {
            base_surface: sample_patch(0.0),
            edge: SurfaceEdgeSide::VMax,
            direction: FlangeDirection::PullDirection([0.0, 0.0, 1.0]),
            draft_angle_deg: 0.0,
            length: 1.0,
            crown: 0.0,
            flip: false,
            iso_at: None,
        }),
    };
    apply_parameter_expressions(
        &mut flange_op,
        &BTreeMap::from([
            ("length".into(), "offDist".into()),
            ("draftAngle".into(), "draftAng".into()),
            ("crown".into(), "0.5 cm".into()),
        ]),
        &snap.parameters,
    )
    .unwrap();
    if let SurfacingOperation::Flange { spec } = flange_op {
        assert!(
            (spec.length - 2.0).abs() < 1e-6
                && (spec.draft_angle_deg - 15.0).abs() < 1e-6
                && (spec.crown - 0.5).abs() < 1e-6
        );
    }
    let mut ext_op = SurfacingOperation::ExtendSurface {
        base_surface: sample_patch(0.0),
        edge: SurfaceBoundaryEdge::UMax,
        distance: None,
        percent: None,
        mode: ExtendMode::Linear,
        merge: false,
    };
    apply_parameter_expressions(
        &mut ext_op,
        &BTreeMap::from([("percent".into(), "0.25".into())]),
        &snap.parameters,
    )
    .unwrap();
    assert!(
        matches!(ext_op, SurfacingOperation::ExtendSurface { percent: Some(p), distance: None, .. } if (p - 0.25).abs() < 1e-9)
    );
    let mut def_op = SurfacingOperation::DeformSurface {
        kind: SurfacingDeformKind::Bend,
        base_surface: sample_patch(0.0),
        magnitude: 1.0,
        axis: 0,
        axis_origin: None,
        range_min: 0.0,
        range_max: 1.0,
        lattice_counts: None,
    };
    apply_parameter_expressions(
        &mut def_op,
        &BTreeMap::from([("magnitude".into(), "offDist".into())]),
        &snap.parameters,
    )
    .unwrap();
    assert!(
        matches!(def_op, SurfacingOperation::DeformSurface { magnitude, .. } if (magnitude - 2.0).abs() < 1e-6)
    );
    assert!(
        apply_parameter_expressions(
            &mut def_op,
            &BTreeMap::from([("magnitude".into(), "unknownParam".into())]),
            &snap.parameters
        )
        .is_err()
    );

    let mut history = TestHistory::new(snap, RecipeIdAllocator::default()).unwrap();
    let tok = history.begin("Associative Offset").unwrap();
    let off_id = history
        .edit(&tok, |s, ids| {
            s.create_surfacing_feature("Offset1", off_def, ids)
        })
        .unwrap();
    history.commit(&tok, false).unwrap();
    let pol = PrismResolutionPolicy::Fixed(PrismResolution {
        version: 1,
        weld: 1e-7,
        sew: 1e-7,
        angular: 1e-9,
        display_chordal: 0.01,
        display_angular: 0.1,
        maximum_tolerance: 1e-4,
    });
    let mut ev = CertifiedNamedSolidEvaluator::with_optional_policy(&history, doc, Some(pol));
    assert!(
        ev.evaluate_private_candidate(history.snapshot())
            .unwrap()
            .body(off_id)
            .unwrap()
            .is_surface()
    );
}
