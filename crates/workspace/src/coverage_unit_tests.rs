// SPDX-License-Identifier: GPL-2.0-only
//! Targeted unit tests for parameter/asset wire methods, sketch queries/constraints,
//! multi-kind document save/reopen/update flows, and error paths in `oblikovati-workspace`.

use crate::{Workspace, WorkspaceError, WorkspaceHost};
use oblikovati_api::client::Caller;
use oblikovati_foundation::{
    DocumentGuid, DocumentKind, DomainError, GuidSource, IdentityTransitionError,
};
use oblikovati_storage::MemoryDocumentFiles;
use serde_json::{Value, json};
use std::path::Path;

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
    let reply = host
        .call(method, &payload)
        .unwrap_or_else(|e| panic!("wire call {method}({args}) failed: {e}"));
    serde_json::from_slice(&reply).unwrap()
}

#[test]
fn parameter_wire_groups_settings_assets_and_multikind_param_mutations() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SeqGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "1.0");

    call_json(
        &host,
        "documents.create",
        json!({"type": "part", "name": "Params"}),
    );
    for (m, a) in [
        (
            "parameters.add",
            json!({"name": "a", "expression": "10 mm"}),
        ),
        (
            "parameters.add",
            json!({"name": "b", "expression": "20 mm"}),
        ),
        (
            "parameters.convert",
            json!({"name": "a", "targetKind": "reference"}),
        ),
        (
            "parameters.convert",
            json!({"name": "a", "targetKind": "user"}),
        ),
        (
            "parameters.setTolerance",
            json!({"name": "a", "mode": "symmetric", "upper": "0.1 mm", "lower": "0.1 mm"}),
        ),
        (
            "parameters.setExpressionList",
            json!({"name": "a", "expressions": ["10 mm", "15 mm", "20 mm"]}),
        ),
        ("parameters.setSettings", json!({"immediateUpdate": true})),
        (
            "documents.setUnits",
            json!({"length": "mm", "angle": "deg"}),
        ),
        (
            "parameters.update",
            json!({"name": "a", "comment": "updated"}),
        ),
        (
            "parameters.import",
            json!({"xml": "<parameters><parameter name=\"imp1\" expression=\"5 mm\"/></parameters>"}),
        ),
        (
            "parameters.groups.add",
            json!({"internalName": "dims", "displayName": "Dimensions"}),
        ),
        (
            "parameters.groups.setDisplayName",
            json!({"internalName": "dims", "displayName": "Main Dims"}),
        ),
        (
            "parameters.groups.addMember",
            json!({"internalName": "dims", "parameter": "a"}),
        ),
        (
            "parameters.groups.removeMember",
            json!({"internalName": "dims", "parameter": "a"}),
        ),
        ("parameters.groups.delete", json!({"internalName": "dims"})),
        ("parameters.delete", json!({"name": "b"})),
    ] {
        call_json(&host, m, a);
    }

    // Assets: project materials/appearances + assignment + color schemes
    let mat = call_json(
        &host,
        "materials.create",
        json!({"baseId": "steel", "name": "CustomSteel"}),
    );
    let mat_id = mat["id"].as_str().unwrap().to_owned();
    let first_app = call_json(&host, "appearances.list", json!({}))["appearances"][0]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let app = call_json(
        &host,
        "appearances.create",
        json!({"baseId": first_app, "name": "ProjBlue"}),
    );
    let app_id = app["id"].as_str().unwrap().to_owned();
    call_json(&host, "model.assignMaterial", json!({"materialId": mat_id}));
    call_json(
        &host,
        "model.assignAppearance",
        json!({"scope": "part", "appearanceId": app_id}),
    );

    let schemes = call_json(&host, "colorSchemes.list", json!({}));
    if let Some(first) = schemes["schemes"][0]["id"].as_str() {
        call_json(&host, "colorSchemes.setActive", json!({"id": first}));
    }

    // Assembly & Presentation parameter + asset mutations, Drawing refusal
    call_json(
        &host,
        "documents.create",
        json!({"type": "assembly", "name": "Asm"}),
    );
    call_json(
        &host,
        "parameters.add",
        json!({"name": "gap", "expression": "2 mm"}),
    );
    call_json(
        &host,
        "model.assignMaterial",
        json!({"materialId": "steel"}),
    );

    call_json(
        &host,
        "documents.create",
        json!({"type": "presentation", "name": "Pres"}),
    );
    call_json(
        &host,
        "parameters.add",
        json!({"name": "t", "expression": "1"}),
    );
    assert!(
        host.call("model.assignMaterial", br#"{"materialId":"steel"}"#)
            .is_err()
    );

    call_json(
        &host,
        "documents.create",
        json!({"type": "drawing", "name": "Drw"}),
    );
    assert!(
        host.call("parameters.add", br#"{"name":"x","expression":"1"}"#)
            .is_err()
    );
}

#[test]
fn sketch_entities_curves_constraints_dimensions_and_dof_status() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SeqGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "1.0");

    call_json(
        &host,
        "documents.create",
        json!({"type": "part", "name": "SkPart"}),
    );
    call_json(
        &host,
        "parameters.add",
        json!({"name": "rad", "expression": "25 mm"}),
    );

    // Create sketches on XZ, YZ, and XY planes
    let _xz = call_json(&host, "sketch.create", json!({"plane": "xz"}))["sketchIndex"]
        .as_i64()
        .unwrap();
    let _yz = call_json(&host, "sketch.create", json!({"plane": "yz"}))["sketchIndex"]
        .as_i64()
        .unwrap();
    let sid = call_json(&host, "sketch.create", json!({"plane": "xy"}))["sketchIndex"]
        .as_i64()
        .unwrap();

    // Point, lines, circles (parameter-bound, mm, m, in, default, threePoint), arcs (center + threePoint)
    let pt = call_json(
        &host,
        "sketch.addEntity",
        json!({"sketchIndex": sid, "kind": "point", "points": [[5.0, 5.0]]}),
    );
    let line1 = call_json(
        &host,
        "sketch.addEntity",
        json!({"sketchIndex": sid, "kind": "line", "points": [[0.0, 0.0], [4.0, 0.0]]}),
    );
    let line2 = call_json(
        &host,
        "sketch.addEntity",
        json!({"sketchIndex": sid, "kind": "line", "points": [[4.0, 0.0], [4.0, 3.0]]}),
    );
    let c_param = call_json(
        &host,
        "sketch.addEntity",
        json!({"sketchIndex": sid, "kind": "circle", "points": [[1.0, 1.0]], "radius": "rad"}),
    );
    for payload in [
        json!({"sketchIndex": sid, "kind": "circle", "points": [[2.0, 2.0]], "radius": "10 mm"}),
        json!({"sketchIndex": sid, "kind": "circle", "points": [[3.0, 3.0]], "radius": "0.02 m"}),
        json!({"sketchIndex": sid, "kind": "circle", "points": [[4.0, 4.0]], "radius": "1 in"}),
        json!({"sketchIndex": sid, "kind": "circle", "points": [[6.0, 6.0]], "radius": "1 cm"}),
        json!({"sketchIndex": sid, "kind": "circle", "variant": "threePoint", "points": [[0.0, 0.0], [10.0, 0.0], [0.0, 10.0]]}),
        json!({"sketchIndex": sid, "kind": "arc", "points": [[0.0, 0.0], [2.0, 0.0], [0.0, 2.0]]}),
        json!({"sketchIndex": sid, "kind": "arc", "variant": "threePoint", "points": [[0.0, 0.0], [5.0, 5.0], [10.0, 0.0]]}),
    ] {
        call_json(&host, "sketch.addEntity", payload);
    }

    // Constraints: ground (circle & point), horizontal, vertical, coincident
    let c_id = c_param["entityId"].as_u64().unwrap();
    let p_id = pt["entityId"].as_u64().unwrap();
    let l1_id = line1["entityId"].as_u64().unwrap();
    let l2_id = line2["entityId"].as_u64().unwrap();
    let l1_p1 = line1["pointIds"][1].as_u64().unwrap();
    call_json(
        &host,
        "sketch.addConstraint",
        json!({"sketchIndex": sid, "kind": "ground", "entities": [c_id]}),
    );
    call_json(
        &host,
        "sketch.addConstraint",
        json!({"sketchIndex": sid, "kind": "horizontal", "entities": [l1_id]}),
    );
    call_json(
        &host,
        "sketch.addConstraint",
        json!({"sketchIndex": sid, "kind": "vertical", "entities": [l2_id]}),
    );
    call_json(
        &host,
        "sketch.addConstraint",
        json!({"sketchIndex": sid, "kind": "coincident", "entities": [p_id, l1_p1]}),
    );

    // Queries: entities, dimensions, constraint status
    let ents = call_json(&host, "sketch.entities", json!({"sketchIndex": sid}));
    assert!(ents["entities"].as_array().unwrap().len() >= 10);
    let dims = call_json(&host, "sketch.dimensions", json!({"sketchIndex": sid}));
    assert_eq!(dims["dimensions"].as_array().unwrap().len(), 1);
    assert_eq!(dims["dimensions"][0]["name"], "d0");
    assert_eq!(dims["dimensions"][0]["expression"], "rad");
    let status = call_json(
        &host,
        "sketch.constraintStatus",
        json!({"sketchIndex": sid}),
    );
    assert!(status["status"].is_string());

    // Error paths
    assert!(
        host.call(
            "sketch.addEntity",
            br#"{"sketchIndex":0,"kind":"unknown","points":[]}"#
        )
        .is_err()
    );
    assert!(
        host.call(
            "sketch.addConstraint",
            br#"{"sketchIndex":0,"kind":"unknown","entities":[]}"#
        )
        .is_err()
    );
}

#[test]
fn multi_kind_save_reopen_update_auto_link_and_io_rejections() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SeqGuids::default();

    // Error formatting & From<DomainError>
    let dom_err: WorkspaceError = DomainError::Validation {
        subject: "test".into(),
        expected: "valid".into(),
    }
    .into();
    assert!(!dom_err.to_string().is_empty());
    assert!(!WorkspaceError::Io("io".into()).to_string().is_empty());

    // Create, save, close, and reopen all four kinds through WorkspaceHost
    {
        let host = WorkspaceHost::new(&mut ws, &mut guids, "1.0");
        let p = call_json(
            &host,
            "documents.create",
            json!({"type": "part", "name": "P"}),
        )["id"]
            .as_u64()
            .unwrap();
        let sk = call_json(&host, "sketch.create", json!({"plane": "xy"}))["sketchIndex"]
            .as_i64()
            .unwrap();
        for [a, b] in [
            [[0.0, 0.0], [20.0, 0.0]],
            [[20.0, 0.0], [20.0, 20.0]],
            [[20.0, 20.0], [0.0, 20.0]],
            [[0.0, 20.0], [0.0, 0.0]],
        ] {
            call_json(
                &host,
                "sketch.addEntity",
                json!({"sketchIndex": sk, "kind": "line", "points": [a, b]}),
            );
        }
        call_json(
            &host,
            "features.add",
            json!({"kind": "extrude", "args": {"name": "E1", "sketchIndex": sk, "distance": 1.0}}),
        );
        call_json(
            &host,
            "documents.saveAs",
            json!({"document": p, "newFullDocumentName": "/p.opd"}),
        );
        call_json(&host, "documents.rebuild", json!({}));
        assert_eq!(
            call_json(&host, "documents.requiresUpdate", json!({}))["requiresUpdate"],
            false
        );

        let a = call_json(
            &host,
            "documents.create",
            json!({"type": "assembly", "name": "A"}),
        )["id"]
            .as_u64()
            .unwrap();
        call_json(
            &host,
            "assembly.place",
            json!({
                "document": p,
                "name": "P:1",
                "transform": [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0]
            }),
        );
        call_json(
            &host,
            "documents.saveAs",
            json!({"document": a, "newFullDocumentName": "/a.oad"}),
        );

        let d = call_json(
            &host,
            "documents.create",
            json!({"type": "drawing", "name": "D"}),
        )["id"]
            .as_u64()
            .unwrap();
        call_json(
            &host,
            oblikovati_api::wire::METHOD_DRAWING_SET_MODEL_REFERENCE,
            json!({"fullDocumentName": "/p.opd"}),
        );
        call_json(
            &host,
            oblikovati_api::wire::METHOD_DRAWING_VIEWS_ADD_BASE,
            json!({"orientation": "front", "scale": 1.0}),
        );
        call_json(
            &host,
            "documents.saveAs",
            json!({"document": d, "newFullDocumentName": "/d.odd"}),
        );

        let r = call_json(
            &host,
            "documents.create",
            json!({"type": "presentation", "name": "R"}),
        )["id"]
            .as_u64()
            .unwrap();
        call_json(&host, "documents.update", json!({}));
        call_json(
            &host,
            "documents.saveAs",
            json!({"document": r, "newFullDocumentName": "/r.ord"}),
        );

        call_json(&host, "documents.activate", json!({"id": p}));
        for doc_id in [a, d, r] {
            call_json(
                &host,
                "documents.close",
                json!({"id": doc_id, "force": true}),
            );
        }
        // Reopen assembly, drawing, presentation (triggers auto-linking to open /p.opd!)
        let a2 = call_json(
            &host,
            "documents.open",
            json!({"fullDocumentName": "/a.oad"}),
        )["id"]
            .as_u64()
            .unwrap();
        let d2 = call_json(
            &host,
            "documents.open",
            json!({"fullDocumentName": "/d.odd"}),
        )["id"]
            .as_u64()
            .unwrap();
        let r2 = call_json(
            &host,
            "documents.open",
            json!({"fullDocumentName": "/r.ord"}),
        )["id"]
            .as_u64()
            .unwrap();
        assert!(a2 > 0 && d2 > 0 && r2 > 0);
    }

    // Reject legacy unported model.features and invalid document types on open
    ws.files_mut()
        .insert(
            Path::new("/legacy.opd"),
            b"schemaVersion: 1\ndocumentType: 1\ndisplayName: Legacy\nmodel:\n  features:\n    - kind: extrude\n"
                .to_vec(),
        )
        .unwrap();
    assert!(
        ws.open_document(Path::new("/legacy.opd"), "1.0", &mut guids)
            .is_err()
    );

    ws.files_mut()
        .insert(
            Path::new("/bad.opd"),
            b"schemaVersion: 1\ndocumentType: 99\ndisplayName: Bad\n".to_vec(),
        )
        .unwrap();
    assert!(
        ws.open_document(Path::new("/bad.opd"), "1.0", &mut guids)
            .is_err()
    );
    assert_eq!(DocumentKind::Part.to_wire().0, 1);
}
