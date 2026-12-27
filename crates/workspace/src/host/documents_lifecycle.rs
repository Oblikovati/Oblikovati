// SPDX-License-Identifier: GPL-2.0-only
//! Extended document lifecycle, sub-type, exchange, and file-reference wire handlers.

use super::{
    decode_wire_arguments,
    documents::resolve_doc_id,
    documents_files::{files_get, files_list_refs, files_replace_ref, list_doc_file_refs},
    encode_wire_reply, ok_reply,
};
use crate::{session::OpenDocument, workspace::Workspace, workspace_state::WorkspaceState};
use oblikovati_api::{
    Error,
    types::{NewFileMetadata, SUB_TYPE_SHEET_METAL_PART},
    wire::*,
};
use oblikovati_foundation::{DocumentId, GuidSource};
use oblikovati_storage::DocumentFiles;
use std::{collections::BTreeSet, path::Path};

pub(super) const METHODS: &[&str] = &[
    METHOD_DOCUMENTS_BATCH_SAVE,
    METHOD_DOCUMENTS_SAVE_COPY_AS,
    METHOD_DOCUMENTS_LIST_SUB_TYPES,
    METHOD_DOCUMENTS_REGISTER_SUB_TYPE,
    METHOD_DOCUMENTS_LIST_FILE_REFERENCES,
    METHOD_FILES_GET,
    METHOD_FILES_LIST_REFERENCES,
    METHOD_FILES_REPLACE_REFERENCE,
];

/// Host-level metadata state shared across `documents.*`, `files.*`, `clientApps.*`, and HUD options.
pub(crate) struct HostExtState {
    pub(crate) sub_types: Vec<DocumentSubTypeInfo>,
    /// The new names of repaired references; a save makes them ordinary references.
    pub(crate) replaced_refs: BTreeSet<(DocumentId, String)>,
    pub(crate) clients: Vec<ClientApplicationInfo>,
    pub(crate) next_client_id: i64,
}

impl Default for HostExtState {
    fn default() -> Self {
        Self {
            sub_types: vec![DocumentSubTypeInfo {
                id: SUB_TYPE_SHEET_METAL_PART.0.to_string(),
                base_type: "part".into(),
                display_name: "Sheet Metal".into(),
            }],
            replaced_refs: BTreeSet::new(),
            clients: Vec::new(),
            next_client_id: 1,
        }
    }
}

pub(super) fn try_dispatch<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    guids: &mut dyn GuidSource,
    version: &str,
    method: &str,
    request: &[u8],
) -> Option<Result<Vec<u8>, Error>> {
    Some(match method {
        METHOD_DOCUMENTS_BATCH_SAVE => batch_save(ws, guids, version, request),
        METHOD_DOCUMENTS_SAVE_COPY_AS => save_copy_as(ws, guids, version, request),
        METHOD_DOCUMENTS_LIST_SUB_TYPES => list_sub_types(&ws.state),
        METHOD_DOCUMENTS_REGISTER_SUB_TYPE => register_sub_type(&mut ws.state, request),
        METHOD_DOCUMENTS_LIST_FILE_REFERENCES => list_doc_file_refs(&ws.state, request),
        METHOD_FILES_GET => files_get(&ws.state, request),
        METHOD_FILES_LIST_REFERENCES => files_list_refs(&ws.state, request),
        METHOD_FILES_REPLACE_REFERENCE => files_replace_ref(&mut ws.state, request),
        _ => return None,
    })
}

fn save_copy_as<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    guids: &mut dyn GuidSource,
    version: &str,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    let args: SaveCopyAsArgs = decode_wire_arguments(METHOD_DOCUMENTS_SAVE_COPY_AS, request)?;
    let id = resolve_doc_id(&ws.state, args.document)?;
    let dest = require_copy_target(&args.target_file_name)?;
    let metadata = args.metadata.map(|given| *given).unwrap_or_default();
    refuse_template(&metadata)?;
    let warnings = ws
        .save_document_copy(id, (Path::new(dest), &metadata), version, guids)
        .map_err(|e| Error(e.to_string()))?;
    encode_saved_copy(id, dest, warnings)
}

fn require_copy_target(raw: &str) -> Result<&str, Error> {
    let dest = raw.trim();
    if dest.is_empty() {
        return Err(Error(
            "documents.saveCopyAs: targetFileName must not be empty".into(),
        ));
    }
    Ok(dest)
}

fn encode_saved_copy(
    id: DocumentId,
    dest: &str,
    warnings: Vec<crate::session::SaveWarning>,
) -> Result<Vec<u8>, Error> {
    let wire_warnings = map_warnings(id, warnings);
    encode_wire_reply(&SaveDocumentResult {
        full_document_name: dest.into(),
        warnings: (!wire_warnings.is_empty()).then_some(wire_warnings),
    })
}

/// The reply of a save: the file that has the bytes now, and what the save could not do.
pub(super) fn saved_reply(
    state: &WorkspaceState,
    id: DocumentId,
    warnings: Vec<crate::session::SaveWarning>,
) -> Result<Vec<u8>, Error> {
    let document = state
        .require_document(id)
        .map_err(|e| Error(e.to_string()))?;
    let warnings = map_warnings(id, warnings);
    encode_wire_reply(&SaveDocumentResult {
        full_document_name: crate::derived_tables::link_name(document),
        warnings: (!warnings.is_empty()).then_some(warnings),
    })
}

/// The copy has the content of its document, thus there is no place for a template.
fn refuse_template(metadata: &NewFileMetadata) -> Result<(), Error> {
    if metadata.template_file.is_empty() {
        return Ok(());
    }
    Err(Error(format!(
        "documents.saveCopyAs: metadata.templateFile {:?}: expected no template for a copy",
        metadata.template_file
    )))
}

fn batch_save<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    guids: &mut dyn GuidSource,
    version: &str,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    let args: BatchSaveArgs = decode_wire_arguments(METHOD_DOCUMENTS_BATCH_SAVE, request)?;
    let op = parse_batch_op(&args.operation)?;
    let mut results = Vec::new();
    for item in args.items.unwrap_or_default() {
        results.push(run_batch_item(ws, guids, version, op, item));
    }
    let saved = results.iter().filter(|r| r.ok).count() as i64;
    encode_wire_reply(&BatchSaveResult {
        saved,
        results: Some(results),
    })
}

#[derive(Clone, Copy)]
enum BatchOp {
    Save,
    SaveAs,
    SaveCopyAs,
}

fn parse_batch_op(raw: &str) -> Result<BatchOp, Error> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "" | "save" => Ok(BatchOp::Save),
        "saveas" | "save_as" => Ok(BatchOp::SaveAs),
        "savecopyas" | "save_copy_as" => Ok(BatchOp::SaveCopyAs),
        other => Err(Error(format!(
            "documents.batchSave: unknown operation {other:?} (want save|saveAs|saveCopyAs)"
        ))),
    }
}

fn run_batch_item<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    guids: &mut dyn GuidSource,
    version: &str,
    op: BatchOp,
    item: BatchSaveItem,
) -> BatchSaveItemResult {
    let outcome = execute_batch_save(ws, guids, version, op, &item);
    batch_item_result(item, outcome)
}

fn batch_item_result(
    item: BatchSaveItem,
    outcome: Result<(String, Vec<SaveWarning>), Error>,
) -> BatchSaveItemResult {
    let (ok, full_document_name, error, warnings) = match outcome {
        Ok((full, warns)) => (true, full, String::new(), Some(warns)),
        Err(err) => (false, item.target_file_name, err.0, None),
    };
    BatchSaveItemResult {
        document: item.document,
        full_document_name,
        ok,
        error,
        warnings,
    }
}

fn execute_batch_save<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    guids: &mut dyn GuidSource,
    version: &str,
    op: BatchOp,
    item: &BatchSaveItem,
) -> Result<(String, Vec<SaveWarning>), Error> {
    let id = resolve_doc_id(&ws.state, item.document)?;
    let target = item.target_file_name.trim();
    let warns = run_batch_op(ws, guids, version, (op, id, target))?;
    Ok((batch_saved_name(ws, id, target), map_warnings(id, warns)))
}

fn run_batch_op<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    guids: &mut dyn GuidSource,
    version: &str,
    (op, id, target): (BatchOp, DocumentId, &str),
) -> Result<Vec<crate::session::SaveWarning>, Error> {
    let meta = NewFileMetadata::default();
    let res = match op {
        BatchOp::Save => ws.save_document(id, version, guids),
        BatchOp::SaveAs => ws.save_document_as(id, Path::new(target), version, guids),
        BatchOp::SaveCopyAs => {
            ws.save_document_copy(id, (Path::new(target), &meta), version, guids)
        }
    };
    res.map_err(|e| Error(e.to_string()))
}

fn batch_saved_name<F: DocumentFiles>(ws: &Workspace<F>, id: DocumentId, target: &str) -> String {
    if !target.is_empty() {
        return target.to_owned();
    }
    ws.document(id)
        .and_then(OpenDocument::path)
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_default()
}

fn list_sub_types(ws: &WorkspaceState) -> Result<Vec<u8>, Error> {
    encode_wire_reply(&ListDocumentSubTypesResult {
        sub_types: Some(ws.aux.host_ext.sub_types.clone()),
    })
}

fn register_sub_type(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: RegisterDocumentSubTypeArgs =
        decode_wire_arguments(METHOD_DOCUMENTS_REGISTER_SUB_TYPE, request)?;
    let id = validate_sub_type_registration(ws, &args)?;
    ws.aux.host_ext.sub_types.push(DocumentSubTypeInfo {
        id: id.into(),
        base_type: args.base_type,
        display_name: args.display_name,
    });
    ok_reply()
}

fn validate_sub_type_registration<'a>(
    ws: &WorkspaceState,
    args: &'a RegisterDocumentSubTypeArgs,
) -> Result<&'a str, Error> {
    let id = args.id.trim();
    if id.is_empty() {
        return Err(Error(
            "documents.registerSubType: id must not be empty".into(),
        ));
    }
    check_sub_type_base(&args.base_type)?;
    if ws.aux.host_ext.sub_types.iter().any(|s| s.id == id) {
        return Err(Error(format!(
            "documents.registerSubType: subType {id:?} is already registered"
        )));
    }
    Ok(id)
}

fn check_sub_type_base(base: &str) -> Result<(), Error> {
    if matches!(base, "part" | "assembly" | "drawing" | "presentation") {
        return Ok(());
    }
    Err(Error(format!(
        "documents.registerSubType: unknown baseType {base:?} (want part|assembly|drawing|presentation)"
    )))
}

fn map_warnings(id: DocumentId, warnings: Vec<crate::session::SaveWarning>) -> Vec<SaveWarning> {
    warnings
        .into_iter()
        .map(|w| SaveWarning {
            document: id.raw(),
            code: w.code,
            detail: w.detail,
        })
        .collect()
}
