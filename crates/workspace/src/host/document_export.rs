// SPDX-License-Identifier: GPL-2.0-only
//! `documents.export`: write the bodies of one Part to a STEP, IGES, or STL file.

use super::{decode_wire_arguments, documents::resolve_doc_id, encode_wire_reply};
use crate::{session::OpenDocument, workspace::Workspace, workspace_io::commit_bytes};
use oblikovati_api::{Error, wire::*};
use oblikovati_foundation::DocumentId;
use oblikovati_part::ExportFormat;
use oblikovati_storage::DocumentFiles;
use std::path::{Path, PathBuf};

pub(super) fn export_document<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    let args: ExportRequest = decode_wire_arguments(METHOD_DOCUMENTS_EXPORT, request)?;
    let options = args.options.unwrap_or_default();
    let format = ExportFormat::from_wire(&args.format, &args.resolution, &options)
        .map_err(|e| Error(e.to_string()))?;
    let id = resolve_doc_id(&ws.state, args.document)?;
    require_part(ws.state.document(id), id)?;
    let path = export_destination(ws, &args.path)?;
    let evaluated = ws.evaluate_part(id).map_err(|e| Error(e.to_string()))?;
    let product = path.file_stem().unwrap_or_default().to_string_lossy();
    let encoded = evaluated
        .export_bodies(&args.body_keys.unwrap_or_default(), format, &product)
        .map_err(|e| Error(e.to_string()))?;
    let warnings = evaluated.export_warnings();
    commit_bytes(&mut ws.files, &path, &encoded.bytes).map_err(|e| Error(e.to_string()))?;
    encode_wire_reply(&ExportResponse {
        triangle_count: encoded.triangle_count as i64,
        warnings: (!warnings.is_empty()).then_some(warnings),
    })
}

fn require_part(document: Option<&OpenDocument>, id: DocumentId) -> Result<(), Error> {
    match document {
        Some(doc) if doc.as_part().is_some() => Ok(()),
        other => Err(Error(format!(
            "{METHOD_DOCUMENTS_EXPORT} document {} of kind {:?}: expected an open Part",
            id.raw(),
            other.map(OpenDocument::kind)
        ))),
    }
}

/// Resolve the destination and protect the file of each open document from an overwrite.
fn export_destination<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    path: &str,
) -> Result<PathBuf, Error> {
    if path.trim().is_empty() {
        return Err(Error(format!(
            "{METHOD_DOCUMENTS_EXPORT} path {path:?}: expected a file path"
        )));
    }
    let resolved = ws.files.save_path(Path::new(path));
    let resolved =
        resolved.map_err(|e| Error(format!("{METHOD_DOCUMENTS_EXPORT} path {path:?}: {e}")))?;
    let mut open = ws.state.documents().values();
    if open.any(|doc| doc.path() == Some(resolved.as_path())) {
        return Err(Error(format!(
            "{METHOD_DOCUMENTS_EXPORT} path {path:?}: expected a file that is not an open document"
        )));
    }
    Ok(resolved)
}
