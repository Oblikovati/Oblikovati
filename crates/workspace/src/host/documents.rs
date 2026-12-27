// SPDX-License-Identifier: GPL-2.0-only
//! Document lifecycle, update/rebuild, and transaction wire handlers for [`crate::WorkspaceHost`].

use super::{decode_wire_arguments, documents_lifecycle::saved_reply, encode_wire_reply, ok_reply};
use crate::{session::OpenDocument, workspace::Workspace, workspace_state::WorkspaceState};
use oblikovati_api::{Error, wire::*};
use oblikovati_foundation::{DocumentId, DocumentKind, GuidSource};
use oblikovati_part::FeatureEvaluationStatus;
use oblikovati_storage::DocumentFiles;
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};

pub(super) const METHODS: &[&str] = &[
    METHOD_APPLICATION_API_VERSION,
    METHOD_DOCUMENTS_CREATE,
    METHOD_DOCUMENTS_OPEN,
    METHOD_DOCUMENTS_LOAD_FULL,
    METHOD_DOCUMENTS_SAVE,
    METHOD_DOCUMENTS_SAVE_AS,
    METHOD_DOCUMENTS_EXPORT,
    METHOD_DOCUMENTS_CLOSE,
    METHOD_DOCUMENTS_CLOSE_ALL,
    METHOD_DOCUMENTS_LIST,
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
    METHOD_TRANSACTION_JUMP_TO,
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
    if let Some(reply) = super::updater::try_dispatch(&mut ws.state, version, method, request) {
        return Some(reply);
    }
    if method.starts_with("documents.") {
        return try_document(ws, guids, version, method, request);
    }
    if method.starts_with("transaction.") {
        return super::transactions::try_transaction(&mut ws.state, method, request);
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
        METHOD_DOCUMENTS_OPEN => doc_open(ws, guids, version, request),
        METHOD_DOCUMENTS_LOAD_FULL => doc_load_full(ws, guids, version, request),
        METHOD_DOCUMENTS_SAVE => doc_save(ws, guids, version, request),
        METHOD_DOCUMENTS_SAVE_AS => doc_save_as(ws, guids, version, request),
        METHOD_DOCUMENTS_CLOSE_ALL => doc_close_all(ws, guids, version, request),
        METHOD_DOCUMENTS_EXPORT => super::document_export::export_document(ws, request),
        _ => return try_document_state(&mut ws.state, guids, version, method, request),
    })
}

fn try_document_state(
    ws: &mut WorkspaceState,
    guids: &mut dyn GuidSource,
    version: &str,
    method: &str,
    request: &[u8],
) -> Option<Result<Vec<u8>, Error>> {
    Some(match method {
        METHOD_DOCUMENTS_CREATE => doc_create(ws, guids, version, request),
        METHOD_DOCUMENTS_CLOSE => doc_close(ws, request),
        METHOD_DOCUMENTS_LIST => doc_list(ws),
        METHOD_DOCUMENTS_ACTIVATE => doc_activate(ws, request),
        METHOD_DOCUMENTS_UPDATE => doc_update(ws, request, false),
        METHOD_DOCUMENTS_REBUILD => doc_update(ws, request, true),
        METHOD_DOCUMENTS_REQUIRES_UPDATE => doc_requires_update(ws),
        _ => return None,
    })
}

fn doc_create(
    ws: &mut WorkspaceState,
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
    if !args.sub_type.trim().is_empty() {
        ws.require_document_mut(id)
            .map_err(|cause| Error(cause.to_string()))?
            .declare_sub_type(args.sub_type.trim());
    }
    encode_wire_reply(&document_info(ws, id)?)
}

fn doc_open<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    guids: &mut dyn GuidSource,
    version: &str,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    let args: OpenDocumentArgs = decode_wire_arguments(METHOD_DOCUMENTS_OPEN, request)?;
    if args.defer_content {
        // The caller expects a document that does not read or update its sources.
        return Err(Error(format!(
            "documents.open {:?}, deferContent true: expected false, because this version \
             always reads the content",
            args.full_document_name
        )));
    }
    let id = ws
        .open_document_with_options(
            Path::new(&args.full_document_name),
            args.express,
            version,
            guids,
        )
        .map_err(|e| Error(e.to_string()))?;
    encode_wire_reply(&document_info(&ws.state, id)?)
}

fn doc_load_full<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    guids: &mut dyn GuidSource,
    version: &str,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    let args: LoadFullDocumentArgs = decode_wire_arguments(METHOD_DOCUMENTS_LOAD_FULL, request)?;
    let id = resolve_doc_id(&ws.state, args.id)?;
    ws.load_full_document(id, version, guids)
        .map_err(|e| Error(e.to_string()))?;
    encode_wire_reply(&document_info(&ws.state, id)?)
}

fn doc_save<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    guids: &mut dyn GuidSource,
    version: &str,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    let args: SaveDocumentArgs = decode_wire_arguments(METHOD_DOCUMENTS_SAVE, request)?;
    let id = resolve_doc_id(&ws.state, args.document)?;
    let warnings = ws
        .save_document(id, version, guids)
        .map_err(|e| Error(e.to_string()))?;
    saved_reply(&ws.state, id, warnings)
}

fn doc_save_as<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    guids: &mut dyn GuidSource,
    version: &str,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    let args: SaveDocumentAsArgs = decode_wire_arguments(METHOD_DOCUMENTS_SAVE_AS, request)?;
    let id = resolve_doc_id(&ws.state, args.document)?;
    let warnings = ws
        .save_document_as(id, Path::new(&args.new_full_document_name), version, guids)
        .map_err(|e| Error(e.to_string()))?;
    saved_reply(&ws.state, id, warnings)
}

fn doc_close(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: CloseDocumentArgs = decode_wire_arguments(METHOD_DOCUMENTS_CLOSE, request)?;
    let id = resolve_doc_id(ws, args.id)?;
    ws.close_document(id, args.force)
        .map_err(|e| Error(e.to_string()))?;
    ok_reply()
}

fn doc_close_all<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    guids: &mut dyn GuidSource,
    version: &str,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    let args: CloseAllDocumentsArgs = decode_wire_arguments(METHOD_DOCUMENTS_CLOSE_ALL, request)?;
    let order = topological_close_order(&ws.state)?;
    let mut warnings = Vec::new();
    for &id in &order {
        warnings.extend(close_one_document(ws, guids, version, id, args.force)?);
    }
    let closed = i64::try_from(order.len()).unwrap_or(i64::MAX);
    encode_wire_reply(&CloseDocumentsResult {
        closed,
        warnings: (!warnings.is_empty()).then_some(warnings),
    })
}

fn close_one_document<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    guids: &mut dyn GuidSource,
    version: &str,
    id: DocumentId,
    force: bool,
) -> Result<Vec<SaveWarning>, Error> {
    let mut warnings = Vec::new();
    if ws.state.document(id).is_none() {
        // A component closed together with the last assembly that used it.
        return Ok(warnings);
    }
    let dirty = ws.state.document(id).is_some_and(OpenDocument::is_dirty);
    if !force && dirty {
        let saved = ws.save_document(id, version, guids).map_err(ws_err)?;
        warnings.extend(saved.into_iter().map(|w| SaveWarning {
            document: id.raw(),
            code: w.code,
            detail: w.detail,
        }));
    }
    ws.close_document(id, force).map_err(ws_err)?;
    Ok(warnings)
}

type CloseGraph = (
    BTreeMap<DocumentId, BTreeSet<DocumentId>>,
    BTreeMap<DocumentId, usize>,
);

fn topological_close_order(ws: &WorkspaceState) -> Result<Vec<DocumentId>, Error> {
    let open: BTreeSet<DocumentId> = ws.documents().keys().copied().collect();
    let (sources_by_consumer, mut pending) = build_close_graph(&open, ws);
    let mut ready: BTreeSet<DocumentId> = pending
        .iter()
        .filter_map(|(&id, &count)| (count == 0).then_some(id))
        .collect();
    let mut order = Vec::with_capacity(open.len());
    while let Some(id) = ready.pop_first() {
        order.push(id);
        release_close_sources(id, &sources_by_consumer, &mut pending, &mut ready);
    }
    if order.len() != open.len() {
        return Err(Error(format!(
            "documents.closeAll: cyclic reference graph among {open:?}, expected acyclic order"
        )));
    }
    Ok(order)
}

fn build_close_graph(open: &BTreeSet<DocumentId>, ws: &WorkspaceState) -> CloseGraph {
    let mut sources = BTreeMap::<DocumentId, BTreeSet<DocumentId>>::new();
    let mut readers = BTreeMap::<DocumentId, BTreeSet<DocumentId>>::new();
    for edge in ws.dependencies.edges() {
        let (src, dst) = (edge.source, edge.consumer);
        if open.contains(&src) && open.contains(&dst) {
            sources.entry(dst).or_default().insert(src);
            readers.entry(src).or_default().insert(dst);
        }
    }
    let pending = open
        .iter()
        .map(|&id| (id, readers.get(&id).map_or(0, BTreeSet::len)))
        .collect();
    (sources, pending)
}

fn release_close_sources(
    consumer: DocumentId,
    sources_by_consumer: &BTreeMap<DocumentId, BTreeSet<DocumentId>>,
    pending: &mut BTreeMap<DocumentId, usize>,
    ready: &mut BTreeSet<DocumentId>,
) {
    let Some(sources) = sources_by_consumer.get(&consumer) else {
        return;
    };
    for &source in sources {
        let Some(count) = pending.get_mut(&source) else {
            continue;
        };
        *count = count.saturating_sub(1);
        if *count == 0 {
            ready.insert(source);
        }
    }
}

fn doc_list(ws: &WorkspaceState) -> Result<Vec<u8>, Error> {
    let docs: Vec<DocumentInfo> = ws
        .documents()
        .keys()
        .filter_map(|&id| document_info(ws, id).ok())
        .collect();
    encode_wire_reply(&ListDocumentsResult {
        documents: Some(docs),
    })
}

fn doc_activate(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: ActivateDocumentArgs = decode_wire_arguments(METHOD_DOCUMENTS_ACTIVATE, request)?;
    let id = DocumentId::new(args.id).map_err(|e| Error(e.to_string()))?;
    ws.set_active_document(id)
        .map_err(|e| Error(e.to_string()))?;
    ok_reply()
}

fn doc_requires_update(ws: &WorkspaceState) -> Result<Vec<u8>, Error> {
    let doc = ws
        .active_document()
        .ok_or_else(|| Error("documents.requiresUpdate: no active document".into()))?;
    encode_wire_reply(&RequiresUpdateResult {
        requires_update: doc.requires_update(),
    })
}

fn doc_update(ws: &mut WorkspaceState, request: &[u8], rebuild: bool) -> Result<Vec<u8>, Error> {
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

fn evaluate_active_document(
    ws: &mut WorkspaceState,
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

fn evaluate_part_update(
    ws: &mut WorkspaceState,
    id: DocumentId,
) -> Result<Vec<FeatureError>, Error> {
    let _ = ws.sync_part_cut_edges(id);
    let evaluated = ws.evaluate_part(id).map_err(|e| Error(e.to_string()))?;
    let Some(part) = ws.document(id).and_then(OpenDocument::as_part) else {
        return Ok(Vec::new());
    };
    Ok(collect_feature_errors(part.document(), &evaluated))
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

fn feature_error_from_record<E: std::fmt::Display>(
    doc: &oblikovati_part::PartDocument,
    rec: &oblikovati_part::FeatureHealthRecord<E>,
) -> Option<FeatureError> {
    let message = match &rec.status {
        FeatureEvaluationStatus::Failed(err) => err.to_string(),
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

pub(super) fn active_id(ws: &WorkspaceState) -> Result<DocumentId, Error> {
    ws.active_document_id()
        .ok_or_else(|| Error("no active document".into()))
}

pub(super) fn resolve_doc_id(ws: &WorkspaceState, raw: u64) -> Result<DocumentId, Error> {
    if raw == 0 {
        return active_id(ws);
    }
    DocumentId::new(raw).map_err(|e| Error(e.to_string()))
}

pub(super) fn document_info(ws: &WorkspaceState, id: DocumentId) -> Result<DocumentInfo, Error> {
    let doc = ws
        .document(id)
        .ok_or_else(|| Error(format!("document {}: not found", id.raw())))?;
    Ok(DocumentInfo {
        id: id.raw(),
        name: doc.display_name().to_owned(),
        type_: doc_kind_label(doc.kind()).to_owned(),
        sub_type: doc.metadata().sub_type.clone(),
        dirty: doc.is_dirty(),
        visible: !ws.is_background(id),
        active: ws.active_document_id() == Some(id),
        express: ws.is_express_document(id),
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
