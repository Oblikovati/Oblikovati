// SPDX-License-Identifier: GPL-2.0-only
//! `dynamicSection.set`, `get`, and `clear` through the host, with Undo (#4405).
use crate::surfacing_f11_mesh_host::{MeshGuids, call, call_err};
use oblikovati_api::wire::*;
use oblikovati_storage::MemoryDocumentFiles;
use oblikovati_workspace::{Workspace, WorkspaceHost};
use serde_json::json;

#[test]
fn a_program_shows_sections_and_undo_brings_them_back() {
    let mut workspace = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = MeshGuids::default();
    let host = WorkspaceHost::new(&mut workspace, &mut guids, "test");
    let part = json!({ "type": "part", "name": "Sections" });
    call(&host, METHOD_DOCUMENTS_CREATE, part);
    let pipe = json!({ "shape": "cylinder", "radius": "2 cm", "height": "10 cm",
        "position": [0, 0, 0], "axis": [1, 0, 0] });
    let pipe = json!({ "kind": "surfacePrimitive", "args": pipe });
    let pipe = call(&host, METHOD_FEATURES_ADD, pipe);
    let nothing = call(&host, METHOD_DYNAMIC_SECTION_GET, json!({}));
    assert_eq!(nothing["active"], false);

    let sections = json!({ "surfaces": [{ "featureId": pipe["id"] }], "origin": [2, 0, 0],
        "normal": [1, 0, 0], "planeCount": 5, "stepSize": "10 mm" });
    let shown = call(&host, METHOD_DYNAMIC_SECTION_SET, sections.clone());
    let curves = shown["curves"].as_array().expect("curves");
    let planes = curves.iter().filter_map(|it| it["planeIndex"].as_i64());
    assert_eq!(planes.max(), Some(4));
    assert_eq!(call(&host, METHOD_DYNAMIC_SECTION_GET, json!({})), shown);

    let mut wrong = sections;
    wrong["planeCount"] = json!(0);
    let refused = call_err(&host, METHOD_DYNAMIC_SECTION_SET, wrong);
    assert!(refused.contains("planeCount"), "{refused}");
    assert_eq!(call(&host, METHOD_DYNAMIC_SECTION_GET, json!({})), shown);

    let cleared = call(&host, METHOD_DYNAMIC_SECTION_CLEAR, json!({}));
    assert_eq!(cleared["active"], false);
    call(&host, METHOD_TRANSACTION_UNDO, json!({}));
    assert_eq!(call(&host, METHOD_DYNAMIC_SECTION_GET, json!({})), shown);
}
