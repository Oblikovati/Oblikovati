// SPDX-License-Identifier: GPL-2.0-only
//! `features.add` and `features.edit` of a Derived Part: load the source, then dispatch (#4308).

use super::part_body::{self, request_str};
use crate::{session::OpenDocument, workspace::Workspace};
use oblikovati_api::Error;
use oblikovati_part::PartFeatureSlice;
use oblikovati_storage::DocumentFiles;

/// Handle a request that names a source file; all other requests are for the Part handlers.
pub(super) fn try_dispatch<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    method: &str,
    request: &[u8],
) -> Option<Result<Vec<u8>, Error>> {
    let id = ws.state.active_document_id()?;
    let part = ws.state.document(id).and_then(OpenDocument::as_part)?;
    let json = request_str(request).ok()?;
    let source = PartFeatureSlice::derived_source_request(part.document(), method, json)?;
    let loaded = ws.derive_source(id, &source);
    let loaded = loaded.map_err(|cause| Error(cause.to_string()));
    Some(loaded.and_then(|loaded| {
        let prepare = |part: &mut oblikovati_part::PartDocument| {
            part.register_derived_source(source, &loaded);
        };
        part_body::dispatch_prepared(&mut ws.state, method, request, prepare)
    }))
}
