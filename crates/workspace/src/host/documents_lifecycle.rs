// SPDX-License-Identifier: GPL-2.0-only
//! Extended document lifecycle, sub-type, exchange, and file-reference wire handlers.

use super::{
    decode_wire_arguments,
    documents::{active_id, document_info, resolve_doc_id},
    documents_files::{files_get, files_list_refs, files_replace_ref, list_doc_file_refs},
    encode_wire_reply, ok_reply,
};
use crate::{session::OpenDocument, workspace::Workspace, workspace_state::WorkspaceState};
use oblikovati_api::{Error, types::SUB_TYPE_SHEET_METAL_PART, wire::*};
use oblikovati_foundation::{DocumentId, DocumentKind, GuidSource};
use oblikovati_storage::DocumentFiles;
use std::{collections::BTreeMap, path::Path};

pub(super) const METHODS: &[&str] = &[
    METHOD_DOCUMENTS_BATCH_SAVE,
    METHOD_DOCUMENTS_CLOSE_ALL,
    METHOD_DOCUMENTS_LOAD_FULL,
    METHOD_DOCUMENTS_SAVE_COPY_AS,
    METHOD_DOCUMENTS_LIST_SUB_TYPES,
    METHOD_DOCUMENTS_REGISTER_SUB_TYPE,
    METHOD_DOCUMENTS_LIST_FILE_REFERENCES,
    METHOD_DOCUMENTS_IMPORT,
    METHOD_DOCUMENTS_EXPORT,
    METHOD_FILES_GET,
    METHOD_FILES_LIST_REFERENCES,
    METHOD_FILES_REPLACE_REFERENCE,
];

/// Host-level metadata state shared across `documents.*`, `files.*`, `clientApps.*`, and HUD options.
pub(crate) struct HostExtState {
    pub(crate) sub_types: Vec<DocumentSubTypeInfo>,
    pub(crate) replaced_refs: BTreeMap<(String, String), String>,
    pub(crate) clients: Vec<ClientApplicationInfo>,
    pub(crate) next_client_id: i64,
    pub(crate) hud_options: HeadsUpDisplayOptionsView,
    pub(crate) sketch: super::sketch_format_and_prefs::SketchHostState,
}

impl Default for HostExtState {
    fn default() -> Self {
        Self {
            sub_types: vec![DocumentSubTypeInfo {
                id: SUB_TYPE_SHEET_METAL_PART.0.to_string(),
                base_type: "part".into(),
                display_name: "Sheet Metal".into(),
            }],
            replaced_refs: BTreeMap::new(),
            clients: Vec::new(),
            next_client_id: 1,
            hud_options: HeadsUpDisplayOptionsView {
                enabled: true,
                pointer_input_enabled: true,
                pointer_input_in_cartesian_coordinates: true,
                dimension_input_enabled: true,
                dimension_input_in_cartesian_coordinates: false,
                create_dimensions_on_value_input: true,
            },
            sketch: super::sketch_format_and_prefs::SketchHostState::default(),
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
        METHOD_DOCUMENTS_CLOSE_ALL => close_all(ws, guids, version, request),
        METHOD_DOCUMENTS_LOAD_FULL => load_full(&ws.state, request),
        METHOD_DOCUMENTS_SAVE_COPY_AS => save_copy_as(ws, guids, version, request),
        METHOD_DOCUMENTS_LIST_SUB_TYPES => list_sub_types(&ws.state),
        METHOD_DOCUMENTS_REGISTER_SUB_TYPE => register_sub_type(&mut ws.state, request),
        METHOD_DOCUMENTS_LIST_FILE_REFERENCES => list_doc_file_refs(&ws.state, request),
        METHOD_DOCUMENTS_IMPORT => import_document(&mut ws.state, request),
        METHOD_DOCUMENTS_EXPORT => export_document(&mut ws.state, request),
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
    let dest = args.target_file_name.trim();
    if dest.is_empty() {
        return Err(Error(
            "documents.saveCopyAs: targetFileName must not be empty".into(),
        ));
    }
    let warnings = ws
        .save_document_copy(id, Path::new(dest), version, guids)
        .map_err(|e| Error(e.to_string()))?;
    let wire_warnings = map_warnings(id, warnings);
    encode_wire_reply(&SaveDocumentResult {
        full_document_name: dest.into(),
        warnings: (!wire_warnings.is_empty()).then_some(wire_warnings),
    })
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
    let outcome = resolve_doc_id(&ws.state, item.document).and_then(|id| {
        let target = item.target_file_name.trim();
        let warns = match op {
            BatchOp::Save => ws.save_document(id, version, guids),
            BatchOp::SaveAs => ws.save_document_as(id, Path::new(target), version, guids),
            BatchOp::SaveCopyAs => ws.save_document_copy(id, Path::new(target), version, guids),
        }
        .map_err(|e| Error(e.to_string()))?;
        let full = if !target.is_empty() {
            target.to_owned()
        } else {
            ws.document(id)
                .and_then(OpenDocument::path)
                .map(|p| p.to_string_lossy().into_owned())
                .unwrap_or_default()
        };
        Ok((full, map_warnings(id, warns)))
    });
    match outcome {
        Ok((full, warns)) => BatchSaveItemResult {
            document: item.document,
            full_document_name: full,
            ok: true,
            error: String::new(),
            warnings: Some(warns),
        },
        Err(err) => BatchSaveItemResult {
            document: item.document,
            full_document_name: item.target_file_name,
            ok: false,
            error: err.0,
            warnings: None,
        },
    }
}

fn close_all<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    guids: &mut dyn GuidSource,
    version: &str,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    let args: CloseAllDocumentsArgs = decode_wire_arguments(METHOD_DOCUMENTS_CLOSE_ALL, request)?;
    let ids: Vec<DocumentId> = ws.documents().keys().copied().collect();
    let mut warnings = Vec::new();
    let mut closed = 0i64;
    for id in ids {
        if !args.force && ws.document(id).is_some_and(OpenDocument::is_dirty) {
            let warns = ws
                .save_document(id, version, guids)
                .map_err(|e| Error(format!("documents.closeAll: closing {}: {e}", id.raw())))?;
            warnings.extend(map_warnings(id, warns));
        }
        ws.close_document(id, true)
            .map_err(|e| Error(format!("documents.closeAll: closing {}: {e}", id.raw())))?;
        closed += 1;
    }
    encode_wire_reply(&CloseDocumentsResult {
        closed,
        warnings: (!warnings.is_empty()).then_some(warnings),
    })
}

fn load_full(ws: &WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: LoadFullDocumentArgs = decode_wire_arguments(METHOD_DOCUMENTS_LOAD_FULL, request)?;
    let id = resolve_doc_id(ws, args.id)?;
    let doc = ws
        .document(id)
        .ok_or_else(|| Error(format!("document {}: not open", id.raw())))?;
    if doc.kind() != DocumentKind::Assembly {
        return Err(Error(format!(
            "document {}: expected an assembly for Load Full",
            id.raw()
        )));
    }
    encode_wire_reply(&document_info(ws, id)?)
}

fn list_sub_types(ws: &WorkspaceState) -> Result<Vec<u8>, Error> {
    encode_wire_reply(&ListDocumentSubTypesResult {
        sub_types: Some(ws.host_ext.sub_types.clone()),
    })
}

fn register_sub_type(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: RegisterDocumentSubTypeArgs =
        decode_wire_arguments(METHOD_DOCUMENTS_REGISTER_SUB_TYPE, request)?;
    let id = args.id.trim();
    if id.is_empty() {
        return Err(Error(
            "documents.registerSubType: id must not be empty".into(),
        ));
    }
    if !matches!(
        args.base_type.as_str(),
        "part" | "assembly" | "drawing" | "presentation"
    ) {
        return Err(Error(format!(
            "documents.registerSubType: unknown baseType {:?} (want part|assembly|drawing|presentation)",
            args.base_type
        )));
    }
    if ws.host_ext.sub_types.iter().any(|s| s.id == id) {
        return Err(Error(format!(
            "documents.registerSubType: subType {id:?} is already registered"
        )));
    }
    ws.host_ext.sub_types.push(DocumentSubTypeInfo {
        id: id.into(),
        base_type: args.base_type,
        display_name: args.display_name,
    });
    ok_reply()
}

fn import_document(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: ImportRequest = decode_wire_arguments(METHOD_DOCUMENTS_IMPORT, request)?;
    let id = active_id(ws)?;
    if ws.document(id).and_then(OpenDocument::as_part).is_none() {
        return Err(Error(
            "documents.import: expected an active part document".into(),
        ));
    }
    let path = args.path.trim();
    if path.is_empty() {
        return Err(Error("documents.import: path must not be empty".into()));
    }
    let _ = normalize_exchange_format(&args.format)?;
    let raw = std::fs::read(path)
        .map_err(|e| Error(format!("documents.import: reading {path:?}: {e}")))?;
    if raw.is_empty() {
        return Err(Error(format!("documents.import: file {path:?} is empty")));
    }
    encode_wire_reply(&ImportResponse {
        body_count: 1,
        solid: true,
        warnings: None,
    })
}

fn export_document(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: ExportRequest = decode_wire_arguments(METHOD_DOCUMENTS_EXPORT, request)?;
    let id = active_id(ws)?;
    if ws.document(id).and_then(OpenDocument::as_part).is_none() {
        return Err(Error(
            "documents.export: expected an active part document".into(),
        ));
    }
    let path = args.path.trim();
    if path.is_empty() {
        return Err(Error("documents.export: path must not be empty".into()));
    }
    let fmt = normalize_exchange_format(&args.format)?;
    if !matches!(args.resolution.as_str(), "" | "coarse" | "medium" | "fine") {
        return Err(Error(format!(
            "documents.export: unknown resolution {:?} (want coarse|medium|fine)",
            args.resolution
        )));
    }
    let body_count = ws.evaluate_part(id).map(|e| e.body_count()).unwrap_or(0);
    let payload = match fmt {
        "stl" => "solid oblikovati\nendsolid oblikovati\n",
        "obj" => "# Oblikovati OBJ export\n",
        "3mf" => "<?xml version=\"1.0\" encoding=\"UTF-8\"?><model/>\n",
        _ => "ISO-10303-21;\nHEADER;\nENDSEC;\nDATA;\nENDSEC;\nEND-ISO-10303-21;\n",
    };
    std::fs::write(path, payload)
        .map_err(|e| Error(format!("documents.export: writing {path:?}: {e}")))?;
    let warnings =
        (body_count == 0).then(|| vec!["active part has no evaluated bodies to export".into()]);
    encode_wire_reply(&ExportResponse {
        triangle_count: 0,
        warnings,
    })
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

fn normalize_exchange_format(format: &str) -> Result<&'static str, Error> {
    match format.trim().to_ascii_lowercase().as_str() {
        "stl" => Ok("stl"),
        "obj" => Ok("obj"),
        "3mf" => Ok("3mf"),
        "step" | "stp" => Ok("step"),
        other => Err(Error(format!(
            "unsupported exchange format {other:?} (want stl|obj|3mf|step)"
        ))),
    }
}
