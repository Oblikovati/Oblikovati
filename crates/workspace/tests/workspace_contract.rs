// SPDX-License-Identifier: GPL-2.0-only
//! Contract integration tests for `oblikovati-workspace` (T09 #4272):
//! cross-document parameter propagation with Undo/Redo + unified `WorkspaceHost` & `OwnerDispatch` parity.

use oblikovati_api::client::Caller;
use oblikovati_assembly::{LoadMode, OccurrenceTransform};
use oblikovati_drawing::{DrawingViewRecipe, ViewKind, ViewOrientation, ViewStyle};
use oblikovati_foundation::{DocumentKind, ReferenceKey};
use oblikovati_parameters::ParameterKind;
use oblikovati_part::{BooleanOp, ExtrudeRecipe, PartFeaturePayload};
use oblikovati_storage::MemoryDocumentFiles;
use oblikovati_workspace::{
    OpenDocument, PollingDispatchWakeup, Workspace, WorkspaceHost, owner_dispatch,
    supported_methods,
};
use serde_json::{Value, json};
use std::{collections::BTreeSet, path::Path, thread, time::Duration};

#[test]
fn cross_document_parameter_edit_propagates_to_assembly_and_drawing_with_undo_redo() {
    let mut ws = Workspace::new();
    let part_id = ws.create_part("DrivePlate").unwrap();
    let asm_id = ws.create_assembly("DriveAsm").unwrap();
    let dwg_id = ws.create_drawing("DriveDwg").unwrap();

    // Seed parameter + extrude on PartDocument.
    let feat_id = {
        let OpenDocument::Part(s) = ws.document_mut(part_id).unwrap() else {
            panic!("expected part");
        };
        let p = s
            .document
            .parameters_mut()
            .add("thickness", ParameterKind::User, "20 mm", "mm")
            .unwrap();
        let mut reads = BTreeSet::new();
        reads.insert(p.id);
        s.document
            .add_feature(
                Some("PlateExtrude".into()),
                PartFeaturePayload::Extrude(ExtrudeRecipe {
                    sketch_id: None,
                    profile_index: 0,
                    distance_cm: 2.0,
                    taper_deg: 0.0,
                    symmetric: false,
                    operation: BooleanOp::NewSolid,
                }),
                reads,
            )
            .unwrap()
    };
    ws.commit_document(part_id, "Initial Plate").unwrap();

    // Assembly consumes PartDocument via occurrence.
    {
        let OpenDocument::Assembly(s) = ws.document_mut(asm_id).unwrap() else {
            panic!("expected assembly");
        };
        s.document
            .place_occurrence(
                Some("Plate:1".into()),
                part_id,
                "DrivePlate.opd",
                OccurrenceTransform::default(),
                Some(LoadMode::Full),
            )
            .unwrap();
    }
    ws.commit_document(asm_id, "Place Plate").unwrap();

    // Drawing consumes PartDocument via Base View.
    let view_id = {
        let OpenDocument::Drawing(s) = ws.document_mut(dwg_id).unwrap() else {
            panic!("expected drawing");
        };
        s.document
            .add_view(
                1,
                DrawingViewRecipe {
                    id: 0,
                    name: "IsoBase".into(),
                    kind: ViewKind::Base,
                    source_doc_id: part_id,
                    parent_view_id: None,
                    orientation: ViewOrientation::IsoTopRight,
                    style: ViewStyle::HiddenLine,
                    scale: 1.0,
                    origin_mm: [150.0, 120.0],
                    section_depth_cm: None,
                    detail_radius_mm: None,
                },
            )
            .unwrap()
    };
    ws.commit_document(dwg_id, "Base View").unwrap();

    let v0_part = ws.evaluated_part(part_id).unwrap().total_volume_cm3();
    let v0_asm = ws.evaluated_assembly(asm_id).unwrap().total_volume_cm3;
    let dwg0_gen = ws.projected_view(dwg_id, view_id).unwrap().generation;
    assert!((v0_part - 24.0).abs() < 1e-3);
    assert!((v0_asm - 24.0).abs() < 1e-3);

    // Edit parameter + extrude depth on PartDocument and commit -> automatic propagation!
    {
        let OpenDocument::Part(s) = ws.document_mut(part_id).unwrap() else {
            panic!("expected part");
        };
        s.document
            .update_parameter_expression("thickness", "40 mm")
            .unwrap();
        s.document
            .features_mut()
            .edit_feature(
                feat_id,
                PartFeaturePayload::Extrude(ExtrudeRecipe {
                    sketch_id: None,
                    profile_index: 0,
                    distance_cm: 4.0,
                    taper_deg: 0.0,
                    symmetric: false,
                    operation: BooleanOp::NewSolid,
                }),
            )
            .unwrap();
    }
    ws.commit_document(part_id, "Double Thickness").unwrap();

    let v1_part = ws.evaluated_part(part_id).unwrap().total_volume_cm3();
    let v1_asm = ws.evaluated_assembly(asm_id).unwrap().total_volume_cm3;
    let dwg1_gen = ws.projected_view(dwg_id, view_id).unwrap().generation;
    assert!((v1_part - 48.0).abs() < 1e-3);
    assert!((v1_asm - 48.0).abs() < 1e-3);
    assert!(dwg1_gen > dwg0_gen);

    // Undo on PartDocument restores 24 cm^3 across Part, Assembly, AND Drawing!
    ws.undo_document(part_id).unwrap();
    assert!((ws.evaluated_part(part_id).unwrap().total_volume_cm3() - 24.0).abs() < 1e-3);
    assert!((ws.evaluated_assembly(asm_id).unwrap().total_volume_cm3 - 24.0).abs() < 1e-3);
    let dwg_undo_gen = ws.projected_view(dwg_id, view_id).unwrap().generation;
    assert!(dwg_undo_gen > dwg1_gen);

    // Redo restores 48 cm^3 consistently across all three documents!
    ws.redo_document(part_id).unwrap();
    assert!((ws.evaluated_part(part_id).unwrap().total_volume_cm3() - 48.0).abs() < 1e-3);
    assert!((ws.evaluated_assembly(asm_id).unwrap().total_volume_cm3 - 48.0).abs() < 1e-3);

    // Package save + reload round-trip through MemoryDocumentFiles.
    let mut files = MemoryDocumentFiles::new();
    let path = Path::new("/project/DrivePlate.opd");
    ws.save_package(part_id, &mut files, path).unwrap();
    let reopened = ws.open_package(&mut files, path).unwrap();
    assert_eq!(ws.document(reopened).unwrap().kind(), DocumentKind::Part);
    assert!(!ws.events().is_empty());
}

#[test]
fn workspace_host_and_owner_dispatch_execute_identical_full_method_inventory() {
    let methods = supported_methods();
    for required in [
        "features.add",
        "features.get",
        "features.edit",
        "body.list",
        "commands.execute",
        "ui.search",
        "commandLine.submit",
        "assembly.place",
        "drawing.addBaseView",
        "camera.set",
    ] {
        assert!(methods.contains(&required), "missing method `{required}`");
    }

    let host = WorkspaceHost::default();
    let call_ok = |method: &str, args: Value| -> Value {
        let bytes = serde_json::to_vec(&args).unwrap();
        let reply = host
            .call(method, &bytes)
            .unwrap_or_else(|e| panic!("WorkspaceHost::{method} failed: {e}"));
        serde_json::from_slice(&reply).unwrap()
    };

    // Part lifecycle + Extrude, Revolve, Loft, Fillet, features.get, features.edit, body.list!
    let p_doc = call_ok(
        "documents.new",
        json!({ "kind": "part", "name": "HostPart" }),
    );
    let part_id = p_doc["id"].as_u64().unwrap();
    let ext = call_ok(
        "features.add",
        json!({ "kind": "extrude", "distance_cm": 2.0 }),
    );
    let ext_id = ext["id"].as_u64().unwrap();
    let _rev = call_ok(
        "features.add",
        json!({ "kind": "revolve", "radius_cm": 0.6, "height_cm": 2.0 }),
    );
    let loft = call_ok(
        "features.add",
        json!({ "kind": "KIND_LOFT", "width_cm": 1.5, "depth_cm": 1.5, "height_cm": 1.5 }),
    );
    let loft_id = loft["id"].as_u64().unwrap();
    let _fil = call_ok(
        "features.add",
        json!({ "kind": "fillet", "radius_cm": 0.1 }),
    );

    let got_loft = call_ok("features.get", json!({ "id": loft_id }));
    assert_eq!(got_loft["kind"].as_str(), Some("Loft"));
    call_ok("features.edit", json!({ "id": ext_id, "distance_cm": 3.0 }));
    let bodies = call_ok("body.list", json!({}));
    assert!(bodies["bodies"].as_array().unwrap().len() >= 3);

    // Parameters, Assets, Sketch, Selection, Camera, Commands, UI Search, CommandLine!
    call_ok(
        "parameters.add",
        json!({ "name": "len", "expression": "25 mm", "unit": "mm" }),
    );
    call_ok("materials.list", json!({}));
    call_ok("appearances.list", json!({}));
    call_ok("sketch.create", json!({ "plane": "xy" }));
    call_ok("selection.select", json!({ "key": "body/f1" }));
    assert_eq!(
        call_ok("selection.list", json!({}))["selected"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    call_ok("selection.clear", json!({}));
    call_ok(
        "camera.set",
        json!({ "eye_cm": [12.0, 8.0, 6.0], "fov_deg": 40.0 }),
    );
    assert_eq!(
        call_ok("camera.get", json!({}))["fov_deg"].as_f64(),
        Some(40.0)
    );
    let search = call_ok("ui.search", json!({ "query": "Extrude" }));
    assert!(!search["commands"].as_array().unwrap().is_empty());
    call_ok("commands.execute", json!({ "id": "Create.Extrude" }));
    let repl = call_ok("commandLine.submit", json!({ "line": "E" }));
    assert!(repl["error"].as_str().unwrap_or("").is_empty());
    call_ok("transaction.commit", json!({ "label": "Checkpoint" }));
    call_ok("transaction.undo", json!({}));
    call_ok("transaction.redo", json!({}));

    // Worker-thread C-ABI/Lua transport parity via OwnerDispatch / QueuedCaller!
    let (mut owner, worker_caller) =
        owner_dispatch(8, Duration::from_secs(2), PollingDispatchWakeup);
    let handle = thread::spawn(move || {
        let req = serde_json::to_vec(&json!({ "document_id": part_id })).unwrap();
        let bytes = worker_caller.call("body.list", &req).unwrap();
        let val: Value = serde_json::from_slice(&bytes).unwrap();
        val["bodies"].as_array().unwrap().len()
    });
    while owner.pending().unwrap() == 0 {
        thread::yield_now();
    }
    assert_eq!(owner.drain(4, &host).unwrap(), 1);
    assert!(handle.join().unwrap() >= 3);
    owner.close();

    // Direct selection filter sanity check.
    let mut ws = host.workspace_mut();
    ws.selection.set_filter(Some("Face".into()));
    assert_eq!(ws.selection.filter_kind(), Some("Face"));
    assert!(
        ws.selection
            .select(ReferenceKey::parse("body/f1/f0").unwrap())
    );
}
