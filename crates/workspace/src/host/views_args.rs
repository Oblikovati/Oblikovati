// SPDX-License-Identifier: GPL-2.0-only
//! Shared `views.*` argument resolution (document id and view index) with errors that quote the
//! offending value and the expected shape.

use crate::workspace_state::WorkspaceState;
use oblikovati_api::Error;
use oblikovati_foundation::DocumentId;

pub(super) fn resolve_view_doc(
    ws: &WorkspaceState,
    raw: u64,
    method: &str,
) -> Result<DocumentId, Error> {
    if raw == 0 {
        return ws.active_document_id().ok_or_else(|| {
            Error(format!(
                "{method} document 0: expected an active open document when document is 0, got none"
            ))
        });
    }
    let id = DocumentId::new(raw).map_err(|e| {
        Error(format!(
            "{method} document {raw}: expected a valid non-zero document id ({e})"
        ))
    })?;
    ws.document(id).ok_or_else(|| {
        Error(format!(
            "{method} document {raw}: expected the id of an open document"
        ))
    })?;
    Ok(id)
}

pub(super) fn checked_view_index(
    ws: &WorkspaceState,
    doc_id: DocumentId,
    index: i64,
    method: &str,
) -> Result<usize, Error> {
    let count = ws.view_studio.view_names.get(&doc_id).map_or(0, Vec::len);
    let idx = usize::try_from(index).map_err(|_| view_index_err(method, index, count))?;
    if idx >= count {
        return Err(view_index_err(method, index, count));
    }
    Ok(idx)
}

fn view_index_err(method: &str, index: i64, count: usize) -> Error {
    Error(format!(
        "{method} index {index}: expected a view index in 0..{count} (open view count {count})"
    ))
}
