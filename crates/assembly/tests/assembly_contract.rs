// SPDX-License-Identifier: GPL-2.0-only
//! Contract integration tests for `oblikovati-assembly` (T08 #4271).

use oblikovati_api::wire::{ExecuteCommandArgs, SearchCommandsArgs, SubmitCommandLineArgs};
use oblikovati_assembly::{
    AssemblyCommandKind, AssemblyDocument, AssemblyEvaluationService, ComponentSnapshot, LoadMode,
    OccurrenceTransform, PatternArrangement, assembly_command_slice, assembly_wire_methods,
    dispatch_assembly_wire, register_assembly_commands,
};
use oblikovati_command_core::{
    CommandCatalog, CommandLine, CommandSlice, FeatureSlice, Surface, ToolInput, ToolStepOutcome,
};
use oblikovati_foundation::{Document, DocumentId, DocumentKind, Vec3};
use oblikovati_part::{
    BooleanOp, ExtrudeRecipe, PartDocument, PartEvaluationService, PartFeaturePayload,
};
use serde_json::json;
use std::collections::{BTreeMap, BTreeSet};

fn make_part_snapshot(id: u64, dist_cm: f64) -> (DocumentId, ComponentSnapshot) {
    let doc_id = DocumentId::try_new(id).unwrap();
    let mut part = PartDocument::new(doc_id, format!("Part{id}"));
    part.add_feature(
        Some("Block".into()),
        PartFeaturePayload::Extrude(ExtrudeRecipe {
            sketch_id: None,
            profile_index: 0,
            distance_cm: dist_cm,
            taper_deg: 0.0,
            symmetric: false,
            operation: BooleanOp::NewSolid,
        }),
        BTreeSet::new(),
    )
    .unwrap();
    let mut svc = PartEvaluationService::new();
    let evaluated = svc.evaluate(&mut part);
    assert!(evaluated.is_healthy());
    (doc_id, ComponentSnapshot::Part(evaluated))
}

#[test]
fn assembly_evaluates_immutable_part_and_subassembly_snapshots_with_express_and_patterns() {
    let (p1_id, p1_snap) = make_part_snapshot(101, 2.0); // 4*3*2 = 24 cm^3
    let (p2_id, p2_snap) = make_part_snapshot(102, 1.0); // 4*3*1 = 12 cm^3

    let mut sub_snaps = BTreeMap::new();
    sub_snaps.insert(p2_id, p2_snap);
    let sub_id = DocumentId::try_new(200).unwrap();
    let mut sub = AssemblyDocument::new(sub_id, "SubAsm");
    sub.place_occurrence(
        Some("Plate".into()),
        p2_id,
        "Plate.opd",
        OccurrenceTransform::default(),
        Some(LoadMode::Full),
    )
    .unwrap();
    let mut sub_eval_svc = AssemblyEvaluationService::new();
    let sub_eval = sub_eval_svc.evaluate(&sub, &sub_snaps);
    assert!(sub_eval.is_healthy());
    assert!((sub_eval.total_volume_cm3 - 12.0).abs() < 1e-3);

    let mut snaps = BTreeMap::new();
    snaps.insert(p1_id, p1_snap);
    snaps.insert(sub_id, ComponentSnapshot::SubAssembly(sub_eval));

    let mut top = AssemblyDocument::new(DocumentId::try_new(300).unwrap(), "TopAsm");
    assert_eq!(top.kind(), DocumentKind::Assembly);
    top.set_default_load_mode(LoadMode::Express);
    assert_eq!(top.default_load_mode(), LoadMode::Express);

    let o1 = top
        .place_occurrence(
            Some("Base".into()),
            p1_id,
            "Base.opd",
            OccurrenceTransform::default(),
            Some(LoadMode::Express),
        )
        .unwrap();
    let o2 = top
        .place_occurrence(
            Some("Sub".into()),
            sub_id,
            "SubAsm.opd",
            OccurrenceTransform {
                translation_cm: Vec3::new(5.0, 0.0, 0.0),
                rotation_deg: Vec3::ZERO,
            },
            Some(LoadMode::Full),
        )
        .unwrap();

    // Grounded occurrence rejects moves until ungrounded.
    assert!(
        top.move_occurrence(o1, OccurrenceTransform::default())
            .is_err()
    );
    top.set_grounded(o1, false).unwrap();
    top.move_occurrence(
        o1,
        OccurrenceTransform {
            translation_cm: Vec3::new(1.0, 2.0, 0.0),
            rotation_deg: Vec3::ZERO,
        },
    )
    .unwrap();

    // Express with 0 cached triangles reports a structured defect; setting mesh resolves it.
    let mut svc = AssemblyEvaluationService::new();
    let expr_missing = svc.evaluate(&top, &snaps);
    assert!(!expr_missing.is_healthy());
    assert_eq!(expr_missing.express_occurrence_count, 1);

    top.set_express_mesh_triangles(o1, 128).unwrap();
    let expr_ok = svc.evaluate(&top, &snaps);
    assert!(expr_ok.is_healthy());

    // Load Full promotes Express occurrences and aggregates full B-Rep volumes.
    assert_eq!(top.load_full(), 1);
    top.add_pattern(
        "BoltArray",
        PatternArrangement::Rectangular,
        vec![o1],
        2,
        6.0,
        0.0,
    )
    .unwrap();
    top.add_pattern(
        "RingArray",
        PatternArrangement::Circular,
        vec![o2],
        2,
        4.0,
        180.0,
    )
    .unwrap();
    top.set_appearance_override(o1, Some("Steel - Satin".into()))
        .unwrap();

    let full = svc.evaluate(&top, &snaps);
    assert!(full.is_healthy(), "defects = {:?}", full.defects);
    // 2x p1 (48) + 2x sub (24) = 72 cm^3.
    assert!((full.total_volume_cm3 - 72.0).abs() < 1e-2);
    assert_eq!(full.total_body_count, 4);

    // .opd round-trip preserves occurrences, patterns, and appearance overrides.
    let raw = top.encode_package().unwrap();
    let restored =
        AssemblyDocument::decode_package(DocumentId::try_new(300).unwrap(), &raw).unwrap();
    assert_eq!(restored.occurrences().len(), 2);
    assert_eq!(restored.patterns().len(), 2);
    assert_eq!(
        restored
            .occurrence(o1)
            .unwrap()
            .appearance_override
            .as_deref(),
        Some("Steel - Satin")
    );
}

#[test]
fn assembly_slices_and_wire_dispatch_cover_all_commands() {
    let mut catalog = CommandCatalog::new();
    let mut cmdline = CommandLine::new(32);
    register_assembly_commands(&mut catalog).unwrap();

    for &kind in AssemblyCommandKind::ALL {
        let slice = assembly_command_slice(kind);
        let desc = slice.command_descriptor();
        assert!(slice.supports_browser_edit());
        assert_eq!(slice.recipe_section_key(), "assembly");
        assert!(matches!(slice.bindable_operations(), Surface::Provided(_)));
        assert!(matches!(slice.command_bar_grammar(), Surface::Provided(_)));
        assert!(matches!(slice.ui_panel_spec(), Surface::Provided(_)));
        assert!(matches!(slice.wire_handler(), Surface::Provided(_)));

        let found = catalog.handle_ui_search(&SearchCommandsArgs {
            query: desc.alias.clone(),
        });
        assert!(
            found
                .commands
                .as_deref()
                .unwrap_or(&[])
                .iter()
                .any(|c| c.id == desc.id)
        );
        let exec = catalog
            .handle_commands_execute(&ExecuteCommandArgs {
                id: desc.id.clone(),
            })
            .unwrap();
        assert_eq!(exec.command_id, desc.id);
        let submitted = cmdline.submit(
            &SubmitCommandLineArgs {
                line: desc.alias.clone(),
            },
            &catalog,
        );
        assert!(submitted.error.is_empty());

        let Surface::Provided(mut tool) = slice.start_tool() else {
            panic!("missing tool");
        };
        assert!(matches!(
            tool.apply_input(ToolInput::Confirm).unwrap(),
            ToolStepOutcome::Commit { .. }
        ));
    }

    let (p1_id, p1_snap) = make_part_snapshot(1, 2.0);
    let mut snaps = BTreeMap::new();
    snaps.insert(p1_id, p1_snap);
    let mut doc = AssemblyDocument::new(DocumentId::try_new(50).unwrap(), "WireAsm");
    let mut eval = AssemblyEvaluationService::new();

    assert!(assembly_wire_methods().contains(&"assembly.place"));
    let placed = dispatch_assembly_wire(
        &mut doc,
        &mut eval,
        &snaps,
        "assembly.place",
        &json!({ "component_doc_id": 1, "component_path": "P1.opd", "load_mode": "express" }),
    )
    .unwrap();
    let oid = placed["id"].as_u64().unwrap();
    dispatch_assembly_wire(
        &mut doc,
        &mut eval,
        &snaps,
        "assembly.setGrounded",
        &json!({ "id": oid, "grounded": false }),
    )
    .unwrap();
    dispatch_assembly_wire(
        &mut doc,
        &mut eval,
        &snaps,
        "assembly.move",
        &json!({ "id": oid, "translation_cm": [2.0, 0.0, 0.0] }),
    )
    .unwrap();
    dispatch_assembly_wire(
        &mut doc,
        &mut eval,
        &snaps,
        "assembly.overrideAppearance",
        &json!({ "id": oid, "appearance": "Copper" }),
    )
    .unwrap();
    dispatch_assembly_wire(&mut doc, &mut eval, &snaps, "assembly.loadFull", &json!({})).unwrap();
    dispatch_assembly_wire(
        &mut doc,
        &mut eval,
        &snaps,
        "assembly.addPattern",
        &json!({ "source_occurrences": [oid], "count": 2, "spacing_cm": 5.0 }),
    )
    .unwrap();
    let list =
        dispatch_assembly_wire(&mut doc, &mut eval, &snaps, "assembly.list", &json!({})).unwrap();
    assert_eq!(list["occurrences"].as_array().unwrap().len(), 1);
    let res = dispatch_assembly_wire(&mut doc, &mut eval, &snaps, "assembly.evaluate", &json!({}))
        .unwrap();
    assert_eq!(res["healthy"].as_bool(), Some(true));
    assert_eq!(res["total_body_count"].as_u64(), Some(2));
    dispatch_assembly_wire(
        &mut doc,
        &mut eval,
        &snaps,
        "assembly.setSuppressed",
        &json!({ "id": oid, "suppressed": true }),
    )
    .unwrap();
    dispatch_assembly_wire(
        &mut doc,
        &mut eval,
        &snaps,
        "assembly.delete",
        &json!({ "id": oid }),
    )
    .unwrap();
}
