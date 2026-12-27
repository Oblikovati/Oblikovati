// SPDX-License-Identifier: GPL-2.0-only
//! `documents.export` of an assembly keeps the places and the names of its components (#4392).

use crate::{
    document_import_host::scratch_file,
    host_caller::{call, call_err},
    seq_guids::SeqGuids,
};
use oblikovati_api::{client::Caller, wire::*};
use oblikovati_storage::NativeDocumentFiles;
use oblikovati_workspace::{Workspace, WorkspaceHost};
use serde_json::{Value, json};

fn create(host: &dyn Caller, kind: &str, name: &str) -> Value {
    let args = json!({"type": kind, "name": name});
    call(host, METHOD_DOCUMENTS_CREATE, args)["id"].clone()
}

fn place(host: &dyn Caller, document: &Value, name: &str, x: f64) {
    let pose = [
        1., 0., 0., x, 0., 1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.,
    ];
    let args = json!({"document": document, "name": name, "transform": pose});
    call(host, METHOD_ASSEMBLY_PLACE, args);
}

/// "Rack" has the subassembly "Pair:1" at x = 10 cm. It has two blocks of 1 cm³ at 0 and 4 cm.
fn rack(host: &dyn Caller) {
    let block = create(host, "part", "Block");
    let body = json!({"kind": "block", "min": [0, 0, 0], "max": [1, 1, 1]});
    let handle = call(host, METHOD_BREP_CREATE_PRIMITIVE, body)["handle"].clone();
    let args = json!({"kind": "nonParametricBaseFeature", "args": {"bodyHandle": handle}});
    call(host, METHOD_FEATURES_ADD, args);
    let pair = create(host, "assembly", "Pair");
    place(host, &block, "Block:1", 0.0);
    place(host, &block, "Block:2", 4.0);
    create(host, "assembly", "Rack");
    place(host, &pair, "Pair:1", 10.0);
}

fn import(host: &dyn Caller, path: &std::path::Path, format: &str) -> usize {
    create(host, "part", "Read");
    let args = json!({"path": path, "format": format});
    call(host, METHOD_DOCUMENTS_IMPORT, args);
    let bodies = call(host, METHOD_BODY_LIST, json!({}))["bodies"].clone();
    bodies.as_array().unwrap().len()
}

/// The range of all bodies along X, in cm.
fn range(host: &dyn Caller, bodies: usize) -> [f64; 2] {
    let one = |index| {
        let args = json!({"bodyIndex": index, "precise": true});
        let found = call(host, METHOD_BODY_RANGE_BOX, args);
        ["min", "max"].map(|end| found[end][0].as_f64().unwrap())
    };
    let empty = [f64::INFINITY, f64::NEG_INFINITY];
    let ranges = (0..bodies).map(one);
    ranges.fold(empty, |all, it| [all[0].min(it[0]), all[1].max(it[1])])
}

fn volume_mm3(host: &dyn Caller, bodies: usize) -> f64 {
    let one = |index| {
        let args = json!({"bodyIndex": index});
        let found = call(host, METHOD_BODY_PHYSICAL_PROPS, args);
        found["volumeMm3"].as_f64().unwrap()
    };
    (0..bodies).map(one).sum()
}

#[test]
fn an_assembly_file_has_its_components_at_their_places() {
    for format in ["step", "stl"] {
        let mut ws = Workspace::new(NativeDocumentFiles);
        let mut guids = SeqGuids::default();
        let host = WorkspaceHost::new(&mut ws, &mut guids, "0.171.0");
        rack(&host);
        let path = scratch_file(&format!("rack.{format}"));
        let args = json!({"path": path, "format": format});
        let reply = call(&host, METHOD_DOCUMENTS_EXPORT, args);
        assert_eq!(reply["warnings"], Value::Null, "{format}");
        let bodies = import(&host, &path, format);
        std::fs::remove_file(&path).unwrap();
        let [low, high] = range(&host, bodies);
        assert!((low - 10.0).abs() < 1e-4, "{format}: {low}");
        assert!((high - 15.0).abs() < 1e-4, "{format}: {high}");
        let volume = volume_mm3(&host, bodies);
        assert!((volume - 2000.0).abs() < 1e-3, "{format}: {volume}");
    }
}

#[test]
fn a_step_assembly_has_one_product_for_a_part_that_it_uses_two_times() {
    let mut ws = Workspace::new(NativeDocumentFiles);
    let mut guids = SeqGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "0.171.0");
    rack(&host);
    let path = scratch_file("Rack names.step");
    let args = json!({"path": path, "format": "step"});
    call(&host, METHOD_DOCUMENTS_EXPORT, args);
    let text = std::fs::read_to_string(&path).unwrap();
    std::fs::remove_file(&path).unwrap();
    let count = |wanted: &str| text.matches(wanted).count();
    assert_eq!(count("MANIFOLD_SOLID_BREP("), 1);
    assert_eq!(count("= NEXT_ASSEMBLY_USAGE_OCCURRENCE("), 3);
    for name in ["'Block:1'", "'Block:2'", "'Pair:1'", "'Block'", "'Pair'"] {
        assert!(count(name) > 0, "no {name}");
    }
}

#[test]
fn a_gltf_assembly_keeps_component_names_and_writes_glb() {
    let mut ws = Workspace::new(NativeDocumentFiles);
    let mut guids = SeqGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "0.171.0");
    rack(&host);
    let gltf_path = scratch_file("rack.gltf");
    let reply = call(
        &host,
        METHOD_DOCUMENTS_EXPORT,
        json!({"path": gltf_path, "format": "gltf"}),
    );
    assert_eq!(reply["triangleCount"], 24);
    assert_eq!(reply["warnings"], Value::Null);
    let doc: Value = serde_json::from_slice(&std::fs::read(&gltf_path).unwrap()).unwrap();
    std::fs::remove_file(&gltf_path).unwrap();
    assert_eq!(doc["asset"]["version"], "2.0");
    let nodes: Vec<&str> = doc["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|n| n["name"].as_str())
        .collect();
    let root_name = gltf_path.file_stem().unwrap().to_str().unwrap();
    for expected in [root_name, "Pair:1", "Block:1", "Block:2"] {
        assert!(nodes.contains(&expected), "{nodes:?}");
    }
    assert_eq!(doc["meshes"][0]["name"], "Block");
    let glb_path = scratch_file("rack.glb");
    let reply = call(
        &host,
        METHOD_DOCUMENTS_EXPORT,
        json!({"path": glb_path, "format": "glb"}),
    );
    assert_eq!(reply["triangleCount"], 24);
    assert!(std::fs::read(&glb_path).unwrap().starts_with(b"glTF"));
    std::fs::remove_file(&glb_path).unwrap();
}

#[test]
fn an_assembly_exports_iges_obj_ply_and_3mf_with_real_geometry() {
    let mut ws = Workspace::new(NativeDocumentFiles);
    let mut guids = SeqGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "0.171.0");
    rack(&host);

    let iges_path = scratch_file("rack.igs");
    let reply = call(
        &host,
        METHOD_DOCUMENTS_EXPORT,
        json!({"path": iges_path, "format": "iges"}),
    );
    assert!(
        reply["triangleCount"].is_null() || reply["triangleCount"] == 0,
        "{reply}"
    );
    assert_eq!(reply["warnings"], Value::Null);
    let iges = std::fs::read_to_string(&iges_path).unwrap();
    std::fs::remove_file(&iges_path).unwrap();
    assert!(iges.len() > 80 && iges.contains("2HMM"), "iges: {iges}");

    for (ext, format, prefix) in [
        ("obj", "obj", None),
        ("ply", "ply", Some(&b"ply\n"[..])),
        ("3mf", "3mf", Some(&b"PK\x03\x04"[..])),
    ] {
        let path = scratch_file(&format!("rack.{ext}"));
        let reply = call(
            &host,
            METHOD_DOCUMENTS_EXPORT,
            json!({"path": path, "format": format}),
        );
        assert_eq!(reply["triangleCount"], 24, "{format}");
        assert_eq!(reply["warnings"], Value::Null, "{format}");
        let bytes = std::fs::read(&path).unwrap();
        std::fs::remove_file(&path).unwrap();
        assert!(!bytes.is_empty(), "{format}");
        if let Some(magic) = prefix {
            assert!(bytes.starts_with(magic), "{format}: unexpected header");
        } else {
            let text = std::str::from_utf8(&bytes).unwrap();
            assert!(text.contains("v ") && text.contains("f "), "obj");
        }
    }
}

#[test]
fn an_assembly_refuses_body_keys_and_a_missing_body() {
    let mut ws = Workspace::new(NativeDocumentFiles);
    let mut guids = SeqGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "0.171.0");
    rack(&host);
    let keys = json!({"path": "never.step", "format": "step", "bodyKeys": ["beef"]});
    assert!(call_err(&host, METHOD_DOCUMENTS_EXPORT, keys).contains("beef"));
    create(&host, "assembly", "Empty");
    let args = json!({"path": "never.step", "format": "step"});
    let refusal = call_err(&host, METHOD_DOCUMENTS_EXPORT, args);
    assert!(refusal.contains("assembly without bodies"), "{refusal}");
}
