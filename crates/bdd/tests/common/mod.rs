// SPDX-License-Identifier: GPL-2.0-only
//! Shared live wire helper for `oblikovati-bdd` integration tests.

use oblikovati_bdd::AppProcess;
use serde_json::Value;

/// Invoke a public wire method with a JSON payload against a live `AppProcess` and decode the reply.
///
/// # Example
/// ```no_run
/// let reply = common::call(&proc, "documents.list", serde_json::json!({}));
/// ```
pub fn call(proc: &AppProcess, method: &str, payload: Value) -> Value {
    let raw = serde_json::to_vec(&payload).expect("encode wire payload");
    let reply = proc
        .call_wire(method, &raw)
        .unwrap_or_else(|err| panic!("live wire call {method} failed: {err}"));
    serde_json::from_slice(&reply).expect("decode wire JSON reply")
}
