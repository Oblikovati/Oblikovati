// SPDX-License-Identifier: GPL-2.0-only
//! Shared JSON-RPC wire call helpers for workspace host integration tests.

use oblikovati_api::client::Caller;
use serde_json::Value;

/// The name under which a document in memory keeps `path`; on Windows these files are on `C:`.
pub(crate) fn kept_path(path: &str) -> String {
    if cfg!(windows) {
        format!("C:{}", path.replace('/', r"\"))
    } else {
        path.to_owned()
    }
}

pub(crate) fn call(host: &dyn Caller, method: &str, payload: Value) -> Value {
    let raw = serde_json::to_vec(&payload).expect("encode");
    let reply = host
        .call(method, &raw)
        .unwrap_or_else(|e| panic!("{method} failed: {e}"));
    serde_json::from_slice(&reply).expect("decode")
}

pub(crate) fn call_err(host: &dyn Caller, method: &str, payload: Value) -> String {
    let raw = serde_json::to_vec(&payload).expect("encode");
    host.call(method, &raw)
        .expect_err("expected error")
        .to_string()
}
