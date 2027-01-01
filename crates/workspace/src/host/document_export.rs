// SPDX-License-Identifier: GPL-2.0-only
//! `documents.export`: write the bodies of a Part, or an Assembly with the names and the places of
//! its components, to a file.

use super::{decode_wire_arguments, documents::resolve_doc_id, encode_wire_reply};
use crate::{session::OpenDocument, workspace::Workspace, workspace_io::commit_bytes};
use oblikovati_api::{Error, wire::*};
use oblikovati_foundation::{DocumentId, DocumentKind};
use oblikovati_part::EvaluatedPart;
use oblikovati_storage::DocumentFiles;
use std::path::{Path, PathBuf};

pub(super) fn export_document<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    let args: ExportRequest = decode_wire_arguments(METHOD_DOCUMENTS_EXPORT, request)?;
    let id = resolve_doc_id(&ws.state, args.document)?;
    let kind = ws.state.document(id).map(OpenDocument::kind);
    let path = export_destination(ws, &args.path)?;
    let product = path.file_stem().unwrap_or_default().to_string_lossy();
    let (bytes, reply) = match kind {
        Some(DocumentKind::Part) => part_file(ws, id, &args, &product),
        Some(DocumentKind::Assembly) => assembly_file(ws, id, &args, &product),
        other => Err(Error(format!(
            "{METHOD_DOCUMENTS_EXPORT} document {} of kind {other:?}: expected an open Part or Assembly",
            id.raw()
        ))),
    }?;
    commit_bytes(&mut ws.files, &path, &bytes).map_err(|e| Error(e.to_string()))?;
    encode_wire_reply(&reply)
}

type EncodedFile = Result<(Vec<u8>, ExportResponse), Error>;

fn part_file<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    id: DocumentId,
    args: &ExportRequest,
    product: &str,
) -> EncodedFile {
    let evaluated = ws.evaluate_part(id).map_err(|e| Error(e.to_string()))?;
    let exported = evaluated.export_bodies(args, product);
    exported.map_err(|e| Error(e.to_string()))
}

/// A hidden component is in the file, because it is a component of the product.
fn assembly_file<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    id: DocumentId,
    args: &ExportRequest,
    product: &str,
) -> EncodedFile {
    let evaluated = super::assembly_features::evaluated(&mut ws.state, id)
        .map_err(|e| Error(format!("{METHOD_DOCUMENTS_EXPORT}: {e}")))?;
    let placed: Vec<_> = evaluated
        .occurrences()
        .iter()
        .map(|it| (it.name_path.as_slice(), &it.world_transform, &*it.part))
        .collect();
    let (bytes, mut reply) =
        EvaluatedPart::export_placed(&placed, args, product).map_err(|e| Error(e.to_string()))?;
    append_export_warnings(&evaluated, &mut reply.warnings);
    Ok((bytes, reply))
}

fn append_export_warnings(
    evaluated: &oblikovati_assembly::EvaluatedAssembly,
    warnings: &mut Option<Vec<String>>,
) {
    let missing = evaluated
        .unresolved_components()
        .iter()
        .map(|(_, text)| format!("component {text} is not in the file: no model"));
    let failures: Vec<String> = evaluated.failed_features().chain(missing).collect();
    if !failures.is_empty() {
        warnings.get_or_insert_default().extend(failures);
    }
}

impl<F: DocumentFiles> Workspace<F> {
    /// Write a file that another part of the application made. The file of an open document is
    /// refused.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// ws.write_export_file("/work/curves.svg", b"<svg/>").unwrap();
    /// assert!(ws.files_mut().contains("/work/curves.svg"));
    /// ```
    pub fn write_export_file(&mut self, path: &str, bytes: &[u8]) -> Result<(), Error> {
        let path = export_destination(self, path)?;
        let written = commit_bytes(&mut self.files, &path, bytes);
        written.map(drop).map_err(|cause| Error(cause.to_string()))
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
