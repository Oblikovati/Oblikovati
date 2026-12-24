// SPDX-License-Identifier: GPL-2.0-only
//! A drawing keeps a length unit, and it refuses the units that it does not use (#4434).

use super::try_dispatch;
use crate::{MemoryDocumentFiles, Workspace};
use oblikovati_api::wire::{METHOD_DOCUMENTS_GET_UNITS, METHOD_DOCUMENTS_SET_UNITS};
use oblikovati_foundation::DocumentKind;
use serde_json::{Value, json};

type Files = Workspace<MemoryDocumentFiles>;

fn call(ws: &mut Files, method: &str, request: &Value) -> Result<Value, String> {
    let reply = try_dispatch(&mut ws.state, method, request.to_string().as_bytes());
    let reply = reply.expect("a drawing is active");
    let reply = reply.map_err(|cause| cause.to_string())?;
    Ok(serde_json::from_slice(&reply).unwrap())
}

#[test]
fn a_drawing_shows_its_lengths_in_its_own_unit() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    assert!(try_dispatch(&mut ws.state, METHOD_DOCUMENTS_GET_UNITS, b"{}").is_none());
    let mut guids = oblikovati_foundation::SystemGuidSource;
    let made = ws.create_document(DocumentKind::Drawing, "Sheets", "0.170.0", &mut guids);
    let id = made.unwrap();
    let units = |ws: &mut Files| call(ws, METHOD_DOCUMENTS_GET_UNITS, &json!({})).unwrap();
    assert_eq!(units(&mut ws)["lengthUnit"], "mm");

    let inches = json!({"lengthUnit": "in", "angleUnit": "deg"});
    call(&mut ws, METHOD_DOCUMENTS_SET_UNITS, &inches).unwrap();
    assert_eq!(units(&mut ws)["lengthUnit"], "in");

    for (request, name) in [
        (json!({"lengthUnit": "ft"}), "ft"),
        (json!({"massUnit": "lbm"}), "lbm"),
    ] {
        let refused = call(&mut ws, METHOD_DOCUMENTS_SET_UNITS, &request).unwrap_err();
        assert!(refused.contains(name), "{refused}");
    }
    assert_eq!(
        units(&mut ws)["lengthUnit"],
        "in",
        "a refusal changes nothing"
    );
    ws.undo(id).unwrap();
    assert_eq!(units(&mut ws)["lengthUnit"], "mm");
}
