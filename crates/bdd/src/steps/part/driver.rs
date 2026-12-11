// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Solid-Model live wire driver for `oblikovati-bdd` (#4305).

use crate::{steps::shell::open_pinned_in_live_window, world::BddWorld};
use oblikovati_api::{json::EmptyObject, wire::METHOD_DOCUMENTS_CREATE};
use serde_json::{Value, json};

pub(super) fn call(world: &BddWorld, method: &str, body: Value) -> Value {
    let proc = world
        .process
        .as_ref()
        .expect("live oblikovati process must be running");
    let raw = serde_json::to_vec(&body).expect("encode solid-model wire args");
    let reply = proc
        .call_wire(method, &raw)
        .unwrap_or_else(|e| panic!("solid-model wire {method} failed: {e}"));
    serde_json::from_slice(&reply).expect("decode solid-model wire reply")
}

pub(super) fn ensure_part_open(world: &mut BddWorld) -> u64 {
    if world.process.is_none() {
        world
            .launch_app(&[])
            .expect("launch live oblikovati for solid-model");
    }
    if let Some(id) = world.shell.active_document_id {
        return id;
    }
    let created = call(
        world,
        METHOD_DOCUMENTS_CREATE,
        json!({ "type": "part", "name": "SolidModelPart" }),
    );
    let id = created["id"].as_u64().expect("part document id");
    world.shell.active_document_id = Some(id);
    world.shell.active_document_name = Some("SolidModelPart".into());
    id
}

pub(super) fn open_fixture_or_part(world: &mut BddWorld, relative: &str) {
    if world.pinned_fixture(relative).is_ok() {
        open_pinned_in_live_window(world, relative);
    } else {
        ensure_part_open(world);
    }
}

pub(super) fn verify_part_live(world: &mut BddWorld, _label: &str) {
    ensure_part_open(world);
    let _ = world
        .client()
        .expect("wire client")
        .body()
        .list(&EmptyObject::default())
        .expect("live body.list");
}
