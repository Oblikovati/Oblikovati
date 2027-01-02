// SPDX-License-Identifier: GPL-2.0-only
//! `documents.export` through the live host: scope, inactive documents, and refusals.

use crate::{
    host_caller::{call, call_err},
    seq_guids::SeqGuids,
};
use oblikovati_api::{client::Caller, wire::*};
use oblikovati_storage::MemoryDocumentFiles;
use oblikovati_workspace::{Workspace, WorkspaceHost};
use serde_json::{Value, json};

fn create(host: &dyn Caller, kind: &str, name: &str) -> Value {
    let args = json!({"type": kind, "name": name});
    call(host, METHOD_DOCUMENTS_CREATE, args)["id"].clone()
}

fn add_block(host: &dyn Caller, x: f64) {
    let block = json!({"kind": "block", "min": [x, 0, 0], "max": [x + 1.0, 1, 1]});
    let handle = call(host, METHOD_BREP_CREATE_PRIMITIVE, block)["handle"].clone();
    let args = json!({"kind": "nonParametricBaseFeature", "args": {"bodyHandle": handle}});
    call(host, METHOD_FEATURES_ADD, args);
}

#[test]
fn export_writes_the_selected_bodies_of_an_inactive_part() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SeqGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "0.171.0");
    let part = create(&host, "part", "Blocks");
    add_block(&host, 0.0);
    add_block(&host, 3.0);
    let key = call(&host, METHOD_BODY_LIST, json!({}))["bodies"][0]["key"].clone();
    create(&host, "part", "Other");

    let mut args = json!({"path": "all.stl", "format": "stl", "document": part});
    let all = call(&host, METHOD_DOCUMENTS_EXPORT, args.clone());
    assert_eq!(all, json!({"triangleCount": 24}));
    args["path"] = json!("one.stl");
    args["bodyKeys"] = json!([key]);
    let one = call(&host, METHOD_DOCUMENTS_EXPORT, args);
    assert_eq!(one["triangleCount"], 12);
    let others = [
        ("a.igs", "iges"),
        ("a.step", "step"),
        ("a.obj", "obj"),
        ("a.ply", "ply"),
        ("a.3mf", "3mf"),
        ("a.gltf", "gltf"),
        ("a.glb", "glb"),
    ];
    for (path, format) in others {
        let args = json!({"path": path, "format": format, "document": part});
        call(&host, METHOD_DOCUMENTS_EXPORT, args);
    }
    let size = |path: &str| ws.files().get(path).unwrap().len();
    assert_eq!(
        (size("all.stl"), size("one.stl")),
        (84 + 24 * 50, 84 + 12 * 50)
    );
    assert!(
        ws.files()
            .get("a.step")
            .unwrap()
            .starts_with(b"ISO-10303-21;")
    );
    assert!(size("a.igs") > 0);
    let gltf: Value = serde_json::from_slice(&ws.files().get("a.gltf").unwrap()).unwrap();
    assert_eq!(gltf["asset"]["version"], "2.0");
    assert!(ws.files().get("a.glb").unwrap().starts_with(b"glTF"));
}

#[test]
fn export_refuses_a_wrong_target_and_writes_nothing() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SeqGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "0.171.0");
    create(&host, "part", "Empty");
    let refuse = |args: Value| call_err(&host, METHOD_DOCUMENTS_EXPORT, args);
    assert!(refuse(json!({"path": "e.stl", "format": "stl"})).contains("without bodies"));
    add_block(&host, 0.0);
    let save = json!({"newFullDocumentName": "open.obk"});
    call(&host, METHOD_DOCUMENTS_SAVE_AS, save);
    let open = refuse(json!({"path": "open.obk", "format": "step"}));
    assert!(open.contains("not an open document"), "{open}");
    assert!(refuse(json!({"path": " ", "format": "step"})).contains("file path"));
    assert!(refuse(json!({"path": "e.dxf", "format": "dxf"})).contains("dxf"));
    create(&host, "drawing", "Sheet");
    let drawing = refuse(json!({"path": "e.step", "format": "step"}));
    assert!(
        drawing.contains("expected an open Part or Assembly"),
        "{drawing}"
    );
    assert!(!ws.files().contains("e.stl") && !ws.files().contains("e.step"));
}
