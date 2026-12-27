// SPDX-License-Identifier: GPL-2.0-only
//! Verify Repair Bodies B-rep unstitch, stitch, reverse normal, find errors (4), heal errors (4),
//! boundary patch preview, and v77/v67 recipe round-trip (#3918).
#[allow(unused_imports)]
use crate::tests::harness::TestSnapshotExt as _;
use crate::tests::harness::document_snapshot;

use crate::tests::harness::oblikovati_martensite::{
    CertifiedNamedSolidEvaluator, PrismMeshOptions, PrismResolution, PrismResolutionPolicy,
};
use crate::tests::harness::oblikovati_model::{
    feature::{
        FeatureId, FeatureSequence,
        imported_model::{
            ImportMode, ImportedFileKind, ImportedModelDefinition, ImportedModelRecipe,
            StepImportOptions,
        },
        repair_bodies::{
            RepairBodiesDefinition, RepairBodiesRecipe, RepairBodyOperation, RepairBodyStatus,
        },
    },
    history::DocumentEditHistory,
    identity::{DocumentGuid, RecipeIdAllocator},
};
use std::path::PathBuf;

fn fixture(relative: &str) -> PathBuf {
    PathBuf::from("/mnt/vininas-projects/MCAD-Scenarios").join(relative)
}

fn resolution() -> PrismResolutionPolicy {
    PrismResolutionPolicy::Fixed(PrismResolution {
        version: 1,
        weld: 1e-7,
        sew: 1e-7,
        angular: 1e-9,
        display_chordal: 0.01,
        display_angular: 0.1,
        maximum_tolerance: 1e-4,
    })
}

fn evaluate(
    history: &DocumentEditHistory,
    guid: DocumentGuid,
    feature: FeatureId,
) -> crate::tests::harness::oblikovati_martensite::NamedSolid {
    let mut evaluator =
        CertifiedNamedSolidEvaluator::with_optional_policy(history, guid, Some(resolution()));
    let eval = evaluator
        .evaluate_private_candidate(history.snapshot())
        .expect("evaluate part");
    let health = eval.health().to_vec();
    eval.into_body(feature)
        .unwrap_or_else(|| panic!("expected body for {feature:?}, health={health:?}"))
}

#[test]
fn repair_bodies_full_lifecycle_on_converted_step_solid() {
    let step_path = fixture("fixtures/cad/import/single-solid.stp");
    if !step_path.exists() {
        return;
    }
    let guid: DocumentGuid = "00000000-0000-4000-8000-000000003918".parse().unwrap();
    let mut history = DocumentEditHistory::new(
        document_snapshot::empty_snapshot(),
        RecipeIdAllocator::default(),
    )
    .unwrap();

    // 1. Import converted STEP solid (`Solid1:1`).
    let step_def = ImportedModelDefinition::from_recipe(&ImportedModelRecipe {
        version: 1,
        source_path: step_path.to_string_lossy().into_owned(),
        source_name: "single-solid.stp".into(),
        source_file: None,
        file_kind: ImportedFileKind::Step,
        import_mode: ImportMode::ConvertModel,
        body_names: vec!["Solid1".into()],
        link_suppressed: false,
        link_broken: false,
        unit_scale: 0.1,
        stl_options: None,
        step_options: Some(StepImportOptions::default()),
    })
    .unwrap();
    let token = history.begin("Import STEP").unwrap();
    let import_id = history
        .edit(&token, |snap, ids| {
            snap.create_imported_model("Solid1:1", step_def, ids)
        })
        .unwrap();
    history.commit(&token, false).unwrap();

    let imported_body = evaluate(&history, guid, import_id);
    assert!(!imported_body.is_surface(), "STEP solid must be a solid");
    let source_body_key = imported_body
        .body_reference_key(&history, guid)
        .unwrap()
        .to_vec();

    // Find the 4-edge planar top face (at z = 0 with straight edges).
    let face_keys = imported_body.face_reference_keys(&history, guid).unwrap();
    assert_eq!(face_keys.len(), 6, "single-solid.stp has 6 faces");
    let planar_top_idx = face_keys
        .iter()
        .enumerate()
        .find_map(|(idx, key)| {
            let plane = imported_body.face_plane(&history, guid, key).ok()?;
            (plane.recipe().origin[2].abs() < 1e-4).then_some(idx)
        })
        .expect("expected planar face at z=0 in single-solid.stp");

    // 2. Create `Repaired Geometry1` wrapping `Solid1:1` -> v77 program / v67 source.
    let initial_def = RepairBodiesDefinition::from_recipe(RepairBodiesRecipe {
        version: 1,
        source_body: source_body_key.clone(),
        source_name: "Solid1:1".into(),
        operations: Vec::new(),
        status: RepairBodyStatus::Unchecked,
    })
    .unwrap();
    let token = history.begin("Repair Bodies").unwrap();
    let repair_id = history
        .edit(&token, |snap, ids| {
            snap.create_repair_bodies("Repaired Geometry1", initial_def.clone(), ids)
        })
        .unwrap();
    history.commit(&token, false).unwrap();

    let recipe = history
        .snapshot()
        .work_geometry
        .work_plane_recipe()
        .unwrap();
    assert_eq!(
        recipe.version, 77,
        "Repair Bodies program version must be 77"
    );
    let restored = FeatureSequence::from_work_plane_recipe(&recipe).unwrap();
    assert_eq!(restored.features().len(), 2);

    let initial_body = evaluate(&history, guid, repair_id);
    assert!(!initial_body.is_surface());
    let initial_diag = initial_body.diagnose_repair_errors().unwrap();
    assert_eq!(
        initial_diag.face_orientation_issues, 0,
        "freshly converted STEP solid should have 0 orientation issues"
    );

    // 3. Unstitch one four-edge planar face -> converts to open surface body (`is_surface() == true`).
    let unstitched_def = initial_def
        .with_operation(
            RepairBodyOperation::UnstitchFaces {
                face_indices: vec![planar_top_idx],
            },
            RepairBodyStatus::Unchecked,
        )
        .unwrap();
    let token = history.begin("Unstitch").unwrap();
    history
        .edit(&token, |snap, _| {
            snap.replace_repair_bodies(repair_id, unstitched_def.clone())
        })
        .unwrap();
    history.commit(&token, false).unwrap();
    let unstitched_body = evaluate(&history, guid, repair_id);
    assert!(
        unstitched_body.is_surface(),
        "unstitched repair body must be a surface body"
    );

    // 4. Stitch body -> watertight solid named `Base3` (`is_surface() == false`).
    let stitched_def = unstitched_def
        .with_operation(
            RepairBodyOperation::StitchBody {
                tolerance_cm: 0.01,
                result_name: "Base3".into(),
            },
            RepairBodyStatus::Valid,
        )
        .unwrap();
    assert_eq!(stitched_def.effective_body_name(), "Base3");
    let token = history.begin("Stitch").unwrap();
    history
        .edit(&token, |snap, _| {
            snap.replace_repair_bodies(repair_id, stitched_def.clone())
        })
        .unwrap();
    history.commit(&token, false).unwrap();
    let base3_body = evaluate(&history, guid, repair_id);
    assert!(!base3_body.is_surface(), "stitched Base3 must be a solid");
    assert_eq!(
        base3_body
            .diagnose_repair_errors()
            .unwrap()
            .face_orientation_issues,
        0
    );

    // Find the 4-edge planar face at z=0 on Base3 (index may re-order after sewing).
    let base3_faces = base3_body.face_reference_keys(&history, guid).unwrap();
    let base3_top_idx = base3_faces
        .iter()
        .enumerate()
        .find_map(|(idx, key)| {
            let plane = base3_body.face_plane(&history, guid, key).ok()?;
            (plane.recipe().origin[2].abs() < 1e-4).then_some(idx)
        })
        .expect("expected z=0 planar face on stitched Base3");
    let before_arrow = base3_body
        .repair_face_normal_arrow_by_index(base3_top_idx)
        .unwrap();

    // 5. Reverse Normal once -> arrow reverses and Find Errors reports 4 Face Orientation Issues!
    let reversed_def = stitched_def
        .with_operation(
            RepairBodyOperation::ReverseNormalFace {
                face_index: base3_top_idx,
            },
            RepairBodyStatus::Warning {
                orientation_issues: 4,
            },
        )
        .unwrap();
    let token = history.begin("Reverse Normal").unwrap();
    history
        .edit(&token, |snap, _| {
            snap.replace_repair_bodies(repair_id, reversed_def.clone())
        })
        .unwrap();
    history.commit(&token, false).unwrap();
    let reversed_body = evaluate(&history, guid, repair_id);
    let reversed_arrow = reversed_body
        .repair_face_normal_arrow_by_index(base3_top_idx)
        .unwrap();
    let dot = before_arrow.normal[0] * reversed_arrow.normal[0]
        + before_arrow.normal[1] * reversed_arrow.normal[1]
        + before_arrow.normal[2] * reversed_arrow.normal[2];
    assert!(
        dot < -0.99,
        "expected reversed normal arrow (dot ~ -1.0), got dot={dot}"
    );
    let diag = reversed_body.diagnose_repair_errors().unwrap();
    assert_eq!(
        diag.face_orientation_issues, 4,
        "reversing a 4-edge planar face on Base3 must produce exactly 4 Face Orientation Issues"
    );

    // 6. Heal Errors at allowable change 0.010 mm (0.001 cm) -> fixes all 4 issues!
    let healed_def = reversed_def
        .with_operation(
            RepairBodyOperation::HealErrors {
                allowable_change_cm: 0.001,
            },
            RepairBodyStatus::Valid,
        )
        .unwrap();
    let token = history.begin("Heal Errors").unwrap();
    history
        .edit(&token, |snap, _| {
            snap.replace_repair_bodies(repair_id, healed_def)
        })
        .unwrap();
    history.commit(&token, false).unwrap();
    let healed_body = evaluate(&history, guid, repair_id);
    assert!(!healed_body.is_surface());
    let after_heal = healed_body.diagnose_repair_errors().unwrap();
    assert_eq!(
        after_heal.face_orientation_issues, 0,
        "Heal Errors must fix all 4 Face Orientation Issues"
    );
    let restored_arrow = healed_body
        .repair_face_normal_arrow_by_index(base3_top_idx)
        .unwrap();
    let restored_dot = before_arrow.normal[0] * restored_arrow.normal[0]
        + before_arrow.normal[1] * restored_arrow.normal[1]
        + before_arrow.normal[2] * restored_arrow.normal[2];
    assert!(
        restored_dot > 0.99,
        "Heal Errors must restore original outward face normal"
    );

    // 7. Boundary Patch preview from the two straight edges meeting at (20, -20, 0) mm = (2, -2, 0) cm.
    let edge_keys = healed_body.edge_reference_keys(&history, guid).unwrap();
    let mut meeting_edges = Vec::new();
    for key in &edge_keys {
        if let Ok(axis) = healed_body.resolve_straight_edge(&history, guid, key) {
            let p0 = axis.origin();
            let dir = axis.direction();
            let p1 = [
                p0[0] + dir[0] * 4.0,
                p0[1] + dir[1] * 4.0,
                p0[2] + dir[2] * 4.0,
            ];
            let near_corner = |p: [f64; 3]| {
                ((p[0] - 2.0).powi(2) + (p[1] + 2.0).powi(2) + p[2].powi(2)).sqrt() < 0.05
            };
            if p0[2].abs() < 1e-3 && (near_corner(p0) || near_corner(p1)) {
                meeting_edges.push(key.clone());
            }
        }
    }
    if meeting_edges.len() >= 2 {
        let tris = healed_body
            .repair_boundary_patch_triangles(
                &history,
                guid,
                &meeting_edges[..2],
                PrismMeshOptions {
                    chord_error: 0.01,
                    angular_error: 0.1,
                },
            )
            .expect("boundary patch preview triangles");
        assert!(!tris.is_empty(), "expected non-empty patch preview mesh");
    }
}
