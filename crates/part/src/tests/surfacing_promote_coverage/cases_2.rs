// SPDX-License-Identifier: GPL-2.0-only
use super::*;

#[test]
fn promote_prism_revolve_loft_sweep_boundary_patch_ruled_and_stitch() {
    let doc: DocumentGuid = "00000000-0000-4000-8000-000000005101".parse().unwrap();
    let mut snap = empty_snapshot();
    add_rich_2d_and_3d_sketches(&mut snap);

    let mut s2 = Sketch2D::default();
    for (id, p) in [
        (201, [1.0, 0.0]),
        (202, [3.0, 0.0]),
        (203, [3.0, 2.0]),
        (204, [1.0, 2.0]),
        (205, [0.0, 0.0]),
        (206, [0.0, 3.0]),
    ] {
        s2.add_point(SketchEntityId(id), p).unwrap();
        s2.add_fix_constraint(id, SketchEntityId(id), p).unwrap();
    }
    s2.add_line(
        SketchEntityId(210),
        [SketchEntityId(201), SketchEntityId(202)],
    )
    .unwrap();
    s2.add_line(
        SketchEntityId(211),
        [SketchEntityId(204), SketchEntityId(203)],
    )
    .unwrap();
    s2.add_line(
        SketchEntityId(212),
        [SketchEntityId(201), SketchEntityId(204)],
    )
    .unwrap();
    s2.add_line(
        SketchEntityId(213),
        [SketchEntityId(202), SketchEntityId(203)],
    )
    .unwrap();
    s2.add_line(
        SketchEntityId(214),
        [SketchEntityId(205), SketchEntityId(206)],
    )
    .unwrap();
    s2.set_line_centerline(SketchEntityId(214), true).unwrap();
    s2.add_circle(SketchEntityId(215), SketchEntityId(201), 1.5)
        .unwrap();
    snap.sketches
        .add(DocumentSketchId(2), "RectSk", SketchPlane::xy(), s2)
        .unwrap();

    let mut s3 = Sketch2D::default();
    s3.add_point(SketchEntityId(301), [1.0, 0.0]).unwrap();
    s3.add_fix_constraint(301, SketchEntityId(301), [1.0, 0.0])
        .unwrap();
    s3.add_circle(SketchEntityId(302), SketchEntityId(301), 1.0)
        .unwrap();
    let z3 = SketchPlane::new(
        [0.0, 0.0, 3.0],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        SketchPlaneOptions::default(),
    )
    .unwrap();
    snap.sketches
        .add(DocumentSketchId(3), "TopCirc", z3, s3)
        .unwrap();

    let mut s4 = Sketch2D::default();
    s4.add_point(SketchEntityId(401), [2.5, 0.0]).unwrap();
    s4.add_point(SketchEntityId(402), [2.5, 4.0]).unwrap();
    s4.add_fix_constraint(401, SketchEntityId(401), [2.5, 0.0])
        .unwrap();
    s4.add_fix_constraint(402, SketchEntityId(402), [2.5, 4.0])
        .unwrap();
    s4.add_line(
        SketchEntityId(403),
        [SketchEntityId(401), SketchEntityId(402)],
    )
    .unwrap();
    snap.sketches
        .add(DocumentSketchId(4), "Path2D", SketchPlane::xz(), s4)
        .unwrap();
    snap.sketches = snap
        .solve_document_sketches(Default::default(), || false)
        .candidate;

    let rect_sel = SketchPrismSelection {
        outer: [210, 213, 211, 212]
            .into_iter()
            .zip([false, false, true, true])
            .map(|(id, reversed)| SketchDirectedCurve {
                curve: SketchEntityId(id),
                reversed,
            })
            .collect(),
        holes: vec![],
    };
    let circ_sel = SketchPrismSelection {
        outer: vec![SketchDirectedCurve {
            curve: SketchEntityId(215),
            reversed: false,
        }],
        holes: vec![],
    };

    // 1. SketchPrism (Symmetric -> z in [-1, 1], side + start cap + end cap + out-of-range)
    let p_def = SketchPrismDefinition::new(
        DocumentSketchId(2),
        rect_sel.clone(),
        [
            DatumLength::Constant(0.0),
            DatumLength::Constant(0.0),
            DatumLength::Constant(2.0),
        ],
    )
    .unwrap()
    .with_direction(SketchPrismDirection::Symmetric)
    .unwrap();
    let p_id = append_feat(
        &mut snap,
        1,
        "Prism1",
        PartFeatureDefinition::SketchPrism(Box::new(p_def)),
    );
    let p_rec = snap.work_geometry.get(p_id).unwrap().clone();
    let (side, _) = promote_feature_face(&snap, &p_rec, 2, None).unwrap();
    assert!(
        (side.eval(0.5, 0.0)[2] + 1.0).abs() < 1e-6 && (side.eval(0.5, 1.0)[2] - 1.0).abs() < 1e-6
    );
    let (cap0, _) = promote_feature_face(&snap, &p_rec, 4, None).unwrap();
    let (cap1, _) = promote_feature_face(&snap, &p_rec, 5, None).unwrap();
    assert!((cap1.eval(0.5, 0.5)[2] - cap0.eval(0.5, 0.5)[2] - 2.0).abs() < 1e-6);
    assert!(promote_feature_face(&snap, &p_rec, 6, None).is_err());

    // 2. SketchRevolve (Negative & Full turn + out-of-range)
    let r_neg = SketchRevolveDefinition::new(
        DocumentSketchId(2),
        rect_sel,
        DatumAngle::constant(FRAC_PI_2).unwrap(),
    )
    .unwrap()
    .with_axis(SketchEntityId(214))
    .unwrap()
    .with_direction(SketchRevolveDirection::Negative);
    let r_id = append_feat(
        &mut snap,
        2,
        "RevNeg",
        PartFeatureDefinition::SketchRevolve(Box::new(r_neg.clone())),
    );
    let r_rec = snap.work_geometry.get(r_id).unwrap().clone();
    assert!(
        promote_feature_face(&snap, &r_rec, 2, None).is_ok()
            && promote_feature_face(&snap, &r_rec, 9, None).is_err()
    );
    let r_full = append_feat(
        &mut snap,
        3,
        "RevFull",
        PartFeatureDefinition::SketchRevolve(Box::new(r_neg.with_full_turn())),
    );
    assert!(promote_feature_face(&snap, snap.work_geometry.get(r_full).unwrap(), 0, None).is_ok());

    // 3. SketchLoft + 4. SketchSweep (Planar + Spatial 3D)
    let loft_def = SketchLoftDefinition::new([
        SketchLoftSection {
            sketch: DocumentSketchId(2),
            circle: SketchEntityId(215),
        },
        SketchLoftSection {
            sketch: DocumentSketchId(3),
            circle: SketchEntityId(302),
        },
    ])
    .unwrap();
    let l_id = append_feat(
        &mut snap,
        4,
        "Loft1",
        PartFeatureDefinition::SketchLoft(Box::new(loft_def)),
    );
    assert!(
        (promote_feature_face(&snap, snap.work_geometry.get(l_id).unwrap(), 0, None)
            .unwrap()
            .0
            .eval(0.0, 0.5)[2]
            - 1.5)
            .abs()
            < 1e-3
    );

    let sw_p = SketchSweepDefinition::new(
        DocumentSketchId(2),
        circ_sel.clone(),
        DocumentSketchId(4),
        vec![SketchDirectedCurve {
            curve: SketchEntityId(403),
            reversed: false,
        }],
    )
    .unwrap();
    let sw_p_id = append_feat(
        &mut snap,
        5,
        "SweepPlanar",
        PartFeatureDefinition::SketchSweep(Box::new(sw_p)),
    );
    let sw_p_rec = snap.work_geometry.get(sw_p_id).unwrap().clone();
    promote_feature_face(&snap, &sw_p_rec, 0, None).unwrap();
    assert!(promote_feature_face(&snap, &sw_p_rec, 2, None).is_err());

    let sw_s = SketchSweepDefinition::new(
        DocumentSketchId(2),
        circ_sel,
        DocumentSketchId(10),
        vec![SketchDirectedCurve {
            curve: SketchEntityId(110),
            reversed: false,
        }],
    )
    .unwrap();
    let sw_s_id = append_feat(
        &mut snap,
        6,
        "SweepSpatial",
        PartFeatureDefinition::SketchSweep(Box::new(sw_s)),
    );
    assert!(promote_feature_face(&snap, snap.work_geometry.get(sw_s_id).unwrap(), 0, None).is_ok());

    // 5. BoundaryPatch (4 curves Coons, 2 curves Skin, 1 closed circle SetPlanar)
    let mk_bp = |edges: Vec<u64>| {
        BoundaryPatchDefinition::from_recipe(BoundaryPatchRecipe {
            version: 1,
            automatic_edge_chain: true,
            guide_rails: vec![],
            edge_sets: vec![BoundaryEdgeSet {
                edges: edges
                    .into_iter()
                    .map(|e| BoundaryCurveRef::SketchCurve {
                        sketch: DocumentSketchId(2),
                        entity: SketchEntityId(e),
                    })
                    .collect(),
                condition: BoundaryCondition::Free,
                weight: 1.0,
            }],
            require_planar: false,
        })
        .unwrap()
    };
    let bp4 = append_feat(
        &mut snap,
        7,
        "BP4",
        PartFeatureDefinition::BoundaryPatch(Box::new(mk_bp(vec![210, 211, 212, 213]))),
    );
    let bp2 = append_feat(
        &mut snap,
        8,
        "BP2",
        PartFeatureDefinition::BoundaryPatch(Box::new(mk_bp(vec![210, 211]))),
    );
    let bp1 = append_feat(
        &mut snap,
        9,
        "BP1",
        PartFeatureDefinition::BoundaryPatch(Box::new(mk_bp(vec![215]))),
    );
    assert!(
        promote_feature_face(&snap, snap.work_geometry.get(bp4).unwrap(), 0, None)
            .unwrap()
            .1
            .is_none()
    );
    assert!(
        promote_feature_face(&snap, snap.work_geometry.get(bp2).unwrap(), 0, None)
            .unwrap()
            .1
            .is_none()
    );
    assert!(
        promote_feature_face(&snap, snap.work_geometry.get(bp1).unwrap(), 0, None)
            .unwrap()
            .1
            .is_some()
    );

    // 6. RuledSurface (flip=false & flip=true) and Stitch (multi-face Freeform + BP4 + out-of-range)
    let mk_ruled = |flip| {
        RuledSurfaceDefinition::from_recipe(RuledSurfaceRecipe {
            version: 1,
            target_body: body_key(doc, bp4),
            edges: vec![edge_key(doc, bp4, 1)],
            ruled_type: RuledSurfaceType::Normal,
            distance: 2.0,
            angle_deg: 0.0,
            flip,
            automatic_edge_chain: false,
            vector: None,
        })
        .unwrap()
    };
    let ru_pos = append_feat(
        &mut snap,
        10,
        "RuledPos",
        PartFeatureDefinition::RuledSurface(Box::new(mk_ruled(false))),
    );
    let ru_neg = append_feat(
        &mut snap,
        11,
        "RuledNeg",
        PartFeatureDefinition::RuledSurface(Box::new(mk_ruled(true))),
    );
    // Only the evaluation knows the geometry of a ruled surface (#4432).
    for ruled in [ru_pos, ru_neg] {
        let record = snap.work_geometry.get(ruled).unwrap();
        let refused = promote_feature_face(&snap, record, 0, Some(ruled)).unwrap_err();
        assert!(refused.contains("expected a computed body"), "{refused}");
    }

    let ff_id = append_feat(
        &mut snap,
        12,
        "FFPlane",
        PartFeatureDefinition::Freeform(Box::new(
            FreeformDefinition::from_recipe(FreeformRecipe {
                version: crate::feature::freeform::FORM_VERSION,
                finished: true,
                primitives: vec![FreeformPrimitive::Plane(FreeformPlaneSpec::default())],
                thickens: vec![],
            })
            .unwrap(),
        )),
    );
    let ff_face_count =
        resolve_surface_body_ref(&snap, &SurfacingGeometryRef::surface_body("FFPlane", 0))
            .unwrap()
            .1
            .unwrap()
            .faces
            .len();
    assert!(ff_face_count >= 4);
    let stitch_def = StitchDefinition::from_recipe(StitchRecipe {
        version: 1,
        surfaces: vec![body_key(doc, ff_id), body_key(doc, bp4)],
        maintain_as_surface: true,
        maximum_tolerance_mm: 0.1,
        show_edge_conditions: false,
        show_near_tangent: false,
        options: Default::default(),
    })
    .unwrap();
    let st_id = append_feat(
        &mut snap,
        13,
        "Stitch1",
        PartFeatureDefinition::Stitch(Box::new(stitch_def)),
    );
    let st_rec = snap.work_geometry.get(st_id).unwrap().clone();
    assert!(promote_feature_face(&snap, &st_rec, 0, Some(st_id)).is_ok());
    assert!(promote_feature_face(&snap, &st_rec, 1, Some(st_id)).is_ok());
    assert!(promote_feature_face(&snap, &st_rec, ff_face_count, Some(st_id)).is_ok());
    assert!(promote_feature_face(&snap, &st_rec, ff_face_count + 1, Some(st_id)).is_err());
}
