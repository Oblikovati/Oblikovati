// SPDX-License-Identifier: GPL-2.0-only
//! Component document resolution, validation, loading, and eager evaluation for Assembly commits.

use crate::{types::WorkspaceError, workspace::Workspace};
use oblikovati_command_core::PanelValue;
use oblikovati_foundation::{DocumentId, DocumentKind};
use oblikovati_storage::DocumentFiles;
use std::{
    collections::{BTreeMap, BTreeSet},
    path::{Path, PathBuf},
};

pub(super) struct ResolvedComponent {
    pub(super) reference: String,
    pub(super) display_name: String,
}

pub(super) fn resolve_component_document<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    active_asm: DocumentId,
    values: &BTreeMap<String, PanelValue>,
    keys: &[&str],
    context: &str,
) -> Result<ResolvedComponent, WorkspaceError> {
    let raw = first_raw_string(values, keys);
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(expected_doc_or_path(context, &raw));
    }
    if let Some(parsed) = try_parse_doc_id(trimmed, context, &raw) {
        return resolve_open_id(ws, active_asm, parsed?, trimmed, context);
    }
    open_or_reuse_component_path(ws, active_asm, trimmed, context)
}

fn resolve_open_id<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    active_asm: DocumentId,
    raw_id: u64,
    raw: &str,
    context: &str,
) -> Result<ResolvedComponent, WorkspaceError> {
    let comp_id = DocumentId::new(raw_id)?;
    validate_component_doc(ws, active_asm, comp_id, raw, context)?;
    ensure_component_ready(ws, comp_id, context, &mut BTreeSet::from([active_asm]))?;
    Ok(build_resolved_component(ws, comp_id))
}

fn open_or_reuse_component_path<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    active_asm: DocumentId,
    raw_path: &str,
    context: &str,
) -> Result<ResolvedComponent, WorkspaceError> {
    let (comp_id, fresh) = acquire_component_doc(ws, active_asm, raw_path, context)?;
    if let Err(err) = validate_component_doc(ws, active_asm, comp_id, raw_path, context) {
        cleanup_rejected_open(ws, comp_id, active_asm, fresh)?;
        return Err(err);
    }
    ensure_component_ready(ws, comp_id, context, &mut BTreeSet::from([active_asm]))?;
    Ok(build_resolved_component(ws, comp_id))
}

fn acquire_component_doc<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    active_asm: DocumentId,
    raw_path: &str,
    context: &str,
) -> Result<(DocumentId, bool), WorkspaceError> {
    let candidates = component_candidates(ws, active_asm, raw_path);
    if let Some(id) = find_open_doc_by_candidates(ws, &candidates) {
        return Ok((id, false));
    }
    let id = open_first_candidate(ws, active_asm, &candidates, raw_path, context)?;
    Ok((id, true))
}

fn component_candidates<F: DocumentFiles>(
    ws: &Workspace<F>,
    referrer: DocumentId,
    raw_path: &str,
) -> Vec<PathBuf> {
    let dir = ws
        .document(referrer)
        .and_then(|d| d.path())
        .and_then(Path::parent)
        .map(Path::to_path_buf);
    ws.state
        .project
        .resolve_reference(raw_path, dir.as_deref())
        .candidates
}

fn open_first_candidate<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    active_asm: DocumentId,
    candidates: &[PathBuf],
    raw_path: &str,
    context: &str,
) -> Result<DocumentId, WorkspaceError> {
    let mut last_err = None;
    for cand in candidates {
        match ws.open_document_with_session_guids(cand, env!("CARGO_PKG_VERSION")) {
            Ok(id) => {
                ws.set_active_document(active_asm)?;
                return Ok(id);
            }
            Err(err) => last_err = Some(err),
        }
    }
    Err(open_candidate_err(context, raw_path, last_err))
}

fn open_candidate_err(
    context: &str,
    raw_path: &str,
    last_err: Option<WorkspaceError>,
) -> WorkspaceError {
    let detail = last_err.map_or_else(|| "file not found".into(), |e| e.to_string());
    WorkspaceError::Invalid(format!(
        "{context}: failed to open component path {raw_path:?} (expected numeric id > 0 or readable .opd/.oad path): {detail}"
    ))
}

fn cleanup_rejected_open<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    opened: DocumentId,
    active_asm: DocumentId,
    freshly_opened: bool,
) -> Result<(), WorkspaceError> {
    if freshly_opened {
        let _ = ws.close_document(opened, true)?;
        ws.set_active_document(active_asm)?;
    }
    Ok(())
}

fn validate_component_doc<F: DocumentFiles>(
    ws: &Workspace<F>,
    active_asm: DocumentId,
    comp_id: DocumentId,
    raw: &str,
    context: &str,
) -> Result<(), WorkspaceError> {
    let cyclic = comp_id == active_asm
        || ws
            .dependencies()
            .transitive_consumers(active_asm)
            .contains(&comp_id);
    if cyclic {
        return Err(WorkspaceError::Invalid(format!(
            "{context}: component {raw:?} would create a cyclic assembly reference"
        )));
    }
    validate_component_kind(ws, comp_id, raw, context)
}

fn validate_component_kind<F: DocumentFiles>(
    ws: &Workspace<F>,
    comp_id: DocumentId,
    raw: &str,
    context: &str,
) -> Result<(), WorkspaceError> {
    let doc = ws.document(comp_id).ok_or_else(|| {
        WorkspaceError::Invalid(format!(
            "{context}: component {raw:?} is not open, expected open Part (.opd) or Assembly (.oad)"
        ))
    })?;
    if !matches!(doc.kind(), DocumentKind::Part | DocumentKind::Assembly) {
        return Err(WorkspaceError::Invalid(format!(
            "{context}: component {raw:?} has kind {:?}, expected Part (.opd) or Assembly (.oad)",
            doc.kind()
        )));
    }
    Ok(())
}

fn ensure_component_ready<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    comp_id: DocumentId,
    context: &str,
    visited: &mut BTreeSet<DocumentId>,
) -> Result<(), WorkspaceError> {
    if !visited.insert(comp_id) {
        return Ok(());
    }
    if ws
        .document(comp_id)
        .is_some_and(|d| d.kind() == DocumentKind::Assembly)
    {
        load_missing_sub_components(ws, comp_id, context, visited)?;
    }
    ws.state.ensure_component_evaluated(comp_id)
}

fn load_missing_sub_components<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    asm_id: DocumentId,
    context: &str,
    visited: &mut BTreeSet<DocumentId>,
) -> Result<(), WorkspaceError> {
    let refs = assembly_component_refs(ws, asm_id);
    for comp_ref in refs {
        load_one_sub_component(ws, asm_id, &comp_ref, context, visited)?;
    }
    ws.state.relink_document_references(asm_id);
    Ok(())
}

fn load_one_sub_component<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    asm_id: DocumentId,
    comp_ref: &str,
    context: &str,
    visited: &mut BTreeSet<DocumentId>,
) -> Result<(), WorkspaceError> {
    let dir = ws
        .document(asm_id)
        .and_then(|d| d.path())
        .and_then(Path::parent)
        .map(Path::to_path_buf);
    if let Some(id) = ws.state.find_open_by_reference(comp_ref, dir.as_deref()) {
        return ensure_component_ready(ws, id, context, visited);
    }
    let candidates = component_candidates(ws, asm_id, comp_ref);
    let active = ws.active_document_id().unwrap_or(asm_id);
    let opened = open_first_candidate(ws, active, &candidates, comp_ref, context)?;
    ensure_component_ready(ws, opened, context, visited)
}

fn assembly_component_refs<F: DocumentFiles>(ws: &Workspace<F>, asm_id: DocumentId) -> Vec<String> {
    ws.document(asm_id)
        .and_then(|d| d.as_assembly())
        .map(|s| {
            s.document()
                .occurrences()
                .iter()
                .filter(|o| !o.component.trim().is_empty())
                .map(|o| o.component.clone())
                .collect()
        })
        .unwrap_or_default()
}

fn build_resolved_component<F: DocumentFiles>(
    ws: &Workspace<F>,
    comp_id: DocumentId,
) -> ResolvedComponent {
    let doc = ws.document(comp_id);
    let reference = doc
        .and_then(|d| d.path())
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_else(|| format!("doc:{}", comp_id.raw()));
    let display_name = doc
        .map(|d| d.display_name().to_owned())
        .filter(|n| !n.is_empty())
        .unwrap_or_else(|| format!("Component:{}", comp_id.raw()));
    ResolvedComponent {
        reference,
        display_name,
    }
}

fn find_open_doc_by_candidates<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    candidates: &[PathBuf],
) -> Option<DocumentId> {
    candidates
        .iter()
        .find_map(|cand| find_open_doc_by_path(ws, cand))
}

fn find_open_doc_by_path<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    path: &Path,
) -> Option<DocumentId> {
    let canonical = ws.files.canonical_path(path).ok();
    ws.documents().iter().find_map(|(&id, doc)| {
        let open_path = doc.path()?;
        let matches = open_path == path || canonical.as_deref() == Some(open_path);
        matches.then_some(id)
    })
}

fn first_raw_string(values: &BTreeMap<String, PanelValue>, keys: &[&str]) -> String {
    keys.iter()
        .find_map(|k| raw_id_string(values.get(*k)))
        .unwrap_or_default()
}

pub(super) fn raw_id_string(val: Option<&PanelValue>) -> Option<String> {
    match val? {
        PanelValue::Text(s) | PanelValue::Expression(s) | PanelValue::Choice(s) => Some(s.clone()),
        PanelValue::Selection(items) => items.first().cloned(),
        PanelValue::Toggle(_) | PanelValue::Quantity(_) => None,
    }
}

fn expected_doc_or_path(context: &str, raw: &str) -> WorkspaceError {
    WorkspaceError::Invalid(format!(
        "{context}: expected numeric document id (> 0) or component file path, got {raw:?}"
    ))
}

fn try_parse_doc_id(
    trimmed: &str,
    context: &str,
    raw: &str,
) -> Option<Result<u64, WorkspaceError>> {
    let token = trimmed
        .trim_start_matches("doc:")
        .trim_start_matches("occ:");
    let id = token.parse::<u64>().ok()?;
    if id > 0 {
        return Some(Ok(id));
    }
    Some(Err(expected_doc_or_path(context, raw)))
}
