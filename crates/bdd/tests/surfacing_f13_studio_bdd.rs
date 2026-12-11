// SPDX-License-Identifier: GPL-2.0-only
//! Live black-box Tier-3 BDD test for `#4260` (F13: Studio Shell, Layers/Collections,
//! Display Modes & Studio Shadows) against the real native `oblikovati` desktop window.
#![allow(unused_crate_dependencies)]
#![cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]

use oblikovati_api::{
    types::{GROUND_SHADOW, SHADED_RENDERING},
    wire::{
        METHOD_BODY_LIST, METHOD_COLLECTIONS_ASSIGN_BODIES, METHOD_COLLECTIONS_CREATE,
        METHOD_COLLECTIONS_DELETE, METHOD_COLLECTIONS_LIST, METHOD_COLLECTIONS_RENAME,
        METHOD_COLLECTIONS_SET_PROPERTIES, METHOD_DOCUMENTS_CREATE, METHOD_FEATURES_ADD,
        METHOD_VIEW_GET_DISPLAY_MODE, METHOD_VIEW_GET_SHADOWS, METHOD_VIEW_SET_DISPLAY_MODE,
        METHOD_VIEW_SET_SHADOWS,
    },
};
use oblikovati_bdd::{AppProcess, LaunchMode};
use serde_json::{Value, json};

fn call(proc: &AppProcess, method: &str, payload: Value) -> Value {
    let raw = serde_json::to_vec(&payload).expect("encode");
    let reply = proc
        .call_wire(method, &raw)
        .unwrap_or_else(|e| panic!("live {method} failed: {e}"));
    serde_json::from_slice(&reply).expect("decode")
}

#[test]
fn live_surfacing_f13_studio_collections_display_mode_and_shadows() {
    let proc = AppProcess::spawn_with_env(
        LaunchMode::from_env(),
        &[],
        &[("OBLIKOVATI_DISABLE_AUTO_UPDATE", "1")],
    )
    .expect("spawn oblikovati");

    call(
        &proc,
        METHOD_DOCUMENTS_CREATE,
        json!({ "type": "part", "name": "LiveF13Studio" }),
    );
    call(
        &proc,
        METHOD_FEATURES_ADD,
        json!({
            "kind": "surfacePrimitive",
            "args": { "name": "StudioPanel", "primitive": "plane", "width": 4.0, "height": 4.0 }
        }),
    );
    let body_key = call(&proc, METHOD_BODY_LIST, json!({}))["bodies"][0]["key"]
        .as_str()
        .expect("body key")
        .to_owned();

    let created = call(
        &proc,
        METHOD_COLLECTIONS_CREATE,
        json!({ "name": "Exterior", "visible": true }),
    );
    let cid = created["collection"]["id"].as_str().unwrap().to_owned();

    call(
        &proc,
        METHOD_COLLECTIONS_ASSIGN_BODIES,
        json!({ "id": &cid, "mode": "replace", "bodyKeys": [&body_key] }),
    );
    call(
        &proc,
        METHOD_COLLECTIONS_RENAME,
        json!({ "id": &cid, "name": "Exterior_ClassA" }),
    );
    let props = call(
        &proc,
        METHOD_COLLECTIONS_SET_PROPERTIES,
        json!({ "id": &cid, "visible": false, "referenceLock": true }),
    );
    assert_eq!(props["collection"]["name"], "Exterior_ClassA");
    assert_eq!(props["collection"]["visible"], false);
    assert_eq!(
        call(&proc, METHOD_COLLECTIONS_LIST, json!({}))["collections"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    call(&proc, METHOD_COLLECTIONS_DELETE, json!({ "id": &cid }));

    call(
        &proc,
        METHOD_VIEW_SET_DISPLAY_MODE,
        json!({ "mode": SHADED_RENDERING.0 }),
    );
    assert_eq!(
        call(&proc, METHOD_VIEW_GET_DISPLAY_MODE, json!({}))["mode"],
        SHADED_RENDERING.0
    );

    call(
        &proc,
        METHOD_VIEW_SET_SHADOWS,
        json!({
            "groundShadow": GROUND_SHADOW.0,
            "objectShadows": true,
            "ambientShadows": true,
            "density": 0.7,
            "softness": 0.35
        }),
    );
    let shadows = call(&proc, METHOD_VIEW_GET_SHADOWS, json!({}));
    assert_eq!(shadows["groundShadow"], GROUND_SHADOW.0);
    assert_eq!(shadows["ambientShadows"], true);
    assert!((shadows["density"].as_f64().unwrap() - 0.7).abs() < 1e-6);
}
