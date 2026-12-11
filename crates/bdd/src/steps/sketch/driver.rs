// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch live wire driver for `oblikovati-bdd` (#4306).

use crate::{steps::shell::open_pinned_in_live_window, world::BddWorld};
use oblikovati_api::wire::{CreateSketchArgs, METHOD_DOCUMENTS_CREATE, SketchArgs};
use serde_json::{Value, json};

pub(super) fn call(world: &BddWorld, method: &str, body: Value) -> Value {
    let proc = world
        .process
        .as_ref()
        .expect("live oblikovati process must be running");
    let raw = serde_json::to_vec(&body).expect("encode sketch wire args");
    let reply = proc
        .call_wire(method, &raw)
        .unwrap_or_else(|e| panic!("sketch wire {method} failed: {e}"));
    serde_json::from_slice(&reply).expect("decode sketch wire reply")
}

pub(super) fn ensure_sketch_open(world: &mut BddWorld) -> i64 {
    if world.process.is_none() {
        world
            .launch_app(&[])
            .expect("launch live oblikovati for 2D sketch");
    }
    if world.shell.active_document_id.is_none() {
        let created = call(
            world,
            METHOD_DOCUMENTS_CREATE,
            json!({ "type": "part", "name": "Sketch2dPart" }),
        );
        let id = created["id"].as_u64().expect("part document id");
        world.shell.active_document_id = Some(id);
        world.shell.active_document_name = Some("Sketch2dPart".into());
    }
    if let Some(sid) = world.sketch.active_sketch_index {
        return sid;
    }
    let sid = world
        .client()
        .expect("wire client")
        .sketch()
        .create(&CreateSketchArgs {
            plane: "xy".into(),
            ..Default::default()
        })
        .expect("sketch.create(xy)")
        .sketch_index;
    world.sketch.active_sketch_index = Some(sid);
    sid
}

pub(super) fn open_fixture_or_sketch(world: &mut BddWorld, relative: &str) {
    if world.pinned_fixture(relative).is_ok() {
        open_pinned_in_live_window(world, relative);
        world.sketch.active_sketch_index = Some(0);
    } else {
        ensure_sketch_open(world);
    }
}

pub(super) fn verify_sketch_live(world: &mut BddWorld, _label: &str) {
    let sid = ensure_sketch_open(world);
    let status = world
        .client()
        .expect("wire client")
        .sketch()
        .constraint_status(&SketchArgs { sketch_index: sid });
    if let Ok(st) = status {
        world.sketch.last_dof = Some(st.dof);
    }
}
