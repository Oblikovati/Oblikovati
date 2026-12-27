// SPDX-License-Identifier: GPL-2.0-only
//! Integration tests for the `oblikovati-assembly` Bounded Context: aggregate root,
//! immutable `EvaluatedPart` / `EvaluatedAssembly` evaluation, Express vs. Full loading,
//! `.opd` codec round-trip, and `AssemblyCommandSlice` wire/tool contracts.
#![allow(unused_crate_dependencies)]

mod codec_express_roundtrip;
mod contact_sets;
mod copies;
mod eval_hierarchy_reps;
mod joint_frames;
mod joints;
mod machining;
mod machining_dress_up;
mod machining_sketches;
mod parts;
mod pattern_layouts;
mod positioning;
mod relationship_changes;
mod replace_slice_tests;
mod saved_state;
mod wire_components;
mod wire_derives;
mod wire_features;
mod wire_fixture;
mod wire_patterns;
mod wire_relationships;

use oblikovati_api::{
    types::Matrix,
    wire::{
        BatchPlacement, GroundOccurrenceArgs, METHOD_ASSEMBLY_GROUND, METHOD_ASSEMBLY_OCCURRENCES,
        METHOD_ASSEMBLY_PLACE_BY_DEFINITION, METHOD_ASSEMBLY_PLACE_BY_DEFINITION_BATCH,
        METHOD_ASSEMBLY_REMOVE, METHOD_ASSEMBLY_SUPPRESS, METHOD_ASSEMBLY_TRANSFORM,
        OccurrenceResult, OccurrencesResult, PlaceByDefinitionArgs, PlaceByDefinitionBatchArgs,
        PlaceByDefinitionBatchResult, RemoveOccurrenceArgs, SuppressOccurrenceArgs,
        TransformOccurrenceArgs,
    },
};
use oblikovati_assembly::{
    ASSEMBLY_COMMAND_METHODS, AssemblyCodec, AssemblyCommandKind, AssemblyCommandSlice,
    AssemblyDocument, AssemblyEvaluationService, AssemblyLoadMode, AssemblyOccurrenceRecipe,
    AssemblySourceRecord, ComponentSnapshotRegistry, ExpressSourceState, OccurrenceAssetOverride,
    SavedAssemblyTriangle, SavedAssemblyView, identity_transform,
};
use oblikovati_command_core::{
    CommandSlice, FeatureSlice, Surface, ToolLaunchMode, ToolPick, ToolStepOutcome,
};
use oblikovati_foundation::{
    Document, DocumentId, DocumentKind, EditHistory, FeatureId, ParameterId, RecipeDigest,
};
use oblikovati_part::{
    EvaluatedPart, PartDocument, PartEvaluationService, PartFeatureDefinition, PrismMeshOptions,
    PrismResolution, PrismResolutionPolicy,
};
use oblikovati_sketch::{Sketch2D, SketchPlane, SketchPlaneOptions};
use serde_json::json;
use std::{
    collections::{BTreeMap, BTreeSet},
    path::PathBuf,
    sync::Arc,
};

fn integration_policy() -> PrismResolutionPolicy {
    PrismResolutionPolicy::ModelRelative {
        reference: PrismResolution {
            version: 1,
            weld: 1.0e-4,
            sew: 1.0e-4,
            angular: 1.0e-4,
            display_chordal: 1.0e-2,
            display_angular: 0.25,
            maximum_tolerance: 1.0e-2,
        },
        reference_size: 10.0,
        minimum_size: 1.0e-2,
    }
}

#[allow(clippy::arc_with_non_send_sync)]
fn build_box_part(doc_id: u64, size: f64) -> Arc<EvaluatedPart> {
    let mut part = PartDocument::new(DocumentId::new(doc_id).unwrap(), "BoxPart");
    let plane = SketchPlane::new(
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        SketchPlaneOptions::default(),
    )
    .unwrap();
    let raw = json!({
        "version": 5,
        "points": [
            {"id": 1, "position": [0.0, 0.0]}, {"id": 2, "position": [size, 0.0]},
            {"id": 3, "position": [size, size]}, {"id": 4, "position": [0.0, size]}
        ],
        "lines": [
            {"id": 5, "endpoints": [1, 2]}, {"id": 6, "endpoints": [2, 3]},
            {"id": 7, "endpoints": [3, 4]}, {"id": 8, "endpoints": [4, 1]}
        ],
        "circles": [], "arcs": [], "constraints": [],
        "entity_order": [1, 2, 3, 4, 5, 6, 7, 8],
        "construction_curves": [], "centerlines": [], "dimension_placements": []
    });
    let sk = part
        .add_sketch(
            "Base",
            plane,
            Sketch2D::from_recipe(&serde_json::from_value(raw).unwrap()).unwrap(),
        )
        .unwrap();
    let sel = part
        .discover_sketch_profiles(sk, integration_policy())
        .unwrap()[0]
        .selection();
    part.append_feature(
        "Box",
        PartFeatureDefinition::extrude_new_body(sk, sel, size, 0.0).unwrap(),
    )
    .unwrap();
    let mut eval = PartEvaluationService::new();
    Arc::new(eval.evaluate(&mut part).unwrap())
}

fn identity_matrix() -> Matrix {
    Matrix {
        cells: identity_transform().try_into().unwrap(),
    }
}

fn translate_matrix(dx: f64, dy: f64, dz: f64) -> Vec<f64> {
    vec![
        1.0, 0.0, 0.0, dx, 0.0, 1.0, 0.0, dy, 0.0, 0.0, 1.0, dz, 0.0, 0.0, 0.0, 1.0,
    ]
}

fn valid_express_view(
    mut occ: AssemblyOccurrenceRecipe,
) -> (
    SavedAssemblyView,
    String,
    String,
    BTreeMap<PathBuf, ExpressSourceState>,
) {
    occ.session_id = 0;
    let producer = RecipeDigest::of_recipe(b"assembly-producer-v1").to_string();
    let catalog = RecipeDigest::of_recipe(b"asset-catalog-v1").to_string();
    let src_digest = RecipeDigest::of_recipe(b"part-bytes-v1").to_string();
    let resolved = std::env::temp_dir().join("box.opd");
    let view = SavedAssemblyView {
        version: SavedAssemblyView::VERSION,
        occurrences: vec![occ],
        sources: vec![AssemblySourceRecord {
            occurrence_path: vec![0],
            reference: "box.opd".into(),
            resolved_path: resolved.clone(),
            identity: "part-guid-1".into(),
            digest: src_digest.clone(),
        }],
        catalog_digest: catalog.clone(),
        producer_digest: producer.clone(),
        chord_error: 0.01,
        angular_error: 0.1,
        triangles: vec![SavedAssemblyTriangle {
            positions: [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
            color: [0.5, 0.6, 0.7, 1.0],
            face_index: Some(0),
        }],
    };
    let mut live = BTreeMap::new();
    live.insert(
        resolved.clone(),
        ExpressSourceState {
            resolved_path: resolved,
            identity: "part-guid-1".into(),
            digest: src_digest,
            dirty: false,
        },
    );
    (view, producer, catalog, live)
}

#[test]
fn assembly_document_implements_foundation_document_and_edit_history() {
    let doc = AssemblyDocument::new(DocumentId::new(10).unwrap(), "TopAssembly");
    assert_eq!(doc.kind(), DocumentKind::Assembly);
    assert!(doc.ground_first_component());
    let mut history = EditHistory::new(doc, 16);
    {
        let tx = history.begin_transaction().unwrap();
        let id1 = tx
            .place_occurrence("Box:1", "box.opd", identity_transform())
            .unwrap();
        let id2 = tx
            .place_by_definition(id1, "Box:2", translate_matrix(5.0, 0.0, 0.0))
            .unwrap();
        assert!(tx.find_occurrence(id1).unwrap().grounded);
        assert!(!tx.find_occurrence(id2).unwrap().grounded);
        tx.set_occurrence_asset_override(
            id2,
            OccurrenceAssetOverride {
                material_id: Some("steel".into()),
                appearance_id: Some("chrome".into()),
            },
        )
        .unwrap();
        tx.on_parameters_changed(&[ParameterId::new(1).unwrap()])
            .unwrap();
    }
    history.commit().unwrap();
    assert_eq!(history.current().occurrences().len(), 2);
    history.undo().unwrap();
    assert!(history.current().occurrences().is_empty());
    history.redo().unwrap();
    assert_eq!(history.current().occurrences().len(), 2);
}

#[test]
fn assembly_evaluates_immutable_part_and_subassembly_snapshots_with_world_transforms() {
    let box_part = build_box_part(20, 2.0);
    let mut sub_doc = AssemblyDocument::new(DocumentId::new(21).unwrap(), "SubAsm");
    let sub_id = sub_doc
        .place_occurrence("Leaf:1", "box.opd", translate_matrix(3.0, 0.0, 0.0))
        .unwrap();
    sub_doc
        .set_occurrence_asset_override(
            sub_id,
            OccurrenceAssetOverride {
                material_id: Some("aluminum".into()),
                appearance_id: None,
            },
        )
        .unwrap();

    let mut sub_reg = ComponentSnapshotRegistry::new();
    sub_reg.insert_part("box.opd", Arc::clone(&box_part));
    let mut eval = AssemblyEvaluationService::new();
    let evaluated_sub = eval.evaluate_full(&sub_doc, &sub_reg).unwrap();

    let mut top_doc = AssemblyDocument::new(DocumentId::new(22).unwrap(), "TopAsm");
    let p_id = top_doc
        .place_occurrence("Direct:1", "box.opd", identity_transform())
        .unwrap();
    let s_id = top_doc
        .place_occurrence("Sub:1", "sub.opd", translate_matrix(0.0, 10.0, 0.0))
        .unwrap();
    let sup_id = top_doc
        .place_occurrence("Hidden:1", "box.opd", translate_matrix(20.0, 0.0, 0.0))
        .unwrap();
    top_doc.set_occurrence_suppressed(sup_id, true).unwrap();

    let mut top_reg = ComponentSnapshotRegistry::new();
    top_reg.insert_part("box.opd", Arc::clone(&box_part));
    top_reg.insert_assembly("sub.opd", Arc::clone(&evaluated_sub));
    let evaluated_top = eval.evaluate_full(&top_doc, &top_reg).unwrap();

    assert_eq!(evaluated_top.load_mode(), AssemblyLoadMode::Full);
    assert_eq!(evaluated_top.occurrences().len(), 2);
    assert_eq!(evaluated_top.occurrences()[0].occurrence_path, vec![p_id]);
    assert_eq!(
        evaluated_top.occurrences()[1].occurrence_path,
        vec![s_id, sub_id]
    );
    // Composed world transform: Sub translates Y+10, Leaf translates X+3.
    let sub_xform = evaluated_top.occurrences()[1].world_transform;
    assert!((sub_xform[3] - 3.0).abs() < 1.0e-9);
    assert!((sub_xform[7] - 10.0).abs() < 1.0e-9);
    assert!((evaluated_top.total_volume() - 16.0).abs() < 1.0e-3);
    assert!((evaluated_top.total_area() - 48.0).abs() < 1.0e-2);

    let tris = evaluated_top
        .world_display_triangles(PrismMeshOptions {
            chord_error: 0.02,
            angular_error: 0.25,
        })
        .unwrap();
    assert!(!tris.is_empty());
    let max_y = tris
        .iter()
        .flatten()
        .map(|p| p[1])
        .fold(f64::NEG_INFINITY, f64::max);
    assert!(
        max_y >= 11.9,
        "translated subassembly triangles should reach y=12, got {max_y}"
    );
}

#[test]
fn express_cache_validation_and_upgrade_to_full_loading_work_end_to_end() {
    let box_part = build_box_part(30, 2.0);
    let mut doc = AssemblyDocument::new(DocumentId::new(31).unwrap(), "ExpressAsm");
    let _ = doc
        .place_occurrence("Box:1", "box.opd", identity_transform())
        .unwrap();
    let (view, producer, catalog, mut live) = valid_express_view(doc.occurrences()[0].clone());

    let root = std::env::temp_dir().join("top.opd");
    view.validate_against_sources(&root, &producer, &catalog, &live)
        .unwrap();
    view.validate_display_quality(0.05, 0.5).unwrap();
    assert!(view.validate_display_quality(0.001, 0.5).is_err());

    // Dirty source must invalidate Express cache.
    live.get_mut(&std::env::temp_dir().join("box.opd"))
        .unwrap()
        .dirty = true;
    assert!(
        view.validate_against_sources(&root, &producer, &catalog, &live)
            .is_err()
    );

    let mut eval = AssemblyEvaluationService::new();
    let express = eval.evaluate_express(&doc, &view).unwrap();
    assert_eq!(express.load_mode(), AssemblyLoadMode::Express);
    assert_eq!(express.express_triangles().len(), 1);
    assert_eq!(
        express
            .world_display_triangles(PrismMeshOptions {
                chord_error: 0.02,
                angular_error: 0.2
            })
            .unwrap()
            .len(),
        1
    );

    let mut reg = ComponentSnapshotRegistry::new();
    reg.insert_part("box.opd", box_part);
    let full = eval.load_full(&doc, &reg).unwrap();
    assert_eq!(full.load_mode(), AssemblyLoadMode::Full);
    assert_eq!(full.occurrences().len(), 1);
    assert!((full.total_volume() - 8.0).abs() < 1.0e-3);
}

#[test]
fn assembly_codec_roundtrips_occurrences_asset_overrides_and_express_view() {
    let mut doc = AssemblyDocument::new(DocumentId::new(40).unwrap(), "CodecAsm");
    let id1 = doc
        .place_occurrence("Box:1", "box.opd", identity_transform())
        .unwrap();
    doc.set_occurrence_asset_override(
        id1,
        OccurrenceAssetOverride {
            material_id: Some("brass".into()),
            appearance_id: Some("polished".into()),
        },
    )
    .unwrap();
    let (view, _, _, _) = valid_express_view(doc.occurrences()[0].clone());
    doc.set_express_view(Some(view.clone())).unwrap();

    let pkg = AssemblyCodec::encode(&doc).unwrap();
    let decoded = AssemblyCodec::decode(DocumentId::new(40).unwrap(), &pkg).unwrap();
    assert_eq!(decoded.occurrences(), doc.occurrences());
    assert_eq!(decoded.occurrence_high_water(), doc.occurrence_high_water());
    assert_eq!(
        decoded.occurrence_asset_override(id1),
        doc.occurrence_asset_override(id1)
    );
    assert_eq!(decoded.express_view(), Some(&view));
}

fn dispatch_typed<Req: serde::Serialize, Res: serde::de::DeserializeOwned>(
    doc: &mut AssemblyDocument,
    method: &str,
    req: &Req,
) -> Res {
    let raw = serde_json::to_string(req).unwrap();
    let reply = AssemblyCommandSlice::dispatch_wire(doc, method, &raw).unwrap();
    serde_json::from_str(&reply).unwrap()
}

fn place_first_bolt(doc: &mut AssemblyDocument) -> u64 {
    doc.place_occurrence("Bolt:1", "doc:101", identity_transform())
        .unwrap()
}

fn seed_three_bolt_occurrences() -> (AssemblyDocument, u64) {
    let mut doc = AssemblyDocument::new(DocumentId::new(50).unwrap(), "WireAsm");
    let id1 = place_first_bolt(&mut doc);
    let id2 = place_bolt_by_def(&mut doc, id1);
    let item = BatchPlacement {
        name: "Bolt:3".into(),
        transform: identity_matrix(),
    };
    let batch_args = PlaceByDefinitionBatchArgs {
        source: id1,
        placements: Some(vec![item]),
    };
    let batch: PlaceByDefinitionBatchResult = dispatch_typed(
        &mut doc,
        METHOD_ASSEMBLY_PLACE_BY_DEFINITION_BATCH,
        &batch_args,
    );
    assert_eq!(batch.occurrences.unwrap().len(), 1);
    (doc, id2)
}

fn place_bolt_by_def(doc: &mut AssemblyDocument, source: u64) -> u64 {
    let cells = translate_matrix(2.0, 0.0, 0.0).try_into().unwrap();
    let by_def = PlaceByDefinitionArgs {
        source,
        name: "Bolt:2".into(),
        transform: Matrix { cells },
    };
    let res: OccurrenceResult = dispatch_typed(doc, METHOD_ASSEMBLY_PLACE_BY_DEFINITION, &by_def);
    res.occurrence.id
}

fn verify_slice_surfaces(kind: AssemblyCommandKind, ids: &mut BTreeSet<String>) {
    let slice = AssemblyCommandSlice::new(kind);
    let Surface::Provided(desc) = slice.command_descriptor() else {
        panic!("expected command_descriptor");
    };
    assert!(ids.insert(desc.id));
    assert!(matches!(slice.command_bar_grammar(), Surface::Provided(_)));
    assert!(matches!(slice.ui_panel_spec(), Surface::Provided(_)));
    assert!(matches!(slice.wire_handler(), Surface::Provided(w) if !w.is_empty()));
    assert!(matches!(slice.codec(), Surface::Provided(_)));
    let Surface::Provided(mut tool) = slice.start_tool(ToolLaunchMode::Create) else {
        panic!("expected tool");
    };
    let _ = tool.on_viewport_pick(ToolPick::Point3D([1.0, 2.0, 3.0]));
    replace_slice_tests::seed_required_tool_fields(kind, tool.as_mut());
    assert!(matches!(tool.on_enter(), ToolStepOutcome::Committed { .. }));
}

#[test]
fn assembly_command_slices_expose_all_surfaces_and_commit() {
    assert_eq!(ASSEMBLY_COMMAND_METHODS.len(), 6);
    let mut ids = BTreeSet::new();
    for kind in AssemblyCommandKind::ALL {
        verify_slice_surfaces(*kind, &mut ids);
    }
}

#[test]
fn assembly_wire_methods_suppress_and_ground_occurrences() {
    let (mut doc, id2) = seed_three_bolt_occurrences();
    let sup_args = SuppressOccurrenceArgs {
        id: id2,
        suppressed: true,
    };
    let sup: OccurrenceResult = dispatch_typed(&mut doc, METHOD_ASSEMBLY_SUPPRESS, &sup_args);
    assert!(sup.occurrence.suppressed);
    let gnd_args = GroundOccurrenceArgs {
        id: id2,
        grounded: true,
    };
    let gnd: OccurrenceResult = dispatch_typed(&mut doc, METHOD_ASSEMBLY_GROUND, &gnd_args);
    assert!(gnd.occurrence.grounded);
}

#[test]
fn assembly_wire_method_transform_updates_occurrence_translation() {
    let (mut doc, id2) = seed_three_bolt_occurrences();
    let cells = translate_matrix(0.0, 0.0, 9.0).try_into().unwrap();
    let xf_args = TransformOccurrenceArgs {
        id: id2,
        transform: Matrix { cells },
    };
    let xform: OccurrenceResult = dispatch_typed(&mut doc, METHOD_ASSEMBLY_TRANSFORM, &xf_args);
    assert!((xform.occurrence.transform.cells[11] - 9.0).abs() < 1.0e-9);
}

#[test]
fn assembly_wire_methods_replace_remove_and_list_occurrences() {
    let (mut doc, id2) = seed_three_bolt_occurrences();
    doc.replace_occurrence(id2, "doc:202").unwrap();
    let rem_args = RemoveOccurrenceArgs { id: id2 };
    let remaining: OccurrencesResult = dispatch_typed(&mut doc, METHOD_ASSEMBLY_REMOVE, &rem_args);
    assert_eq!(remaining.occurrences.unwrap().len(), 2);
    let raw =
        AssemblyCommandSlice::dispatch_wire(&mut doc, METHOD_ASSEMBLY_OCCURRENCES, "{}").unwrap();
    let listed: OccurrencesResult = serde_json::from_str(&raw).unwrap();
    assert_eq!(listed.occurrences.unwrap().len(), 2);
}

#[test]
fn assembly_place_slice_codec_and_evaluate_roundtrip_part_snapshot() {
    let (doc, _) = seed_three_bolt_occurrences();
    let slice = AssemblyCommandSlice::new(AssemblyCommandKind::Place);
    let Surface::Provided(codec) = slice.codec() else {
        panic!("expected codec");
    };
    let raw = (codec.encode)(&doc.occurrences()[0]).unwrap();
    let decoded = (codec.decode)(&raw).unwrap();
    assert_eq!(decoded.name, "Bolt:1");
    let mut eval_doc = AssemblyDocument::new(DocumentId::new(56).unwrap(), "SliceEvalAsm");
    let mut eval_svc = AssemblyEvaluationService::new();
    let mut reg = ComponentSnapshotRegistry::new();
    reg.insert_part("doc:101", build_box_part(55, 2.0));
    let mut ctx = (&mut eval_doc, &mut eval_svc, &reg);
    let Surface::Provided(res) = slice.evaluate(FeatureId::new(1).unwrap(), &decoded, &mut ctx)
    else {
        panic!("expected evaluate");
    };
    assert_eq!(res.unwrap().occurrences().len(), 1);
}
