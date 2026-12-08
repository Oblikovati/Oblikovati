// SPDX-License-Identifier: GPL-2.0-only
use super::*;

#[test]
fn repair_bodies_full_in_memory_box_lifecycle_diagnostics_and_patch_preview() {
    let doc: DocumentGuid = "00000000-0000-4000-8000-000000004902".parse().unwrap();
    let mut snap = empty_snapshot();
    let (sk, sel) = rect_sketch([0.0, 0.0], [4.0, 3.0]);
    snap.sketches
        .add(DocumentSketchId(1), "Box", SketchPlane::xy(), sk)
        .unwrap();
    snap.sketches = snap
        .solve_document_sketches(Default::default(), || false)
        .candidate;

    let mut history = TestHistory::new(snap, RecipeIdAllocator::default()).unwrap();
    let tok = history.begin("Box").unwrap();
    let box_id = history
        .create_sketch_prism(
            &tok,
            "Extrusion1",
            prism_def(1, sel, DatumLength::Constant(2.0)),
        )
        .unwrap();
    history.commit(&tok, false).unwrap();

    // Diagnostics, face lookup, normal arrow, and boundary patch preview on NamedSolid::Prism
    let prism = eval_body(&history, doc, box_id);
    let body_key = prism.body_reference_key(&history, doc).unwrap().to_vec();
    let p_diag = prism.diagnose_repair_errors().unwrap();
    assert!(
        p_diag.is_closed_solid
            && p_diag.face_orientation_issues == 0
            && p_diag.flipped_face_indices.is_empty()
    );
    let p_faces = prism.face_reference_keys(&history, doc).unwrap();
    let p_top = top_face_idx(&prism, &history, doc);
    assert_eq!(
        prism
            .repair_face_index_of_key(&history, doc, &p_faces[p_top])
            .unwrap(),
        p_top
    );
    assert!(
        prism
            .repair_face_index_of_key(&history, doc, b"bad")
            .is_err()
    );
    assert!(
        prism
            .repair_face_normal_arrow(&history, doc, &p_faces[p_top])
            .unwrap()
            .normal[2]
            > 0.99
    );
    assert!(prism.repair_face_normal_arrow_by_index(99).is_err());
    let opts = PrismMeshOptions {
        chord_error: 0.01,
        angular_error: 0.1,
    };
    assert!(
        !prism
            .repair_boundary_patch_triangles(&history, doc, &top_edges(&prism, &history, doc), opts)
            .unwrap()
            .is_empty()
    );

    let initial = RepairBodiesDefinition::from_recipe(RepairBodiesRecipe {
        version: 1,
        source_body: body_key,
        source_name: "Extrusion1".into(),
        operations: vec![],
        status: RepairBodyStatus::Unchecked,
    })
    .unwrap();
    let tok = history.begin("Repair").unwrap();
    let rid = history
        .edit(&tok, |s, ids| {
            s.create_repair_bodies("Repair1", initial.clone(), ids)
        })
        .unwrap();
    history.commit(&tok, false).unwrap();

    // Unstitch -> open shell -> ReverseNormalFace -> HealErrors on open shell
    let unstitched = initial
        .with_operation(
            RepairBodyOperation::UnstitchFaces {
                face_indices: vec![p_top],
            },
            RepairBodyStatus::Unchecked,
        )
        .unwrap();
    let shell = apply_repair(&mut history, doc, rid, unstitched.clone());
    assert!(shell.is_surface() && !shell.diagnose_repair_errors().unwrap().is_closed_solid);

    let shell_healed_def = unstitched
        .with_operation(
            RepairBodyOperation::ReverseNormalFace { face_index: p_top },
            RepairBodyStatus::Warning {
                orientation_issues: 4,
            },
        )
        .unwrap()
        .with_operation(
            RepairBodyOperation::HealErrors {
                allowable_change_cm: 0.001,
            },
            RepairBodyStatus::Valid,
        )
        .unwrap();
    let shell_healed = apply_repair(&mut history, doc, rid, shell_healed_def.clone());
    assert!(
        shell_healed.is_surface()
            && shell_healed
                .diagnose_repair_errors()
                .unwrap()
                .face_orientation_issues
                == 0
    );

    // Stitch -> watertight solid -> ReverseNormalFace (4 issues) -> HealErrors (0 issues)
    let stitched = shell_healed_def
        .with_operation(
            RepairBodyOperation::StitchBody {
                tolerance_cm: 0.01,
                result_name: "BaseBox".into(),
            },
            RepairBodyStatus::Valid,
        )
        .unwrap();
    let solid = apply_repair(&mut history, doc, rid, stitched.clone());
    assert!(!solid.is_surface());
    let top = top_face_idx(&solid, &history, doc);
    let arrow0 = solid.repair_face_normal_arrow_by_index(top).unwrap();

    let flipped = stitched
        .with_operation(
            RepairBodyOperation::ReverseNormalFace { face_index: top },
            RepairBodyStatus::Warning {
                orientation_issues: 4,
            },
        )
        .unwrap();
    let flipped_body = apply_repair(&mut history, doc, rid, flipped.clone());
    assert!(
        dot3(
            arrow0.normal,
            flipped_body
                .repair_face_normal_arrow_by_index(top)
                .unwrap()
                .normal
        ) < -0.99
    );
    let f_diag = flipped_body.diagnose_repair_errors().unwrap();
    assert_eq!(
        (f_diag.face_orientation_issues, f_diag.flipped_face_indices),
        (4, vec![top])
    );

    let healed = flipped
        .with_operation(
            RepairBodyOperation::HealErrors {
                allowable_change_cm: 0.001,
            },
            RepairBodyStatus::Valid,
        )
        .unwrap();
    let healed_body = apply_repair(&mut history, doc, rid, healed.clone());
    assert_eq!(
        healed_body
            .diagnose_repair_errors()
            .unwrap()
            .face_orientation_issues,
        0
    );
    assert!(
        dot3(
            arrow0.normal,
            healed_body
                .repair_face_normal_arrow_by_index(top)
                .unwrap()
                .normal
        ) > 0.99
    );

    // ReverseNormalLump -> 0 coedge issues, inverted normals -> HealErrors restores positive volume
    let lump = healed
        .with_operation(
            RepairBodyOperation::ReverseNormalLump,
            RepairBodyStatus::Unchecked,
        )
        .unwrap();
    let lump_body = apply_repair(&mut history, doc, rid, lump.clone());
    assert_eq!(
        lump_body
            .diagnose_repair_errors()
            .unwrap()
            .face_orientation_issues,
        0
    );
    assert!(
        dot3(
            arrow0.normal,
            lump_body
                .repair_face_normal_arrow_by_index(top)
                .unwrap()
                .normal
        ) < -0.99
    );
    let final_body = apply_repair(
        &mut history,
        doc,
        rid,
        lump.with_operation(
            RepairBodyOperation::HealErrors {
                allowable_change_cm: 0.001,
            },
            RepairBodyStatus::Valid,
        )
        .unwrap(),
    );
    let fkey = final_body.body_reference_key(&history, doc).unwrap();
    assert!(
        (final_body
            .physical_properties(&history, doc, fkey)
            .unwrap()
            .geometry
            .volume
            - 24.0)
            .abs()
            < 1e-4
    );

    // Boundary Patch preview on Derived body + error branches (1 edge, disconnected, bogus key)
    let edges = top_edges(&final_body, &history, doc);
    assert_eq!(edges.len(), 4);
    assert!(
        !final_body
            .repair_boundary_patch_triangles(&history, doc, &edges, opts)
            .unwrap()
            .is_empty()
    );
    assert!(
        final_body
            .repair_boundary_patch_triangles(&history, doc, &edges[..1], opts)
            .is_err()
    );
    assert!(
        final_body
            .repair_boundary_patch_triangles(
                &history,
                doc,
                &[b"bad".to_vec(), edges[0].clone()],
                opts
            )
            .is_err()
    );
    let opposite: Vec<Vec<u8>> = edges
        .iter()
        .filter(|k| {
            final_body
                .resolve_straight_edge(&history, doc, k)
                .is_ok_and(|ax| ax.direction()[0].abs() > 0.9)
        })
        .cloned()
        .collect();
    assert!(
        opposite.len() == 2
            && final_body
                .repair_boundary_patch_triangles(&history, doc, &opposite, opts)
                .is_err()
    );

    // Out-of-range face index evaluation refusals
    for bad_op in [
        RepairBodyOperation::UnstitchFaces {
            face_indices: vec![99],
        },
        RepairBodyOperation::ReverseNormalFace { face_index: 99 },
    ] {
        let tok = history.begin("Bad Repair").unwrap();
        let def = initial
            .with_operation(bad_op, RepairBodyStatus::Unchecked)
            .unwrap();
        history
            .edit(&tok, |s, _| s.replace_repair_bodies(rid, def))
            .unwrap();
        history.commit(&tok, false).unwrap();
        let mut ev =
            CertifiedNamedSolidEvaluator::with_optional_policy(&history, doc, Some(policy()));
        let res = ev.evaluate_private_candidate(history.snapshot()).unwrap();
        assert!(res.body(rid).is_none());
        assert!(matches!(
            res.health().last().unwrap().status,
            FeatureEvaluationStatus::Failed(_)
        ));
    }
}

pub(super) fn build_loft_snapshot() -> (PartEvalSnapshot, FeatureId) {
    let mut snap = empty_snapshot();
    let wp_id = FeatureId(1);
    let wp_def = PartFeatureDefinition::Offset {
        base: WorkPlaneReference::Origin(WorkPlaneOrigin::XY),
        distance: DatumLength::Constant(3.0),
    };
    snap.work_geometry
        .append(AuthoredFeature::new(
            wp_id,
            "PlaneZ3",
            wp_def.clone(),
            wp_def.reads(),
        ))
        .unwrap();
    let circle_sk = |base: u64, r| {
        let mut s = Sketch2D::default();
        s.add_point(SketchEntityId(base + 1), [0.0, 0.0]).unwrap();
        s.add_fix_constraint(base + 1, SketchEntityId(base + 1), [0.0, 0.0])
            .unwrap();
        s.add_circle(SketchEntityId(base + 2), SketchEntityId(base + 1), r)
            .unwrap();
        s
    };
    snap.sketches
        .add(
            DocumentSketchId(1),
            "Base",
            SketchPlane::xy(),
            circle_sk(100, 2.0),
        )
        .unwrap();
    snap.sketches
        .add_on_work_plane(DocumentSketchId(2), "Top", wp_id, circle_sk(200, 1.0))
        .unwrap();

    let mut s3 = Sketch2D::default();
    s3.add_point(SketchEntityId(301), [0.0, 0.0]).unwrap();
    s3.add_point(SketchEntityId(302), [0.0, 3.0]).unwrap();
    s3.add_fix_constraint(301, SketchEntityId(301), [0.0, 0.0])
        .unwrap();
    s3.add_fix_constraint(302, SketchEntityId(302), [0.0, 3.0])
        .unwrap();
    s3.add_line(
        SketchEntityId(303),
        [SketchEntityId(301), SketchEntityId(302)],
    )
    .unwrap();
    let xz = SketchPlane::new(
        [0.0; 3],
        [1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0],
        SketchPlaneOptions::default(),
    )
    .unwrap();
    snap.sketches
        .add(DocumentSketchId(3), "Guide", xz, s3)
        .unwrap();
    snap.sketches = snap
        .solve_document_sketches(Default::default(), || false)
        .candidate;
    (snap, wp_id)
}
