// SPDX-License-Identifier: GPL-2.0-only
//! Check Model for a request. Only the workspace knows the selection, which "active" means (#4405).

use super::{
    decode_wire_arguments, encode_wire_reply, requested_part::requested_part_id, sketch3d::hex_key,
};
use crate::{session::OpenDocument, workspace_state::WorkspaceState};
use oblikovati_api::{
    Error,
    wire::{METHOD_ANALYSIS_CHECK_MODEL, ModelCheckArgs},
};
use oblikovati_foundation::DocumentId;
use oblikovati_part::EvaluatedPart;

pub(super) fn check_model(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: ModelCheckArgs = decode_wire_arguments(METHOD_ANALYSIS_CHECK_MODEL, request)?;
    let id = requested_part_id(ws, request)?;
    let evaluated = ws.evaluate_part(id).map_err(|e| Error(e.to_string()))?;
    let picked = selected_items(ws, id, &evaluated)?;
    let part = ws.document(id).and_then(OpenDocument::as_part);
    let part = part.ok_or_else(|| Error(format!("document {}: expected a part", id.raw())))?;
    let found = evaluated.answer_model_check(part.document(), &args, &picked);
    encode_wire_reply(&found.map_err(|e| Error(e.to_string()))?)
}

/// The selection as the window names it. An add-in can select a body with its index or its key.
fn selected_items(
    ws: &WorkspaceState,
    id: DocumentId,
    evaluated: &EvaluatedPart,
) -> Result<Vec<String>, Error> {
    let own = ws.selection.items().iter().filter(|it| it.document == id);
    let keys = evaluated.live_body_keys();
    let keys = keys.map_err(|cause| Error(cause.to_string()))?;
    let keys: Vec<String> = keys.iter().map(|key| hex_key(key)).collect();
    let item = |text: &str| {
        let index = text.strip_prefix("body/").and_then(|it| it.parse().ok());
        let key = index.and_then(|index: usize| keys.get(index));
        let key = key.or_else(|| keys.iter().find(|key| *key == text));
        key.map_or_else(|| text.to_owned(), |key| format!("body:{key}"))
    };
    Ok(own.map(|it| item(&it.reference_key)).collect())
}
