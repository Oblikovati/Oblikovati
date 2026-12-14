// SPDX-License-Identifier: GPL-2.0-only
//! Headless `WorkspaceHost` integration tests for `#4260` (F13: Studio Shell, Layers/Collections,
//! Display Modes & Studio Shadows).

use oblikovati_api::{
    client::Caller,
    types::{GROUND_SHADOW, SHADED_RENDERING},
    wire::{
        featureargs::{self, NetworkSurface},
        *,
    },
};
use oblikovati_foundation::{DocumentGuid, GuidSource, IdentityTransitionError};
use oblikovati_storage::MemoryDocumentFiles;
use oblikovati_workspace::{Workspace, WorkspaceHost};
use serde::Serialize;
use serde_json::{Value, json};

#[derive(Default)]
struct StudioGuids(u64);

impl GuidSource for StudioGuids {
    fn generate(&mut self) -> Result<DocumentGuid, IdentityTransitionError> {
        self.0 += 1;
        Ok(format!("66660000-0000-4000-8000-{:012x}", self.0)
            .parse()
            .unwrap())
    }
}

fn call(host: &dyn Caller, method: &str, payload: Value) -> Value {
    let raw = serde_json::to_vec(&payload).expect("encode");
    let reply = host
        .call(method, &raw)
        .unwrap_or_else(|e| panic!("{method} failed: {e}"));
    serde_json::from_slice(&reply).expect("decode")
}

fn call_err(host: &dyn Caller, method: &str, payload: Value) -> String {
    let raw = serde_json::to_vec(&payload).expect("encode");
    host.call(method, &raw)
        .expect_err("expected error")
        .to_string()
}

fn add_dto<T: featureargs::Arg + Serialize>(host: &dyn Caller, dto: &T) -> Value {
    call(
        host,
        METHOD_FEATURES_ADD,
        json!({ "kind": dto.kind(), "args": dto }),
    )
}

fn planar_network(z: f64) -> NetworkSurface {
    NetworkSurface {
        u_curves: Some(vec![
            Some(vec![Some(vec![0.0, 0.0, z]), Some(vec![4.0, 0.0, z])]),
            Some(vec![Some(vec![0.0, 4.0, z]), Some(vec![4.0, 4.0, z])]),
        ]),
        v_curves: None,
    }
}

#[test]
fn surfacing_f13_collections_lifecycle_display_modes_and_shadows() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = StudioGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "test");
    call(
        &host,
        METHOD_DOCUMENTS_CREATE,
        json!({ "type": "part", "name": "F13Studio" }),
    );
    add_dto(&host, &planar_network(0.0));
    add_dto(&host, &planar_network(1.0));
    let bodies = call(&host, METHOD_BODY_LIST, json!({}));
    let k0 = bodies["bodies"][0]["key"].as_str().unwrap().to_owned();
    let k1 = bodies["bodies"][1]["key"].as_str().unwrap().to_owned();

    // Create two layers; body keys are mutually exclusive across layers.
    let c1 = call(
        &host,
        METHOD_COLLECTIONS_CREATE,
        json!({ "name": "ClassA_Exterior", "visible": true, "bodyKeys": [&k0] }),
    );
    let id1 = c1["collection"]["id"].as_str().unwrap().to_owned();
    assert_eq!(c1["collection"]["name"], "ClassA_Exterior");

    let c2 = call(
        &host,
        METHOD_COLLECTIONS_CREATE,
        json!({ "name": "Reference_Scan", "referenceLock": true, "bodyKeys": [&k1] }),
    );
    let id2 = c2["collection"]["id"].as_str().unwrap().to_owned();

    // Move k1 into c1 via assignBodies("add") -> detached from c2.
    let assigned = call(
        &host,
        METHOD_COLLECTIONS_ASSIGN_BODIES,
        json!({ "id": &id1, "mode": "add", "bodyKeys": [&k1] }),
    );
    assert_eq!(
        assigned["collection"]["bodyKeys"].as_array().unwrap().len(),
        2
    );

    // Rename & set properties.
    let renamed = call(
        &host,
        METHOD_COLLECTIONS_RENAME,
        json!({ "id": &id1, "name": "Body_Exterior" }),
    );
    assert_eq!(renamed["collection"]["name"], "Body_Exterior");

    let props = call(
        &host,
        METHOD_COLLECTIONS_SET_PROPERTIES,
        json!({
            "id": &id1,
            "visible": false,
            "referenceLock": true,
            "color": { "red": 40, "green": 120, "blue": 220 }
        }),
    );
    assert_eq!(props["collection"]["visible"], false);
    assert_eq!(props["collection"]["referenceLock"], true);

    // Delete c2 & verify list returns 1 remaining collection.
    let deleted = call(&host, METHOD_COLLECTIONS_DELETE, json!({ "id": &id2 }));
    assert_eq!(deleted["deleted"], true);
    let listed = call(&host, METHOD_COLLECTIONS_LIST, json!({}));
    assert_eq!(listed["collections"].as_array().unwrap().len(), 1);

    // Display mode + studio shadow settings round-trip.
    let modes = call(&host, METHOD_VIEW_LIST_DISPLAY_MODES, json!({}));
    assert!(!modes["modes"].as_array().unwrap().is_empty());
    let set_mode = call(
        &host,
        METHOD_VIEW_SET_DISPLAY_MODE,
        json!({ "mode": SHADED_RENDERING.0 }),
    );
    assert_eq!(set_mode["mode"], SHADED_RENDERING.0);
    assert_eq!(
        call(&host, METHOD_VIEW_GET_DISPLAY_MODE, json!({}))["mode"],
        SHADED_RENDERING.0
    );

    let set_sh = call(
        &host,
        METHOD_VIEW_SET_SHADOWS,
        json!({
            "groundShadow": GROUND_SHADOW.0,
            "objectShadows": true,
            "ambientShadows": true,
            "density": 0.65,
            "softness": 0.4
        }),
    );
    assert_eq!(set_sh["groundShadow"], GROUND_SHADOW.0);
    assert!((set_sh["density"].as_f64().unwrap() - 0.65).abs() < 1e-6);
    assert_eq!(
        call(&host, METHOD_VIEW_GET_SHADOWS, json!({}))["ambientShadows"],
        true
    );
}

#[test]
fn surfacing_f13_declines_duplicate_collection_names_invalid_mode_and_bad_shadows() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = StudioGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "test");
    call(
        &host,
        METHOD_DOCUMENTS_CREATE,
        json!({ "type": "part", "name": "F13Errors" }),
    );
    let created = call(
        &host,
        METHOD_COLLECTIONS_CREATE,
        json!({ "name": "LayerA" }),
    );
    let id = created["collection"]["id"].as_str().unwrap().to_owned();

    let dup = call_err(
        &host,
        METHOD_COLLECTIONS_CREATE,
        json!({ "name": "LayerA" }),
    );
    assert!(dup.contains("already exists"), "{dup}");

    let bad_assign = call_err(
        &host,
        METHOD_COLLECTIONS_ASSIGN_BODIES,
        json!({ "id": id, "mode": "bogus", "bodyKeys": [] }),
    );
    assert!(bad_assign.contains("replace|add|remove"), "{bad_assign}");

    let bad_shadow = call_err(
        &host,
        METHOD_VIEW_SET_SHADOWS,
        json!({ "density": 1.8, "softness": 0.5 }),
    );
    assert!(bad_shadow.contains("[0.0, 1.0]"), "{bad_shadow}");
}
