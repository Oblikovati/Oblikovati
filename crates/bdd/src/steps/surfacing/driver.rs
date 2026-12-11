// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Class-A Advanced Surfacing wire driver for `oblikovati-bdd` (#4304).

use crate::world::BddWorld;
use oblikovati_api::{
    types::WORK_PLANE_OFFSET,
    wire::{
        METHOD_DOCUMENTS_CREATE, METHOD_FEATURES_ADD, METHOD_INSPECT_SET_DIAGNOSTIC_SHADING,
        METHOD_PARAMETERS_ADD, METHOD_PARAMETERS_SET, METHOD_SYMMETRY_GET, METHOD_SYMMETRY_REALIZE,
        METHOD_SYMMETRY_SET, METHOD_TRANSACTION_UNDO, METHOD_WORK_PLANES_CREATE,
        METHOD_WORK_SURFACES_LIST, METHOD_WORK_SURFACES_RENAME,
    },
};
use serde_json::{Value, json};

pub(super) fn call(world: &BddWorld, method: &str, body: Value) -> Value {
    let proc = world
        .process
        .as_ref()
        .expect("live oblikovati process must be running");
    let raw = serde_json::to_vec(&body).expect("encode surfacing wire args");
    let reply = proc
        .call_wire(method, &raw)
        .unwrap_or_else(|e| panic!("surfacing wire {method} failed: {e}"));
    serde_json::from_slice(&reply).expect("decode surfacing wire reply")
}

pub(super) fn ensure_part_document(world: &mut BddWorld) -> u64 {
    if world.process.is_none() {
        world
            .launch_app(&[])
            .expect("launch live oblikovati for surfacing");
    }
    if let Some(id) = world.shell.active_document_id {
        return id;
    }
    let created = call(
        world,
        METHOD_DOCUMENTS_CREATE,
        json!({ "type": "part", "name": "SurfacingPart" }),
    );
    let id = created["id"].as_u64().expect("part document id");
    world.shell.active_document_id = Some(id);
    world.shell.active_document_name = Some("SurfacingPart".into());
    id
}

pub(super) fn line_curve(a: [f64; 3], b: [f64; 3]) -> Value {
    json!({
        "degree": 1,
        "knots": [0.0, 0.0, 1.0, 1.0],
        "controlPoints": [a, b],
        "weights": [1.0, 1.0]
    })
}

pub(super) fn add_skin_surface(world: &mut BddWorld, name: &str, y_offset: f64) -> Value {
    ensure_part_document(world);
    let added = call(
        world,
        METHOD_FEATURES_ADD,
        json!({
            "kind": "skin",
            "args": {
                "name": name,
                "sections": [
                    line_curve([0.0, y_offset, 0.0], [6.0, y_offset, 0.0]),
                    line_curve([0.0, y_offset + 4.0, 0.0], [6.0, y_offset + 4.0, 0.0])
                ]
            }
        }),
    );
    world.surfacing.surface_features.push(name.to_owned());
    added
}

pub(super) fn add_parameter(world: &mut BddWorld, name: &str, expr: &str) {
    ensure_part_document(world);
    let _ = call(
        world,
        METHOD_PARAMETERS_ADD,
        json!({ "name": name, "expression": expr }),
    );
    world
        .surfacing
        .parameters
        .insert(name.to_owned(), expr.to_owned());
}

pub(super) fn set_parameter(world: &mut BddWorld, name: &str, expr: &str) {
    ensure_part_document(world);
    let _ = call(
        world,
        METHOD_PARAMETERS_SET,
        json!({ "name": name, "expression": expr }),
    );
    world
        .surfacing
        .parameters
        .insert(name.to_owned(), expr.to_owned());
}

pub(super) fn create_offset_work_plane(world: &mut BddWorld, offset: &str) {
    ensure_part_document(world);
    let res = call(
        world,
        METHOD_WORK_PLANES_CREATE,
        json!({
            "kind": WORK_PLANE_OFFSET.0,
            "refs": ["origin/plane/xz"],
            "offset": offset,
        }),
    );
    assert_eq!(res["healthy"], true, "work plane must be healthy: {res}");
}

pub(super) fn enable_symmetry(world: &mut BddWorld, impose_g2: bool) {
    ensure_part_document(world);
    let res = call(
        world,
        METHOD_SYMMETRY_SET,
        json!({
            "enabled": true,
            "workPlaneRef": "origin/plane/xz",
            "centerlineContinuity": if impose_g2 { "g2" } else { "g1" },
            "showZebra": impose_g2,
        }),
    );
    assert_eq!(res["enabled"], true, "symmetry enabled: {res}");
    world.surfacing.symmetry_enabled = true;
}

pub(super) fn realize_symmetry(world: &mut BddWorld) {
    ensure_part_document(world);
    let _ = call(world, METHOD_SYMMETRY_GET, json!({}));
    let _ = call(
        world,
        METHOD_SYMMETRY_REALIZE,
        json!({ "stitch": true, "stitchTolerance": "0.1 mm", "name": "SymmetryMirror" }),
    );
    world.surfacing.last_status = "SymmetryRealized".into();
}

pub(super) fn rename_first_work_surface(world: &mut BddWorld, new_name: &str) {
    ensure_part_document(world);
    let surfaces = call(world, METHOD_WORK_SURFACES_LIST, json!({}));
    if let Some(index) = surfaces["surfaces"]
        .as_array()
        .and_then(|arr| arr.first())
        .and_then(|s| s["index"].as_i64())
    {
        let _ = call(
            world,
            METHOD_WORK_SURFACES_RENAME,
            json!({ "index": index, "name": new_name }),
        );
    }
}

pub(super) fn set_diagnostic_shading(world: &mut BddWorld, mode: &str) {
    ensure_part_document(world);
    let _ = call(
        world,
        METHOD_INSPECT_SET_DIAGNOSTIC_SHADING,
        json!({ "mode": mode }),
    );
    world.surfacing.diagnostic_mode = Some(mode.to_owned());
}

pub(super) fn undo_last(world: &mut BddWorld) {
    ensure_part_document(world);
    let _ = call(world, METHOD_TRANSACTION_UNDO, json!({}));
}

pub(super) fn verify_live_session(world: &mut BddWorld, label: &str) {
    ensure_part_document(world);
    let surfaces = call(world, METHOD_WORK_SURFACES_LIST, json!({}));
    assert!(
        surfaces.get("surfaces").is_some(),
        "live surfacing workSurfaces.list must respond for {label}: {surfaces}"
    );
    world.surfacing.last_status = label.to_owned();
}
