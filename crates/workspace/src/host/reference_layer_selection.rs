// SPDX-License-Identifier: GPL-2.0-only
//! A body that goes onto a reference layer is not selected any more, because a click cannot select
//! it there (#4430).

use super::{part_body::dispatch_prepared, sketch3d::hex_key};
use crate::{
    selection::SelectionItem, session::OpenDocument,
    workspace_reference_layers::reference_body_keys, workspace_state::WorkspaceState,
};
use oblikovati_api::{
    Error,
    wire::{BodyTopology, METHOD_MODEL_REFERENCE_KEYS, ReferenceKeysResult},
};
use oblikovati_foundation::DocumentId;
use std::collections::BTreeSet;

/// Take each body on a reference layer, with its faces and edges, out of the selection.
pub(super) fn deselect_reference_bodies(ws: &mut WorkspaceState, id: DocumentId) {
    if ws.selection.items().is_empty() {
        return;
    }
    let part = ws.document(id).and_then(OpenDocument::as_part);
    let locked = part.map(|part| reference_body_keys(part.document()));
    let locked = locked.unwrap_or_default();
    if locked.is_empty() {
        return;
    }
    // A part without a result has no bodies, thus none of its items can stay selected.
    let names = selection_texts(ws, id, &locked).ok();
    let is_gone = |item: &SelectionItem| {
        let text = item.reference_key.to_ascii_lowercase();
        item.document == id && names.as_ref().is_none_or(|names| names.contains(&text))
    };
    if ws.selection.remove_matching(is_gone) {
        ws.tell_selection_change();
    }
}

/// Each text that the selection can have for the bodies `locked` and for their faces and edges.
fn selection_texts(
    ws: &mut WorkspaceState,
    id: DocumentId,
    locked: &[String],
) -> Result<BTreeSet<String>, Error> {
    let evaluated = ws.evaluate_part(id).map_err(|e| Error(e.to_string()))?;
    let keys = evaluated.live_body_keys();
    let keys = keys.map_err(|cause| Error(cause.to_string()))?;
    let bodies = body_topology(ws, id)?;
    let mut texts = BTreeSet::new();
    for (index, (key, body)) in keys.iter().zip(&bodies).enumerate() {
        let key = hex_key(key).to_ascii_lowercase();
        if locked.contains(&key) {
            texts.extend([format!("body/{index}"), key]);
            texts.extend(boundary_texts(body));
        }
    }
    Ok(texts)
}

fn body_topology(ws: &mut WorkspaceState, id: DocumentId) -> Result<Vec<BodyTopology>, Error> {
    let request = format!("{{\"document\":{}}}", id.raw());
    let request = request.as_bytes();
    let reply = dispatch_prepared(ws, METHOD_MODEL_REFERENCE_KEYS, request, |_| ())?;
    let topology: ReferenceKeysResult =
        serde_json::from_slice(&reply).map_err(|cause| Error(cause.to_string()))?;
    Ok(topology.bodies.unwrap_or_default())
}

fn boundary_texts(body: &BodyTopology) -> impl Iterator<Item = String> + '_ {
    let faces = body.faces.iter().flatten().map(|face| ("face", face));
    let edges = body.edges.iter().flatten().map(|edge| ("edge", edge));
    faces
        .chain(edges)
        .map(|(kind, item)| format!("{kind}:{}", item.key).to_ascii_lowercase())
}
