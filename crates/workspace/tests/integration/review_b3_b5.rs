// SPDX-License-Identifier: GPL-2.0-only
//! Regression tests for review items `B3` (read-only Assembly/Drawing queries, all 11 Drawing
//! routes, live dependency re-linking, lazy Part evaluation), `B4` (canonical wire DTOs),
//! and `B5` (unit-expression feature args & uniform `UnitsOfMeasure` sketch coordinates).

use oblikovati_api::{
    client::Caller,
    types::{FRONT_VIEW_ORIENTATION, ISO_TOP_RIGHT_VIEW_ORIENTATION, WIREFRAME_RENDERING},
    wire::{
        BodyListResult, CameraView, DisplayModeView, ListDisplayModesResult,
        METHOD_ASSEMBLY_OCCURRENCES, METHOD_ASSEMBLY_PLACE, METHOD_DRAWING_ADD_DEFAULT_BORDER,
        METHOD_DRAWING_ADD_SHEET, METHOD_DRAWING_ANNOTATIONS_ADD_CENTERLINES,
        METHOD_DRAWING_ANNOTATIONS_ADD_NOTE, METHOD_DRAWING_ANNOTATIONS_DELETE,
        METHOD_DRAWING_ANNOTATIONS_LIST, METHOD_DRAWING_LIST_SHEETS, METHOD_DRAWING_REMOVE_SHEET,
        METHOD_DRAWING_SET_ACTIVE_SHEET, METHOD_DRAWING_SET_MODEL_REFERENCE,
        METHOD_DRAWING_SET_SHEET_REVISION, METHOD_DRAWING_SET_TITLE_BLOCK,
        METHOD_DRAWING_STYLES_GET_ACTIVE_STYLE, METHOD_DRAWING_STYLES_LIST_STANDARDS,
        METHOD_DRAWING_VIEWS_ADD_BASE, METHOD_DRAWING_VIEWS_LIST, MassPropertiesResult,
    },
};
use oblikovati_foundation::{DocumentGuid, DocumentId, GuidSource, IdentityTransitionError};
use oblikovati_storage::MemoryDocumentFiles;
use oblikovati_workspace::{DomainEvent, Workspace, WorkspaceHost};
use serde_json::{Value, json};

#[derive(Default)]
struct SeqGuids(u64);

impl GuidSource for SeqGuids {
    fn generate(&mut self) -> Result<DocumentGuid, IdentityTransitionError> {
        self.0 += 1;
        Ok(format!("88880000-0000-4000-8000-{:012x}", self.0)
            .parse()
            .unwrap())
    }
}

fn call_ok(caller: &dyn Caller, method: &str, args: Value) -> Value {
    let raw = caller
        .call(method, serde_json::to_string(&args).unwrap().as_bytes())
        .unwrap_or_else(|e| panic!("{method} failed: {e}"));
    serde_json::from_slice(&raw).unwrap()
}

fn call_err(caller: &dyn Caller, method: &str, args: Value) {
    assert!(
        caller
            .call(method, serde_json::to_string(&args).unwrap().as_bytes())
            .is_err(),
        "{method} should have failed"
    );
}

fn add_rect_mm(host: &dyn Caller, sid: i64, w: f64, h: f64) {
    let (w, h) = (w / 10.0, h / 10.0);
    for [a, b] in [
        [[0.0, 0.0], [w, 0.0]],
        [[w, 0.0], [w, h]],
        [[w, h], [0.0, h]],
        [[0.0, h], [0.0, 0.0]],
    ] {
        call_ok(
            host,
            "sketch.addEntity",
            json!({"sketchIndex": sid, "kind": "line", "points": [a, b]}),
        );
    }
}

#[test]
fn b3_readonly_queries_drawing_routes_live_relink_and_lazy_part_eval() {
    let inventory = WorkspaceHost::<MemoryDocumentFiles>::supported_methods();
    for m in [
        METHOD_DRAWING_ADD_SHEET,
        METHOD_DRAWING_REMOVE_SHEET,
        METHOD_DRAWING_SET_ACTIVE_SHEET,
        METHOD_DRAWING_SET_TITLE_BLOCK,
        METHOD_DRAWING_SET_SHEET_REVISION,
        METHOD_DRAWING_ADD_DEFAULT_BORDER,
        METHOD_DRAWING_STYLES_LIST_STANDARDS,
        METHOD_DRAWING_STYLES_GET_ACTIVE_STYLE,
        METHOD_DRAWING_ANNOTATIONS_ADD_NOTE,
        METHOD_DRAWING_ANNOTATIONS_ADD_CENTERLINES,
        METHOD_DRAWING_ANNOTATIONS_DELETE,
    ] {
        assert!(
            inventory.iter().any(|x| x == m),
            "missing drawing route {m}"
        );
    }

    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SeqGuids::default();
    let mut sub = ws.events().subscribe();
    let (pid, aid, did) = {
        let host = WorkspaceHost::new(&mut ws, &mut guids, "1.0");
        let pid = call_ok(
            &host,
            "documents.create",
            json!({"type": "part", "name": "SrcPart"}),
        )["id"]
            .as_u64()
            .unwrap();
        let sk = call_ok(&host, "sketch.create", json!({"plane": "xy"}))["sketchIndex"]
            .as_i64()
            .unwrap();
        add_rect_mm(&host, sk, 40.0, 30.0);
        call_ok(
            &host,
            "features.add",
            json!({"kind": "extrude", "args": {"sketchIndex": sk, "distance": "20 mm"}}),
        );
        // Deliberately do NOT call documents.update before linking & projecting Drawing.
        call_ok(
            &host,
            "documents.saveAs",
            json!({"document": pid, "newFullDocumentName": "/src.opd"}),
        );

        let aid = call_ok(
            &host,
            "documents.create",
            json!({"type": "assembly", "name": "Asm"}),
        )["id"]
            .as_u64()
            .unwrap();
        let eye = [
            1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
        ];
        call_ok(
            &host,
            METHOD_ASSEMBLY_PLACE,
            json!({"document": pid, "name": "Inst1", "transform": eye}),
        );
        call_ok(
            &host,
            "documents.saveAs",
            json!({"document": aid, "newFullDocumentName": "/asm.oad"}),
        );

        let did = call_ok(
            &host,
            "documents.create",
            json!({"type": "drawing", "name": "Drw"}),
        )["id"]
            .as_u64()
            .unwrap();
        call_ok(
            &host,
            METHOD_DRAWING_SET_MODEL_REFERENCE,
            json!({"fullDocumentName": "/src.opd"}),
        );
        let base = call_ok(
            &host,
            METHOD_DRAWING_VIEWS_ADD_BASE,
            json!({"name": "Front", "orientation": "front", "scale": 1.0, "centerXMm": 100.0, "centerYMm": 100.0}),
        );
        assert!(base["view"]["visibleCount"].as_i64().unwrap() > 0);
        call_ok(
            &host,
            METHOD_DRAWING_ADD_SHEET,
            json!({"name": "Sheet:2", "size": "a3", "orientation": "landscape"}),
        );
        call_ok(
            &host,
            METHOD_DRAWING_SET_ACTIVE_SHEET,
            json!({"name": "Sheet:1"}),
        );
        call_ok(
            &host,
            METHOD_DRAWING_SET_TITLE_BLOCK,
            json!({"sheet": "Sheet:1", "location": "bottomRight"}),
        );
        call_ok(
            &host,
            METHOD_DRAWING_SET_SHEET_REVISION,
            json!({"sheet": "Sheet:1", "revision": "B"}),
        );
        call_ok(
            &host,
            METHOD_DRAWING_ADD_DEFAULT_BORDER,
            json!({"sheet": "Sheet:1", "hZones": 6, "vZones": 4}),
        );
        call_ok(
            &host,
            METHOD_DRAWING_REMOVE_SHEET,
            json!({"name": "Sheet:2"}),
        );
        call_ok(
            &host,
            METHOD_DRAWING_ANNOTATIONS_ADD_NOTE,
            json!({"name": "N1", "xMm": 50.0, "yMm": 50.0, "text": "ISO"}),
        );
        call_ok(
            &host,
            METHOD_DRAWING_ANNOTATIONS_ADD_CENTERLINES,
            json!({"name": "CL1", "viewName": "Front"}),
        );
        call_ok(
            &host,
            METHOD_DRAWING_ANNOTATIONS_DELETE,
            json!({"name": "N1"}),
        );
        call_ok(
            &host,
            "documents.saveAs",
            json!({"document": did, "newFullDocumentName": "/drw.odd"}),
        );
        (pid, aid, did)
    };

    let p_id = DocumentId::new(pid).unwrap();
    let a_id = DocumentId::new(aid).unwrap();
    let d_id = DocumentId::new(did).unwrap();
    assert_eq!(ws.dependencies().primary_source_of(d_id), Some(p_id));
    assert_eq!(ws.dependencies().primary_source_of(a_id), Some(p_id));

    let drw_gen = ws.document(d_id).unwrap().generation();
    let asm_gen = ws.document(a_id).unwrap().generation();
    let _ = ws.events().drain_for(&mut sub);
    {
        let host = WorkspaceHost::new(&mut ws, &mut guids, "1.0");
        call_ok(&host, METHOD_DRAWING_LIST_SHEETS, json!({}));
        call_ok(&host, METHOD_DRAWING_VIEWS_LIST, json!({}));
        call_ok(&host, METHOD_DRAWING_ANNOTATIONS_LIST, json!({}));
        call_ok(&host, METHOD_DRAWING_STYLES_LIST_STANDARDS, json!({}));
        call_ok(&host, METHOD_DRAWING_STYLES_GET_ACTIVE_STYLE, json!({}));
        call_ok(&host, "documents.activate", json!({"id": aid}));
        call_ok(&host, METHOD_ASSEMBLY_OCCURRENCES, json!({}));
    }
    assert_eq!(ws.document(d_id).unwrap().generation(), drw_gen);
    assert!(!ws.document(d_id).unwrap().is_dirty());
    assert_eq!(ws.document(a_id).unwrap().generation(), asm_gen);
    assert!(!ws.document(a_id).unwrap().is_dirty());
    assert!(
        ws.events()
            .drain_for(&mut sub)
            .iter()
            .all(|e| !matches!(e, DomainEvent::DocumentCommitted { .. }))
    );
}

#[test]
fn b4_and_b5_canonical_wire_dtos_unit_expressions_and_consistent_sketch_units() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SeqGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "1.0");

    call_err(&host, "documents.active", json!({}));
    call_err(&host, "camera.get", json!({}));
    call_err(&host, "camera.set", json!({}));

    call_ok(
        &host,
        "documents.create",
        json!({"type": "part", "name": "B45"}),
    );
    call_ok(
        &host,
        "model.assignMaterial",
        json!({"materialId": "steel"}),
    );

    let cam: CameraView = serde_json::from_value(call_ok(
        &host,
        "view.setCamera",
        json!({
            "eye": [12.0, 8.0, 6.0],
            "target": [0.0, 0.0, 0.0],
            "up": [0.0, 1.0, 0.0],
            "fov": 0.75
        }),
    ))
    .unwrap();
    assert!((cam.eye.x - 12.0).abs() < 1e-9);
    let orient: CameraView = serde_json::from_value(call_ok(
        &host,
        "view.setOrientation",
        json!({"orientation": FRONT_VIEW_ORIENTATION.0}),
    ))
    .unwrap();
    assert!((orient.eye.z - 10.0).abs() < 1e-9);
    let _: CameraView = serde_json::from_value(call_ok(
        &host,
        "view.setOrientation",
        json!({"orientation": ISO_TOP_RIGHT_VIEW_ORIENTATION.0}),
    ))
    .unwrap();
    let dm: DisplayModeView = serde_json::from_value(call_ok(
        &host,
        "view.setDisplayMode",
        json!({"mode": WIREFRAME_RENDERING.0}),
    ))
    .unwrap();
    assert_eq!(dm.mode, WIREFRAME_RENDERING);
    let modes: ListDisplayModesResult =
        serde_json::from_value(call_ok(&host, "view.listDisplayModes", json!({}))).unwrap();
    assert!(
        modes
            .modes
            .unwrap()
            .iter()
            .any(|m| m.active && m.mode == WIREFRAME_RENDERING)
    );

    let exec = call_ok(&host, "commands.execute", json!({"id": "Create.Extrude"}));
    assert_eq!(exec, json!({"ok": true}));

    let sk = call_ok(&host, "sketch.create", json!({"plane": "xy"}))["sketchIndex"]
        .as_i64()
        .unwrap();
    add_rect_mm(&host, sk, 40.0, 30.0);
    call_ok(
        &host,
        "features.add",
        json!({"kind": "extrude", "args": {"sketchIndex": sk, "distance": "20 mm"}}),
    );
    let bodies: BodyListResult =
        serde_json::from_value(call_ok(&host, "body.list", json!({}))).unwrap();
    assert_eq!(bodies.bodies.unwrap().len(), 1);

    let props: MassPropertiesResult =
        serde_json::from_value(call_ok(&host, "body.physicalProperties", json!({}))).unwrap();
    assert!((props.volume_mm3 - 24_000.0).abs() < 10.0);
    assert!((props.density_g_cm3 - 7.87).abs() < 1e-3);
    assert!((props.mass_g - 24.0 * 7.87).abs() < 0.2);
    call_err(
        &host,
        "body.physicalProperties",
        json!({"accuracy": "bogus"}),
    );

    let edge_key = call_ok(&host, "model.referenceKeys", json!({}))["bodies"][0]["edges"][0]["key"]
        .as_str()
        .unwrap()
        .to_owned();
    call_err(
        &host,
        "features.add",
        json!({"kind": "fillet", "args": {"edgeRefs": [edge_key], "radius": "not-a-length"}}),
    );
    let fillet = call_ok(
        &host,
        "features.add",
        json!({"kind": "fillet", "args": {"edgeRefs": [edge_key], "radius": "1 mm"}}),
    );
    assert_eq!(fillet["kind"], "fillet");
}
