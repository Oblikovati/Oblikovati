// SPDX-License-Identifier: GPL-2.0-only
//! Nested subassembly browser hierarchy and representation evaluation tests (#4428).

use crate::{
    build_box_part,
    parts::{block, face},
    translate_matrix,
    wire_fixture::WireAssembly,
};
use oblikovati_api::{
    types::{Point, SectionPlane, Vector},
    wire::*,
};
use oblikovati_assembly::{
    AssemblyCommandSlice, AssemblyDocument, AssemblyEvaluationService, AssemblySources,
    ComponentSnapshotRegistry, OccurrenceAssetOverride, identity_transform,
};
use oblikovati_foundation::DocumentId;
use oblikovati_part::PrismMeshOptions;
use serde_json::json;
use std::sync::Arc;

#[test]
fn subassemblies_expose_nested_browser_rows_in_evaluation_and_occurrences_query() {
    let box_part = build_box_part(60, 2.0);
    let mut inner_doc = AssemblyDocument::new(DocumentId::new(61).unwrap(), "Inner");
    let _ = inner_doc
        .place_occurrence("Block:1", "box.opd", translate_matrix(1.0, 0.0, 0.0))
        .unwrap();
    let mut inner_reg = ComponentSnapshotRegistry::new();
    inner_reg.insert_part("box.opd", Arc::clone(&box_part));
    let mut eval = AssemblyEvaluationService::new();
    let eval_inner = eval.evaluate_full(&inner_doc, &inner_reg).unwrap();

    let mut middle_doc = AssemblyDocument::new(DocumentId::new(62).unwrap(), "Middle");
    let _ = middle_doc
        .place_occurrence("Inner:1", "inner.opd", identity_transform())
        .unwrap();
    let mut middle_reg = ComponentSnapshotRegistry::new();
    middle_reg.insert_assembly("inner.opd", Arc::clone(&eval_inner));
    let eval_middle = eval.evaluate_full(&middle_doc, &middle_reg).unwrap();

    let mut top_doc = AssemblyDocument::new(DocumentId::new(63).unwrap(), "Top");
    let _ = top_doc
        .place_occurrence("Middle:1", "middle.opd", identity_transform())
        .unwrap();
    let _ = top_doc
        .place_occurrence("Block:7", "box.opd", identity_transform())
        .unwrap();
    let mut top_reg = ComponentSnapshotRegistry::new();
    top_reg.insert_assembly("middle.opd", Arc::clone(&eval_middle));
    top_reg.insert_part("box.opd", Arc::clone(&box_part));

    let eval_top = eval.evaluate_full(&top_doc, &top_reg).unwrap();
    let tree = eval_top.occurrence_tree();
    assert_eq!(tree.len(), 2);
    assert_eq!(tree[0].name, "Middle:1");
    assert!(tree[1].children.is_none(), "part row must have no children");
    let inner_rows = tree[0].children.as_deref().expect("Middle children");
    assert_eq!(inner_rows.len(), 1);
    assert_eq!(inner_rows[0].name, "Inner:1");
    let leaf_rows = inner_rows[0].children.as_deref().expect("Inner children");
    assert_eq!(leaf_rows.len(), 1);
    assert_eq!(leaf_rows[0].name, "Block:1");
    assert!((leaf_rows[0].transform.cells[3] - 1.0).abs() < 1e-9);

    let sources = AssemblySources {
        components: top_reg,
        ..AssemblySources::default()
    };
    let reply = AssemblyCommandSlice::dispatch_query_with_sources(
        &top_doc,
        &sources,
        METHOD_ASSEMBLY_OCCURRENCES,
        "{}",
    )
    .unwrap();
    let listed: OccurrencesResult = serde_json::from_str(&reply).unwrap();
    assert_eq!(listed.occurrences.as_deref().unwrap(), tree);
}

fn coarse_mesh() -> PrismMeshOptions {
    PrismMeshOptions {
        chord_error: 0.05,
        angular_error: 0.25,
    }
}

#[test]
fn design_view_activation_applies_visibility_appearance_and_sections_during_evaluation() {
    let mut assembly = WireAssembly::with_part(block([2.0; 3]), &[[0.0; 3], [10.0, 0.0, 0.0]]);
    assembly
        .document
        .set_occurrence_asset_override(
            1,
            OccurrenceAssetOverride {
                material_id: Some("steel".into()),
                appearance_id: Some("raw".into()),
            },
        )
        .unwrap();
    let base_dv: DesignViewResult =
        assembly.call(METHOD_DESIGN_REPS_CAPTURE, json!({"name": "Default"}));
    let alt_dv: DesignViewResult =
        assembly.call(METHOD_DESIGN_REPS_CAPTURE, json!({"name": "Inspect"}));
    let base_id = base_dv.representation.representation_info.id;
    let alt_id = alt_dv.representation.representation_info.id;
    let _: DesignViewResult = assembly.call(
        METHOD_DESIGN_REPS_SET_VISIBILITY,
        json!({"rep": alt_id, "occurrence": 2, "visible": false}),
    );
    let _: DesignViewResult = assembly.call(
        METHOD_DESIGN_REPS_SET_APPEARANCE,
        json!({"rep": alt_id, "occurrence": 1, "appearanceId": "anodized-red"}),
    );
    let plane = SectionPlane {
        origin: Point {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        },
        normal: Vector {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        },
        flipped: false,
    };
    let _: DesignViewResult = assembly.call(
        METHOD_DESIGN_REPS_ADD_SECTION,
        AddSectionArgs { rep: alt_id, plane },
    );

    let mut eval = AssemblyEvaluationService::new();
    let full_before = eval
        .evaluate_full(&assembly.document, &assembly.sources.components)
        .unwrap();
    let tris_before = full_before.world_display_triangles(coarse_mesh()).unwrap();
    assert!(full_before.section_planes().is_empty());

    let _: DesignViewResult = assembly.call(METHOD_DESIGN_REPS_ACTIVATE, json!({"id": alt_id}));
    let evaluated = eval
        .evaluate_full(&assembly.document, &assembly.sources.components)
        .unwrap();
    assert!(!evaluated.occurrences()[0].hidden);
    assert!(evaluated.occurrences()[1].hidden);
    assert_eq!(
        evaluated.occurrences()[0].asset_override,
        Some(OccurrenceAssetOverride {
            material_id: Some("steel".into()),
            appearance_id: Some("anodized-red".into()),
        })
    );
    assert_eq!(evaluated.section_planes().len(), 1);
    let tris_hidden = evaluated.world_display_triangles(coarse_mesh()).unwrap();
    assert_eq!(tris_hidden.len() * 2, tris_before.len());
    assert!((evaluated.total_volume() - 16.0).abs() < 1e-6);

    // Switching back to Default restores visibility, occurrence appearance, and empty sections.
    let _: DesignViewResult = assembly.call(METHOD_DESIGN_REPS_ACTIVATE, json!({"id": base_id}));
    let restored = eval
        .evaluate_full(&assembly.document, &assembly.sources.components)
        .unwrap();
    assert!(!restored.occurrences()[1].hidden);
    assert_eq!(
        restored.occurrences()[0]
            .asset_override
            .as_ref()
            .and_then(|o| o.appearance_id.as_deref()),
        Some("raw")
    );
    assert!(restored.section_planes().is_empty());
    assert_eq!(
        restored
            .world_display_triangles(coarse_mesh())
            .unwrap()
            .len(),
        tris_before.len()
    );
}

#[test]
fn positional_rep_activation_updates_evaluated_world_transforms_and_flexible_flag() {
    let part = block([1.0; 3]);
    let (top, bottom) = (face(&part, [0.0, 0.0, 1.0]), face(&part, [0.0, 0.0, -1.0]));
    let mut assembly = WireAssembly::with_part(part, &[[0.0; 3], [0.0, 0.0, 4.0]]);
    assembly.document.set_occurrence_grounded(1, true).unwrap();
    let mate = json!({
        "a": {"occurrence": 1, "entity": top},
        "b": {"occurrence": 2, "entity": bottom},
        "offset": 2.0, "solution": "opposed",
    });
    let _: ConstraintResult = assembly.call(METHOD_ASSEMBLY_CONSTRAINTS_ADD_MATE, mate);
    let closed: PositionalResult =
        assembly.call(METHOD_POSITIONAL_REPS_CAPTURE, json!({"name": "Closed"}));
    let open: PositionalResult =
        assembly.call(METHOD_POSITIONAL_REPS_CAPTURE, json!({"name": "Open"}));
    let closed_id = closed.representation.representation_info.id;
    let open_id = open.representation.representation_info.id;
    let _: PositionalResult = assembly.call(
        METHOD_POSITIONAL_REPS_SET_OVERRIDE,
        json!({"rep": open_id, "relationship": 1, "isJoint": false, "value": 7.0}),
    );
    let _: PositionalResult = assembly.call(
        METHOD_POSITIONAL_REPS_SET_FLEXIBLE,
        json!({"rep": open_id, "occurrence": 2, "flexible": true}),
    );

    let mut eval = AssemblyEvaluationService::new();
    let _: PositionalResult =
        assembly.call(METHOD_POSITIONAL_REPS_ACTIVATE, json!({"id": open_id}));
    let eval_open = eval
        .evaluate_full(&assembly.document, &assembly.sources.components)
        .unwrap();
    assert!((eval_open.occurrences()[1].world_transform[11] - 8.0).abs() < 1e-6);
    assert!(assembly.document.find_occurrence(2).unwrap().flexible);

    let _: PositionalResult =
        assembly.call(METHOD_POSITIONAL_REPS_ACTIVATE, json!({"id": closed_id}));
    let eval_closed = eval
        .evaluate_full(&assembly.document, &assembly.sources.components)
        .unwrap();
    assert!((eval_closed.occurrences()[1].world_transform[11] - 3.0).abs() < 1e-6);
    assert!(!assembly.document.find_occurrence(2).unwrap().flexible);
}

#[test]
fn lod_rep_activation_suppresses_occurrences_in_evaluation_and_bom() {
    let mut assembly = WireAssembly::with_part(block([2.0; 3]), &[[0.0; 3], [10.0, 0.0, 0.0]]);
    let full_lod: LODResult = assembly.call(METHOD_LOD_REPS_CAPTURE, json!({"name": "Full"}));
    let light_lod: LODResult = assembly.call(METHOD_LOD_REPS_CAPTURE, json!({"name": "Light"}));
    let full_id = full_lod.representation.representation_info.id;
    let light_id = light_lod.representation.representation_info.id;
    let _: LODResult = assembly.call(
        METHOD_LOD_REPS_SET_SUPPRESSED,
        json!({"rep": light_id, "occurrence": 2, "suppressed": true}),
    );

    let mut eval = AssemblyEvaluationService::new();
    let _: LODResult = assembly.call(METHOD_LOD_REPS_ACTIVATE, json!({"id": light_id}));
    let eval_light = eval
        .evaluate_full(&assembly.document, &assembly.sources.components)
        .unwrap();
    assert_eq!(eval_light.occurrences().len(), 1);
    assert!((eval_light.total_volume() - 8.0).abs() < 1e-6);
    let bom_light: BOMViewResult =
        assembly.call(METHOD_ASSEMBLY_BOM_VIEW, json!({"view": "structured"}));
    assert_eq!(bom_light.rows.unwrap()[0].quantity, 1);

    let _: LODResult = assembly.call(METHOD_LOD_REPS_ACTIVATE, json!({"id": full_id}));
    let eval_full = eval
        .evaluate_full(&assembly.document, &assembly.sources.components)
        .unwrap();
    assert_eq!(eval_full.occurrences().len(), 2);
    assert!((eval_full.total_volume() - 16.0).abs() < 1e-6);
    let bom_full: BOMViewResult =
        assembly.call(METHOD_ASSEMBLY_BOM_VIEW, json!({"view": "structured"}));
    assert_eq!(bom_full.rows.unwrap()[0].quantity, 2);
}
