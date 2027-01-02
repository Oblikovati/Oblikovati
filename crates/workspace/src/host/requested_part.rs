// SPDX-License-Identifier: GPL-2.0-only
//! The part that a request names with `document` (#4405).

use super::part_body::{active_part_id, request_str};
use crate::{session::OpenDocument, workspace_state::WorkspaceState};
use oblikovati_api::Error;
use oblikovati_foundation::DocumentId;
use serde_json::Value;

/// The part with the identity `document` of the request. Without it, or with 0, it is the active
/// part. A request for a different document must not change the active one.
pub(super) fn requested_part_id(ws: &WorkspaceState, request: &[u8]) -> Result<DocumentId, Error> {
    let text = request_str(request)?;
    // Most requests name no document, and only these few pay for a second reading.
    if !text.contains("\"document\"") {
        return active_part_id(ws);
    }
    let request: Option<Value> = serde_json::from_str(text).ok();
    let wanted = request.and_then(|it| it.get("document")?.as_u64());
    match wanted {
        None | Some(0) => active_part_id(ws),
        Some(wanted) => open_part(ws, wanted),
    }
}

fn open_part(ws: &WorkspaceState, wanted: u64) -> Result<DocumentId, Error> {
    let id = DocumentId::new(wanted).ok().filter(|id| {
        let document = ws.document(*id);
        document.and_then(OpenDocument::as_part).is_some()
    });
    id.ok_or_else(|| Error(format!("document {wanted}: expected an open part, or 0")))
}
