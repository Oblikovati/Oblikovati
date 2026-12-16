// SPDX-License-Identifier: GPL-2.0-only
//! Shared black-box launch and JSON wire helpers for Advanced Surfacing gate tests (#4304).

use oblikovati_api::wire::METHOD_DOCUMENTS_CREATE;
use oblikovati_bdd::{AppProcess, LaunchMode};
use serde_json::{Value, json};

pub(crate) fn spawn_surfacing_gate_app() -> AppProcess {
    AppProcess::spawn_with_env(
        LaunchMode::from_env(),
        &[],
        &[("OBLIKOVATI_DISABLE_AUTO_UPDATE", "1")],
    )
    .expect("spawn oblikovati for surfacing gate")
}

pub(crate) fn wire_json(proc: &AppProcess, method: &str, args: Value) -> Value {
    let raw = proc
        .call_wire(method, args.to_string().as_bytes())
        .unwrap_or_else(|e| panic!("wire {method} failed: {e}"));
    serde_json::from_slice(&raw).expect("valid JSON wire reply")
}

pub(crate) fn create_part_document(proc: &AppProcess, name: &str) {
    let _ = wire_json(
        proc,
        METHOD_DOCUMENTS_CREATE,
        json!({ "type": "part", "name": name }),
    );
}
