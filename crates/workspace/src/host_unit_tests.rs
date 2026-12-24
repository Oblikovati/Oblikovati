// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests exercising every wire category of `WorkspaceHost`: documents, transactions,
//! parameters, units, assets, color schemes, sketches, features, datums, bodies, brep,
//! assembly, drawing, commands, REPL, search, and headless camera.

use crate::{Workspace, WorkspaceHost, decode_wire_arguments, encode_wire_reply};
use oblikovati_api::client::Caller;
use oblikovati_foundation::{DocumentGuid, GuidSource, IdentityTransitionError};
use oblikovati_storage::MemoryDocumentFiles;
use serde_json::{Value, json};

#[derive(Default)]
struct SeqGuids(u64);

impl GuidSource for SeqGuids {
    fn generate(&mut self) -> Result<DocumentGuid, IdentityTransitionError> {
        self.0 += 1;
        Ok(format!("00000000-0000-4000-8000-{:012x}", self.0)
            .parse()
            .unwrap())
    }
}

fn call_json<C: Caller>(host: &C, method: &str, args: Value) -> Value {
    let payload = serde_json::to_vec(&args).unwrap();
    let reply = host.call(method, &payload).unwrap_or_else(|e| {
        panic!("wire call {method}({args}) failed: {e}");
    });
    serde_json::from_slice(&reply).unwrap()
}

#[test]
fn wire_codec_helpers_validate_objects_and_reject_arrays() {
    let empty: serde_json::Map<String, Value> = decode_wire_arguments("test", b"").unwrap();
    assert!(empty.is_empty());
    let null_obj: serde_json::Map<String, Value> = decode_wire_arguments("test", b"null").unwrap();
    assert!(null_obj.is_empty());
    assert!(decode_wire_arguments::<serde_json::Map<String, Value>>("test", b"[1,2]").is_err());
    assert!(!encode_wire_reply(&json!({"ok": true})).unwrap().is_empty());
}

#[test]
fn workspace_host_handles_documents_transactions_parameters_assets_and_camera() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SeqGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "1.0");

    assert!(!WorkspaceHost::<MemoryDocumentFiles>::supported_methods().is_empty());
    assert_eq!(
        call_json(&host, "application.apiVersion", json!({}))["major"],
        i64::from(oblikovati_api::API_MAJOR)
    );
    assert!(host.call("unknown.method", b"{}").is_err());

    let p = call_json(
        &host,
        "documents.create",
        json!({"type": "part", "name": "Block"}),
    );
    let pid = p["id"].as_u64().unwrap();
    let docs = call_json(&host, "documents.list", json!({}))["documents"]
        .as_array()
        .unwrap()
        .clone();
    assert_eq!(docs.len(), 1);
    assert_eq!(docs[0]["id"], pid);
    assert_eq!(docs[0]["active"], true);

    call_json(
        &host,
        "parameters.add",
        json!({"name": "w", "expression": "20 mm"}),
    );
    call_json(
        &host,
        "parameters.set",
        json!({"name": "w", "expression": "30 mm"}),
    );
    assert_eq!(
        call_json(&host, "parameters.get", json!({"name": "w"}))["expression"],
        "30 mm"
    );
    call_json(
        &host,
        "parameters.rename",
        json!({"name": "w", "newName": "width"}),
    );
    assert!(call_json(&host, "parameters.list", json!({}))["parameters"].is_array());
    assert!(
        call_json(
            &host,
            "units.convert",
            json!({"value": 10.0, "from": "mm", "to": "cm"})
        )["value"]
            .as_f64()
            .unwrap()
            > 0.9
    );
    assert!(call_json(&host, "documents.getUnits", json!({})).is_object());

    let state = call_json(&host, "transaction.state", json!({}));
    assert_eq!(state["canUndo"], true);
    call_json(&host, "transaction.undo", json!({}));
    assert_eq!(
        call_json(&host, "transaction.state", json!({}))["canRedo"],
        true
    );
    call_json(&host, "transaction.redo", json!({}));
    assert!(call_json(&host, "transaction.history", json!({}))["entries"].is_array());

    call_json(&host, "transaction.begin", json!({"label": "Manual"}));
    call_json(&host, "transaction.abort", json!({}));
    call_json(&host, "transaction.begin", json!({"label": "Commit"}));
    call_json(&host, "transaction.end", json!({}));

    assert_eq!(
        call_json(&host, "materials.list", json!({}))["materials"]
            .as_array()
            .unwrap()
            .len(),
        126
    );
    assert_eq!(
        call_json(&host, "appearances.list", json!({}))["appearances"]
            .as_array()
            .unwrap()
            .len(),
        94
    );
    assert!(call_json(&host, "colorSchemes.list", json!({}))["schemes"].is_array());
    call_json(
        &host,
        "model.assignMaterial",
        json!({"materialId": "steel"}),
    );

    let cam = call_json(
        &host,
        "view.setCamera",
        json!({
            "eye": [5.0, 5.0, 5.0],
            "target": [0.0, 0.0, 0.0],
            "up": [0.0, 1.0, 0.0],
            "fov": 0.8
        }),
    );
    assert!((cam["fov"].as_f64().unwrap() - 0.8).abs() < 1e-6);
    assert_eq!(call_json(&host, "view.getCamera", json!({}))["eye"][0], 5.0);
    call_json(
        &host,
        "view.setOrientation",
        json!({"orientation": oblikovati_api::types::FRONT_VIEW_ORIENTATION.0}),
    );
    call_json(
        &host,
        "view.setOrientation",
        json!({"orientation": oblikovati_api::types::TOP_VIEW_ORIENTATION.0}),
    );
    call_json(
        &host,
        "view.setOrientation",
        json!({"orientation": oblikovati_api::types::ISO_TOP_RIGHT_VIEW_ORIENTATION.0}),
    );
    assert!(call_json(&host, "view.getDisplayMode", json!({}))["name"].is_string());
    let dm = call_json(
        &host,
        "view.setDisplayMode",
        json!({"mode": oblikovati_api::types::WIREFRAME_RENDERING.0}),
    );
    assert_eq!(dm["name"], "Wireframe");
    // The host lists only the modes that it can draw, and one of them is active.
    let listed = call_json(&host, "view.listDisplayModes", json!({}));
    let modes = listed["modes"].as_array().unwrap().iter();
    let active: Vec<_> = modes.filter(|mode| mode["active"] == true).collect();
    assert!(
        active.len() == 1 && active[0]["name"] == "Wireframe",
        "{listed}"
    );

    assert!(
        call_json(&host, "commands.list", json!({}))["commands"]
            .as_array()
            .unwrap()
            .len()
            > 20
    );
    assert!(
        !call_json(&host, "ui.search", json!({"query": "Extrude"}))["commands"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    assert_eq!(
        call_json(&host, "commands.execute", json!({"id": "Create.Extrude"}))["ok"],
        true
    );
    assert_eq!(
        call_json(&host, "commandLine.submit", json!({"line": "E"}))["awaiting"],
        true
    );

    call_json(
        &host,
        "documents.saveAs",
        json!({"document": pid, "newFullDocumentName": "/block.opd"}),
    );
    call_json(&host, "documents.save", json!({"document": pid}));
    call_json(&host, "documents.close", json!({"id": pid, "force": false}));
    let reopened = call_json(
        &host,
        "documents.open",
        json!({"fullDocumentName": "/block.opd"}),
    );
    assert_eq!(reopened["dirty"], false);
}

#[test]
fn workspace_host_handles_sketch_features_brep_assembly_and_drawing_wire() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SeqGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "1.0");

    let pid = call_json(
        &host,
        "documents.create",
        json!({"type": "part", "name": "BodyPart"}),
    )["id"]
        .as_u64()
        .unwrap();
    assert!(
        !call_json(&host, "features.list", json!({}))["kinds"]
            .as_array()
            .unwrap()
            .is_empty()
    );

    let sk = call_json(&host, "sketch.create", json!({"plane": "xy"}));
    let sid = sk["sketchIndex"].as_i64().unwrap();
    call_json(
        &host,
        "sketch.addEntity",
        json!({"sketchIndex": sid, "kind": "point", "points": [[1.0, 1.0]]}),
    );
    call_json(
        &host,
        "sketch.addEntity",
        json!({"sketchIndex": sid, "kind": "line", "points": [[0.0, 0.0], [4.0, 0.0]]}),
    );
    call_json(
        &host,
        "sketch.addEntity",
        json!({"sketchIndex": sid, "kind": "line", "points": [[4.0, 0.0], [4.0, 3.0]]}),
    );
    call_json(
        &host,
        "sketch.addEntity",
        json!({"sketchIndex": sid, "kind": "line", "points": [[4.0, 3.0], [0.0, 3.0]]}),
    );
    call_json(
        &host,
        "sketch.addEntity",
        json!({"sketchIndex": sid, "kind": "line", "points": [[0.0, 3.0], [0.0, 0.0]]}),
    );
    assert!(
        !call_json(&host, "sketch.entities", json!({"sketchIndex": sid}))["entities"]
            .as_array()
            .unwrap()
            .is_empty()
    );

    let ext = call_json(
        &host,
        "features.add",
        json!({"kind": "extrude", "args": {"name": "Ext1", "sketchIndex": sid, "distance": 2.0}}),
    );
    let fid = ext["id"].as_u64().unwrap();
    assert_eq!(
        call_json(&host, "features.get", json!({"id": fid}))["feature"]["name"],
        "Ext1"
    );
    call_json(
        &host,
        "features.edit",
        json!({"id": fid, "scalars": [{"index": 0, "value": "5"}]}),
    );
    let props = call_json(&host, "body.physicalProperties", json!({}));
    assert!((props["volumeMm3"].as_f64().unwrap() - 60_000.0).abs() < 10.0);
    assert!((props["densityGCm3"].as_f64().unwrap() - 1.0).abs() < 1e-6);
    assert_eq!(
        call_json(&host, "body.list", json!({}))["bodies"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    assert!(call_json(&host, "model.referenceKeys", json!({}))["bodies"].is_array());
    assert!(call_json(&host, "workSurfaces.list", json!({}))["surfaces"].is_array());

    let prim = call_json(
        &host,
        "brep.createPrimitive",
        json!({"kind": "block", "min": [0.0, 0.0, 0.0], "max": [2.0, 2.0, 2.0]}),
    );
    let handle = prim["handle"].as_i64().unwrap();
    assert_eq!(
        call_json(&host, "brep.list", json!({}))["handles"][0],
        handle
    );
    assert_eq!(
        call_json(&host, "brep.describe", json!({"handle": handle}))["handle"],
        handle
    );
    call_json(&host, "brep.delete", json!({"handle": handle}));

    call_json(
        &host,
        "workPlanes.create",
        json!({"kind": "plane-offset", "refs": ["origin/plane/xy"], "offset": "10 mm"}),
    );
    assert_eq!(
        call_json(&host, "workPlanes.list", json!({}))["planes"]
            .as_array()
            .unwrap()
            .len(),
        4
    );
    call_json(
        &host,
        "workAxes.create",
        json!({"kind": oblikovati_api::types::WORK_AXIS_LINE.0, "origin": [0.0, 0.0, 0.0], "direction": [0.0, 0.0, 1.0]}),
    );
    assert!(
        !call_json(&host, "workAxes.list", json!({}))["axes"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    call_json(
        &host,
        "workPoints.create",
        json!({"kind": oblikovati_api::types::WORK_POINT_POSITION.0, "at": [1.0, 2.0, 3.0]}),
    );
    assert!(
        !call_json(&host, "workPoints.list", json!({}))["points"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    call_json(&host, "documents.update", json!({}));
    call_json(&host, "documents.rebuild", json!({}));
    assert_eq!(
        call_json(&host, "documents.requiresUpdate", json!({}))["requiresUpdate"],
        false
    );

    let asm = call_json(
        &host,
        "documents.create",
        json!({"type": "assembly", "name": "Asm1"}),
    );
    let aid = asm["id"].as_u64().unwrap();
    call_json(&host, "documents.activate", json!({"id": aid}));
    call_json(
        &host,
        "assembly.place",
        json!({"name": "Part:1", "document": pid}),
    );
    assert_eq!(
        call_json(&host, "assembly.occurrences", json!({}))["occurrences"]
            .as_array()
            .unwrap()
            .len(),
        1
    );

    let drw = call_json(
        &host,
        "documents.create",
        json!({"type": "drawing", "name": "Drw1"}),
    );
    let did = drw["id"].as_u64().unwrap();
    call_json(&host, "documents.activate", json!({"id": did}));
    call_json(
        &host,
        "drawing.setModelReference",
        json!({"path": "part.opd"}),
    );
    assert_eq!(
        call_json(&host, "drawing.listSheets", json!({}))["sheets"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
}

#[test]
fn features_list_covers_the_kind_of_each_surfacing_and_freeform_tool() {
    use oblikovati_api::wire::featureargs;

    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SeqGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "1.0");
    let reply = call_json(&host, "features.list", json!({}));
    let listed: Vec<&str> = reply["kinds"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|item| item["kind"].as_str())
        .collect();

    let expected = [
        ("Surface.BoundaryPatch", featureargs::KIND_BOUNDARY_PATCH),
        ("Surface.RuledSurface", featureargs::KIND_RULED_SURFACE),
        ("Surface.NetworkSurface", featureargs::KIND_NETWORK_SURFACE),
        ("Surface.FillSurface", featureargs::KIND_FILL_SURFACE),
        ("Surface.FitSurface", featureargs::KIND_FIT_SURFACE),
        ("Surface.BridgeSurface", featureargs::KIND_BRIDGE_SURFACE),
        ("Surface.Offset", featureargs::KIND_SURFACE_OFFSET),
        ("Surface.Fillet", featureargs::KIND_SURFACE_FILLET),
        ("Surface.Trim", featureargs::KIND_TRIM),
        ("Surface.Extend", featureargs::KIND_EXTEND),
        ("Surface.Align", featureargs::KIND_ALIGN_SURFACE),
        ("Surface.Rebuild", featureargs::KIND_REBUILD_SURFACE),
        ("Surface.Fair", featureargs::KIND_FAIR_SURFACE),
        ("Surface.CvCurve", featureargs::KIND_CV_CURVE),
        ("Surface.EditPointCurve", featureargs::KIND_EDIT_POINT_CURVE),
        ("Surface.BlendCurve", featureargs::KIND_BLEND_CURVE),
        ("Surface.CvSculpt", featureargs::KIND_CV_SCULPT),
        ("Surface.Deform", featureargs::KIND_DEFORM),
        ("Freeform.Box", featureargs::KIND_FREEFORM_BOX),
        ("Freeform.Plane", featureargs::KIND_FREEFORM_PLANE),
        ("Freeform.QuadBall", featureargs::KIND_FREEFORM_QUAD_BALL),
        (
            "Surface.ConvertToBase",
            featureargs::KIND_CONVERT_TO_BASE_FEATURE,
        ),
        ("Surface.Mesh", featureargs::KIND_MESH),
        ("Surface.Stitch", featureargs::KIND_STITCH),
        ("Modify.Sculpt", featureargs::KIND_SCULPT),
    ];

    for (cmd_id, wire_kind) in expected {
        let mut kinds = oblikovati_part::PartFeatureKind::ALL.iter();
        let kind = kinds.find(|kind| kind.command_id() == cmd_id);
        assert_eq!(
            kind.map(|kind| kind.wire_kind()),
            Some(wire_kind),
            "command {cmd_id} must map to {wire_kind}"
        );
        assert!(
            listed.contains(&wire_kind),
            "features.list must include canonical kind {wire_kind}"
        );
    }
}
