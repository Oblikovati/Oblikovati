// SPDX-License-Identifier: GPL-2.0-only
//! Document lifecycle, update/rebuild, and transaction wire handlers for [`crate::WorkspaceHost`].

use super::{decode_wire_arguments, encode_wire_reply, ok_reply};
use crate::{session::OpenDocument, workspace::Workspace};
use oblikovati_api::{Error, wire::*};
use oblikovati_foundation::{DocumentId, DocumentKind, GuidSource};
use oblikovati_part::{FeatureEvaluationStatus, PartFeatureSlice};
use oblikovati_storage::DocumentFiles;
use std::path::Path;

const METHOD_DOCUMENTS_ACTIVE: &str = "documents.active";

pub(super) const METHODS: &[&str] = &[
    METHOD_APPLICATION_API_VERSION,
    METHOD_DOCUMENTS_CREATE,
    METHOD_DOCUMENTS_OPEN,
    METHOD_DOCUMENTS_SAVE,
    METHOD_DOCUMENTS_SAVE_AS,
    METHOD_DOCUMENTS_CLOSE,
    METHOD_DOCUMENTS_LIST,
    METHOD_DOCUMENTS_ACTIVE,
    METHOD_DOCUMENTS_ACTIVATE,
    METHOD_DOCUMENTS_UPDATE,
    METHOD_DOCUMENTS_REBUILD,
    METHOD_DOCUMENTS_REQUIRES_UPDATE,
    METHOD_TRANSACTION_BEGIN,
    METHOD_TRANSACTION_END,
    METHOD_TRANSACTION_ABORT,
    METHOD_TRANSACTION_UNDO,
    METHOD_TRANSACTION_REDO,
    METHOD_TRANSACTION_STATE,
    METHOD_TRANSACTION_HISTORY,
];

pub(super) fn try_dispatch<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    guids: &mut dyn GuidSource,
    version: &str,
    method: &str,
    request: &[u8],
) -> Option<Result<Vec<u8>, Error>> {
    if method == METHOD_APPLICATION_API_VERSION {
        return Some(api_version());
    }
    if method.starts_with("documents.") {
        return try_document(ws, guids, version, method, request);
    }
    if method.starts_with("transaction.") {
        return super::transactions::try_transaction(ws, method, request);
    }
    None
}

fn api_version() -> Result<Vec<u8>, Error> {
    encode_wire_reply(&ApplicationApiVersionResult {
        version: oblikovati_api::VERSION.into(),
        major: i64::from(oblikovati_api::API_MAJOR),
        minor: i64::from(oblikovati_api::API_MINOR),
    })
}

fn try_document<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    guids: &mut dyn GuidSource,
    version: &str,
    method: &str,
    request: &[u8],
) -> Option<Result<Vec<u8>, Error>> {
    Some(match method {
        METHOD_DOCUMENTS_CREATE => doc_create(ws, guids, version, request),
        METHOD_DOCUMENTS_OPEN => doc_open(ws, guids, version, request),
        METHOD_DOCUMENTS_SAVE => doc_save(ws, guids, version, request),
        METHOD_DOCUMENTS_SAVE_AS => doc_save_as(ws, guids, version, request),
        METHOD_DOCUMENTS_CLOSE => doc_close(ws, request),
        METHOD_DOCUMENTS_LIST => doc_list(ws),
        METHOD_DOCUMENTS_ACTIVE => doc_active(ws),
        METHOD_DOCUMENTS_ACTIVATE => doc_activate(ws, request),
        _ => return try_document_eval(ws, method, request),
    })
}

fn try_document_eval<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    method: &str,
    request: &[u8],
) -> Option<Result<Vec<u8>, Error>> {
    Some(match method {
        METHOD_DOCUMENTS_UPDATE => doc_update(ws, request, false),
        METHOD_DOCUMENTS_REBUILD => doc_update(ws, request, true),
        METHOD_DOCUMENTS_REQUIRES_UPDATE => doc_requires_update(ws),
        _ => return None,
    })
}

fn doc_create<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    guids: &mut dyn GuidSource,
    version: &str,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    let args: CreateDocumentArgs = decode_wire_arguments(METHOD_DOCUMENTS_CREATE, request)?;
    let kind = parse_doc_kind(&args.type_)?;
    let name = if args.name.is_empty() {
        format!("Untitled {}", doc_kind_label(kind))
    } else {
        args.name
    };
    let id = ws
        .create_document(kind, name, version, guids)
        .map_err(|e| Error(e.to_string()))?;
    encode_wire_reply(&document_info(ws, id)?)
}

fn doc_open<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    guids: &mut dyn GuidSource,
    version: &str,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    let args: OpenDocumentArgs = decode_wire_arguments(METHOD_DOCUMENTS_OPEN, request)?;
    let id = ws
        .open_document(Path::new(&args.full_document_name), version, guids)
        .map_err(|e| Error(e.to_string()))?;
    encode_wire_reply(&document_info(ws, id)?)
}

fn doc_save<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    guids: &mut dyn GuidSource,
    version: &str,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    let args: SaveDocumentArgs = decode_wire_arguments(METHOD_DOCUMENTS_SAVE, request)?;
    let id = resolve_doc_id(ws, args.document)?;
    ws.save_document(id, version, guids)
        .map_err(|e| Error(e.to_string()))?;
    ok_reply()
}

fn doc_save_as<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    guids: &mut dyn GuidSource,
    version: &str,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    let args: SaveDocumentAsArgs = decode_wire_arguments(METHOD_DOCUMENTS_SAVE_AS, request)?;
    let id = resolve_doc_id(ws, args.document)?;
    ws.save_document_as(id, Path::new(&args.new_full_document_name), version, guids)
        .map_err(|e| Error(e.to_string()))?;
    ok_reply()
}

fn doc_close<F: DocumentFiles>(ws: &mut Workspace<F>, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: CloseDocumentArgs = decode_wire_arguments(METHOD_DOCUMENTS_CLOSE, request)?;
    let id = resolve_doc_id(ws, args.id)?;
    ws.close_document(id, args.force)
        .map_err(|e| Error(e.to_string()))?;
    ok_reply()
}

fn doc_list<F: DocumentFiles>(ws: &Workspace<F>) -> Result<Vec<u8>, Error> {
    let docs: Vec<DocumentInfo> = ws
        .documents()
        .keys()
        .filter_map(|&id| document_info(ws, id).ok())
        .collect();
    encode_wire_reply(&ListDocumentsResult {
        documents: Some(docs),
    })
}

fn doc_active<F: DocumentFiles>(ws: &Workspace<F>) -> Result<Vec<u8>, Error> {
    let id = ws
        .active_document_id()
        .ok_or_else(|| Error("documents.active: no active document".into()))?;
    encode_wire_reply(&document_info(ws, id)?)
}

fn doc_activate<F: DocumentFiles>(ws: &mut Workspace<F>, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: ActivateDocumentArgs = decode_wire_arguments(METHOD_DOCUMENTS_ACTIVATE, request)?;
    let id = DocumentId::new(args.id).map_err(|e| Error(e.to_string()))?;
    ws.set_active_document(id)
        .map_err(|e| Error(e.to_string()))?;
    encode_wire_reply(&document_info(ws, id)?)
}

fn doc_requires_update<F: DocumentFiles>(ws: &Workspace<F>) -> Result<Vec<u8>, Error> {
    let doc = ws
        .active_document()
        .ok_or_else(|| Error("documents.requiresUpdate: no active document".into()))?;
    encode_wire_reply(&RequiresUpdateResult {
        requires_update: doc.requires_update(),
    })
}

fn doc_update<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    request: &[u8],
    rebuild: bool,
) -> Result<Vec<u8>, Error> {
    let args: UpdateDocumentArgs = decode_wire_arguments(METHOD_DOCUMENTS_UPDATE, request)?;
    let id = active_id(ws)?;
    if rebuild {
        ws.part_service_mut(id).clear();
    }
    let errors = evaluate_active_document(ws, id)?;
    if !errors.is_empty() && !args.accept_errors_and_continue {
        return Err(Error(format!(
            "documents.update failed: {}",
            errors[0].message
        )));
    }
    let _ = ws.sync_downstream(id);
    let err_opt = (!errors.is_empty()).then_some(errors);
    encode_wire_reply(&UpdateDocumentResult {
        requires_update: false,
        errors: err_opt,
    })
}

fn evaluate_active_document<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    id: DocumentId,
) -> Result<Vec<FeatureError>, Error> {
    let kind = ws
        .document(id)
        .map(OpenDocument::kind)
        .ok_or_else(|| Error("document not found".into()))?;
    match kind {
        DocumentKind::Part => evaluate_part_update(ws, id),
        DocumentKind::Assembly => ws.evaluate_assembly(id).map(|_| Vec::new()).map_err(ws_err),
        DocumentKind::Drawing => ws.project_drawing(id).map(|_| Vec::new()).map_err(ws_err),
        DocumentKind::Presentation => Ok(Vec::new()),
    }
}

fn ws_err(e: impl std::fmt::Display) -> Error {
    Error(e.to_string())
}

fn evaluate_part_update<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    id: DocumentId,
) -> Result<Vec<FeatureError>, Error> {
    refresh_part_cut_edges(ws, id);
    let evaluated = ws.evaluate_part(id).map_err(|e| Error(e.to_string()))?;
    let Some(part) = ws.document(id).and_then(OpenDocument::as_part) else {
        return Ok(Vec::new());
    };
    Ok(collect_feature_errors(part.document(), &evaluated))
}

fn refresh_part_cut_edges<F: DocumentFiles>(ws: &mut Workspace<F>, id: DocumentId) {
    let Some(part) = ws.document(id).and_then(OpenDocument::as_part) else {
        return;
    };
    for sid in work_plane_sketch_ids(part.document()) {
        refresh_single_cut_edge_sketch(ws, id, sid);
    }
}

fn work_plane_sketch_ids(doc: &oblikovati_part::PartDocument) -> Vec<u64> {
    doc.sketches()
        .sketches()
        .iter()
        .filter(|s| {
            matches!(
                s.placement(),
                oblikovati_sketch::SketchPlacement::WorkPlane(_)
            )
        })
        .filter(|s| !s.geometry().lines().is_empty())
        .map(|s| s.id().0)
        .collect()
}

fn refresh_single_cut_edge_sketch<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    id: DocumentId,
    sid: u64,
) {
    let Some(mut copy) = ws
        .document(id)
        .and_then(OpenDocument::as_part)
        .map(|s| s.document().clone())
    else {
        return;
    };
    let req = format!(r#"{{"sketchIndex":{sid}}}"#);
    let svc = ws.part_service_mut(id);
    if PartFeatureSlice::dispatch_wire(&mut copy, svc, METHOD_SKETCH_PROJECT_CUT_EDGES, &req)
        .is_ok()
    {
        let _ = ws.edit_part(id, "Refresh Cut Edges", |doc| {
            *doc = copy;
            Ok(())
        });
    }
}

fn collect_feature_errors(
    doc: &oblikovati_part::PartDocument,
    evaluated: &oblikovati_part::EvaluatedPart,
) -> Vec<FeatureError> {
    evaluated
        .health()
        .iter()
        .filter_map(|rec| feature_error_from_record(doc, rec))
        .collect()
}

fn feature_error_from_record<E: std::fmt::Debug>(
    doc: &oblikovati_part::PartDocument,
    rec: &oblikovati_part::FeatureHealthRecord<E>,
) -> Option<FeatureError> {
    let message = match &rec.status {
        FeatureEvaluationStatus::Failed(err) => format!("{err:?}"),
        FeatureEvaluationStatus::ConditionFailed(err) => err.to_string(),
        _ => return None,
    };
    let (name, kind) = feature_meta(doc, rec.feature);
    Some(FeatureError {
        id: rec.feature.0,
        name,
        kind,
        message,
    })
}

fn feature_meta(
    doc: &oblikovati_part::PartDocument,
    id: oblikovati_foundation::DatumFeatureId,
) -> (String, String) {
    doc.features()
        .features()
        .iter()
        .find(|f| f.id().0 == id.0)
        .map(|f| {
            let kind = match f.definition().kind() {
                "sketch-prism" => "extrude",
                other => other,
            };
            (f.name().to_owned(), kind.to_owned())
        })
        .unwrap_or_else(|| (format!("Feature{}", id.0), "feature".into()))
}

pub(super) fn active_id<F: DocumentFiles>(ws: &Workspace<F>) -> Result<DocumentId, Error> {
    ws.active_document_id()
        .ok_or_else(|| Error("no active document".into()))
}

pub(super) fn resolve_doc_id<F: DocumentFiles>(
    ws: &Workspace<F>,
    raw: u64,
) -> Result<DocumentId, Error> {
    if raw == 0 {
        return active_id(ws);
    }
    DocumentId::new(raw).map_err(|e| Error(e.to_string()))
}

fn document_info<F: DocumentFiles>(
    ws: &Workspace<F>,
    id: DocumentId,
) -> Result<DocumentInfo, Error> {
    let doc = ws
        .document(id)
        .ok_or_else(|| Error(format!("document {}: not found", id.raw())))?;
    Ok(DocumentInfo {
        id: id.raw(),
        name: doc.display_name().to_owned(),
        type_: doc_kind_label(doc.kind()).to_owned(),
        dirty: doc.is_dirty(),
        visible: true,
        active: ws.active_document_id() == Some(id),
        ..DocumentInfo::default()
    })
}

fn parse_doc_kind(raw: &str) -> Result<DocumentKind, Error> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "part" | "1" => Ok(DocumentKind::Part),
        "assembly" | "2" => Ok(DocumentKind::Assembly),
        "drawing" | "3" => Ok(DocumentKind::Drawing),
        "presentation" | "4" => Ok(DocumentKind::Presentation),
        other => Err(Error(format!(
            "document type {other:?}: expected part, assembly, drawing, or presentation"
        ))),
    }
}

fn doc_kind_label(kind: DocumentKind) -> &'static str {
    match kind {
        DocumentKind::Part => "part",
        DocumentKind::Assembly => "assembly",
        DocumentKind::Drawing => "drawing",
        DocumentKind::Presentation => "presentation",
    }
}
