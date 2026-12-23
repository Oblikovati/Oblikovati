// SPDX-License-Identifier: GPL-2.0-only
//! The JSON of `addins.callAutomation` on both sides of the C ABI.
//!
//! The desktop uses it for clients, and the callback of the add-ins uses it for other add-ins.
//! Both callers thus get the same reply.

use oblikovati_api::{
    Error,
    json::JsonValue,
    wire::{CallAddInAutomationArgs, CallAddInAutomationResult, METHOD_ADD_INS_CALL_AUTOMATION},
};
use oblikovati_workspace::encode_wire_reply;

/// The bytes that `ObkAddInAutomation` gets; a request without arguments gives no bytes.
///
/// ```
/// use oblikovati_api::wire::CallAddInAutomationArgs;
/// let args: CallAddInAutomationArgs =
///     serde_json::from_str(r#"{"id":"cam","method":"ping","args":{"a":1}}"#).unwrap();
/// assert_eq!(oblikovati_addin_host::automation_payload(&args), br#"{"a":1}"#);
/// ```
pub fn automation_payload(args: &CallAddInAutomationArgs) -> Vec<u8> {
    let value = args.args.0.as_ref();
    value
        .map(|value| value.to_string())
        .unwrap_or_default()
        .into_bytes()
}

/// The wire reply for the bytes of an add-in. An add-in can answer without a value.
///
/// ```
/// let reply = oblikovati_addin_host::encode_automation_reply(b"[1]").unwrap();
/// assert_eq!(reply, br#"{"result":[1]}"#);
/// ```
pub fn encode_automation_reply(reply: &[u8]) -> Result<Vec<u8>, Error> {
    encode_wire_reply(&CallAddInAutomationResult {
        result: automation_value(reply)?,
    })
}

fn automation_value(reply: &[u8]) -> Result<JsonValue, Error> {
    if reply.is_empty() {
        return Ok(JsonValue::default());
    }
    serde_json::from_slice(reply).map_err(|cause| {
        let text = String::from_utf8_lossy(reply);
        Error(format!(
            "{METHOD_ADD_INS_CALL_AUTOMATION} reply {text:?}: expected JSON: {cause}"
        ))
    })
}
