// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell live wire driver for `oblikovati-bdd` (#4307).

use super::core::open_pinned_in_live_window;
use crate::world::BddWorld;
use oblikovati_api::wire::METHOD_DOCUMENTS_CREATE;
use serde_json::{Value, json};

pub(super) fn call(world: &BddWorld, method: &str, body: Value) -> Value {
    let proc = world
        .process
        .as_ref()
        .expect("live oblikovati process must be running");
    let raw = serde_json::to_vec(&body).expect("encode shell wire args");
    let reply = proc
        .call_wire(method, &raw)
        .unwrap_or_else(|e| panic!("shell wire {method} failed: {e}"));
    serde_json::from_slice(&reply).expect("decode shell wire reply")
}

pub(super) fn ensure_app_running(world: &mut BddWorld) {
    if world.process.is_none() {
        world
            .launch_app(&[])
            .expect("launch live oblikovati for application suite");
    }
    if world.shell.active_document_id.is_none() {
        let created = call(
            world,
            METHOD_DOCUMENTS_CREATE,
            json!({ "type": "part", "name": "ApplicationPart" }),
        );
        let id = created["id"].as_u64().expect("part document id");
        world.shell.active_document_id = Some(id);
        world.shell.active_document_name = Some("ApplicationPart".into());
    }
}

pub(super) fn open_fixture_or_app(world: &mut BddWorld, relative: &str) {
    if world.pinned_fixture(relative).is_ok() {
        open_pinned_in_live_window(world, relative);
    } else {
        ensure_app_running(world);
    }
}

pub(super) fn verify_shell_live(world: &mut BddWorld, _label: &str) {
    ensure_app_running(world);
    let version = world
        .client()
        .expect("wire client")
        .application()
        .api_version()
        .expect("live application.apiVersion");
    assert!(
        !version.version.is_empty(),
        "expected non-empty application API version"
    );
}
