// SPDX-License-Identifier: GPL-2.0-only
//! One import makes more than one body, and each one has its own name in a 3D sketch (#4377).

use crate::{
    document_import_host::scratch_file,
    host_caller::{call, call_err},
    mass_rollup_host::create_document,
    seq_guids::SeqGuids,
};
use oblikovati_api::{client::Caller, wire::*};
use oblikovati_storage::NativeDocumentFiles;
use oblikovati_workspace::{Workspace, WorkspaceHost};
use serde_json::{Value, json};
use std::path::Path;

/// Write two blocks to `path`: from x = 0 cm to 2 cm, and from x = 5 cm to 7 cm.
fn export_two_blocks(host: &dyn Caller, path: &Path) {
    create_document(host, "part", "Blocks");
    for x in [0, 5] {
        let block = json!({"kind": "block", "min": [x, 0, 0], "max": [x + 2, 2, 2]});
        let handle = call(host, METHOD_BREP_CREATE_PRIMITIVE, block)["handle"].clone();
        let feature = json!({"kind": "nonParametricBaseFeature", "args": {"bodyHandle": handle}});
        call(host, METHOD_FEATURES_ADD, feature);
    }
    let args = json!({"path": path, "format": "step"});
    call(host, METHOD_DOCUMENTS_EXPORT, args);
}

fn silhouette(body: &str) -> Value {
    json!({"sketchIndex": 0, "kind": "silhouette", "faceRefs": [body], "viewDir": [0, 1, 0]})
}

#[test]
fn a_silhouette_takes_the_second_body_of_an_import_by_its_name() {
    let mut ws = Workspace::new(NativeDocumentFiles);
    let mut guids = SeqGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "0.172.0");
    let path = scratch_file("two-blocks.step");
    export_two_blocks(&host, &path);
    create_document(&host, "part", "Target");
    let args = json!({"path": path, "format": "step"});
    let reply = call(&host, METHOD_DOCUMENTS_IMPORT, args);
    std::fs::remove_file(&path).unwrap();
    assert_eq!(reply["bodyCount"], 2, "{reply}");
    let bodies = call(&host, METHOD_BODY_LIST, json!({}))["bodies"].clone();
    let second = bodies[1]["name"].as_str().unwrap();
    assert_ne!(bodies[0]["name"], second, "{bodies}");

    call(&host, METHOD_SKETCH3_D_CREATE, json!({}));
    call(
        &host,
        METHOD_SKETCH3_D_ADD_SURFACE_CURVE,
        silhouette(second),
    );
    let drawn = call(&host, METHOD_SKETCH3_D_ENTITIES, json!({"sketchIndex": 0}));
    let curves = drawn["entities"].as_array().unwrap().iter();
    let points = curves
        .filter_map(|curve| curve["points"].as_array())
        .flatten();
    let x: Vec<f64> = points.map(|point| point[0].as_f64().unwrap()).collect();
    assert!(
        !x.is_empty() && x.iter().all(|x| *x > 4.9),
        "{x:?} of {drawn}"
    );
    let refusal = call_err(
        &host,
        METHOD_SKETCH3_D_ADD_SURFACE_CURVE,
        silhouette("Solid9"),
    );
    assert!(refusal.contains("Solid9"), "{refusal}");
}
