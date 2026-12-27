// SPDX-License-Identifier: GPL-2.0-only
//! Component document resolution, validation, loading, and eager evaluation for Assembly commits.

use crate::{types::WorkspaceError, workspace::Workspace};
use oblikovati_assembly::AssemblyDocument;
use oblikovati_command_core::PanelValue;
use oblikovati_foundation::{DocumentId, DocumentKind};
use oblikovati_storage::DocumentFiles;
use std::{
    collections::{BTreeMap, BTreeSet},
    path::{Path, PathBuf},
};

pub(crate) struct ResolvedComponent {
    pub(crate) id: DocumentId,
    pub(crate) reference: String,
    pub(crate) display_name: String,
}

struct ReadyWalk<'a> {
    active_asm: DocumentId,
    context: &'a str,
    visiting: BTreeSet<DocumentId>,
    visited: BTreeSet<DocumentId>,
    opened: Vec<DocumentId>,
}

impl<'a> ReadyWalk<'a> {
    fn new<F: DocumentFiles>(ws: &Workspace<F>, active_asm: DocumentId, context: &'a str) -> Self {
        let mut visiting = BTreeSet::from([active_asm]);
        visiting.extend(ws.dependencies().transitive_consumers(active_asm));
        Self {
            active_asm,
            context,
            visiting,
            visited: BTreeSet::new(),
            opened: Vec::new(),
        }
    }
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
        return resolve_open_component_id(ws, active_asm, parsed?, context);
    }
    open_or_reuse_component_path(ws, active_asm, trimmed, context)
}

pub(crate) fn resolve_open_component_id<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    active_asm: DocumentId,
    raw_id: u64,
    context: &str,
) -> Result<ResolvedComponent, WorkspaceError> {
    let raw = raw_id.to_string();
    let comp_id = DocumentId::new(raw_id).map_err(|_| expected_doc_or_path(context, &raw))?;
    let mut walk = ReadyWalk::new(ws, active_asm, context);
    finalize_component(ws, &mut walk, comp_id, &raw)
}

/// The checked document of a component file; see `Workspace::open_component_file`.
pub(crate) fn open_component_path<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    active_asm: DocumentId,
    raw_path: &str,
    context: &str,
) -> Result<DocumentId, WorkspaceError> {
    open_or_reuse_component_path(ws, active_asm, raw_path, context).map(|found| found.id)
}

fn open_or_reuse_component_path<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    active_asm: DocumentId,
    raw_path: &str,
    context: &str,
) -> Result<ResolvedComponent, WorkspaceError> {
    let mut walk = ReadyWalk::new(ws, active_asm, context);
    let comp_id = acquire_component_doc(ws, &mut walk, active_asm, raw_path)?;
    finalize_component(ws, &mut walk, comp_id, raw_path)
}

fn finalize_component<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    walk: &mut ReadyWalk<'_>,
    comp_id: DocumentId,
    raw: &str,
) -> Result<ResolvedComponent, WorkspaceError> {
    if let Err(err) = ensure_component_ready(ws, walk, comp_id, raw) {
        rollback_opened(ws, walk)?;
        return Err(err);
    }
    Ok(build_resolved_component(ws, comp_id))
}

fn acquire_component_doc<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    walk: &mut ReadyWalk<'_>,
    referrer: DocumentId,
    raw_path: &str,
) -> Result<DocumentId, WorkspaceError> {
    let dir = parent_dir(ws, referrer);
    if let Some(id) = ws.state.find_open_by_reference(raw_path, dir.as_deref()) {
        return Ok(id);
    }
    let candidates = component_candidates(ws, dir.as_deref(), raw_path);
    if let Some(id) = find_open_canonical(ws, &candidates) {
        return Ok(id);
    }
    let id = open_first_candidate(ws, walk.active_asm, &candidates, raw_path, walk.context)?;
    walk.opened.push(id);
    Ok(id)
}

fn parent_dir<F: DocumentFiles>(ws: &Workspace<F>, doc_id: DocumentId) -> Option<PathBuf> {
    ws.document(doc_id)
        .and_then(|d| d.path())
        .and_then(Path::parent)
        .map(Path::to_path_buf)
}

fn component_candidates<F: DocumentFiles>(
    ws: &Workspace<F>,
    dir: Option<&Path>,
    raw_path: &str,
) -> Vec<PathBuf> {
    ws.state.project.resolve_reference(raw_path, dir).candidates
}

fn find_open_canonical<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    candidates: &[PathBuf],
) -> Option<DocumentId> {
    candidates.iter().find_map(|cand| {
        let canonical = ws.files.canonical_path(cand).ok()?;
        ws.state.find_open_by_path(&canonical)
    })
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
        let res = ws.open_document_with_session_guids(cand, env!("CARGO_PKG_VERSION"));
        if let Ok(id) = res {
            ws.state.send_to_background(id, active_asm)?;
            return Ok(id);
        }
        last_err = res.err();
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

fn rollback_opened<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    walk: &ReadyWalk<'_>,
) -> Result<(), WorkspaceError> {
    for &id in walk.opened.iter().rev() {
        ws.close_document(id, true)?;
    }
    if !walk.opened.is_empty() {
        ws.set_active_document(walk.active_asm)?;
    }
    Ok(())
}

fn cyclic_reference_err(context: &str, raw: &str) -> WorkspaceError {
    WorkspaceError::Invalid(format!(
        "{context}: component {raw:?} would create a cyclic assembly reference"
    ))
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
        return Err(cyclic_reference_err(context, raw));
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

fn is_open_assembly<F: DocumentFiles>(ws: &Workspace<F>, doc_id: DocumentId) -> bool {
    ws.document(doc_id)
        .is_some_and(|d| d.kind() == DocumentKind::Assembly)
}

fn ensure_component_ready<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    walk: &mut ReadyWalk<'_>,
    comp_id: DocumentId,
    raw: &str,
) -> Result<(), WorkspaceError> {
    if walk.visiting.contains(&comp_id) {
        return Err(cyclic_reference_err(walk.context, raw));
    }
    if walk.visited.contains(&comp_id) {
        return Ok(());
    }
    validate_component_doc(ws, walk.active_asm, comp_id, raw, walk.context)?;
    walk.visiting.insert(comp_id);
    if is_open_assembly(ws, comp_id) {
        load_missing_sub_components(ws, walk, comp_id)?;
    }
    walk.visiting.remove(&comp_id);
    walk.visited.insert(comp_id);
    ws.state.ensure_component_evaluated(comp_id)
}

pub(crate) fn assembly_component_refs(
    doc: &AssemblyDocument,
    include_suppressed: bool,
) -> Vec<String> {
    doc.occurrences()
        .iter()
        .filter(|o| {
            !o.virtual_ && !o.component.trim().is_empty() && (include_suppressed || !o.suppressed)
        })
        .map(|o| o.component.clone())
        .collect()
}

fn load_missing_sub_components<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    walk: &mut ReadyWalk<'_>,
    asm_id: DocumentId,
) -> Result<(), WorkspaceError> {
    let refs = ws
        .document(asm_id)
        .and_then(|d| d.as_assembly())
        .map(|s| assembly_component_refs(s.document(), true))
        .unwrap_or_default();
    for comp_ref in refs {
        load_one_sub_component(ws, walk, asm_id, &comp_ref)?;
    }
    ws.state.relink_document_references(asm_id);
    Ok(())
}

fn load_one_sub_component<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    walk: &mut ReadyWalk<'_>,
    asm_id: DocumentId,
    comp_ref: &str,
) -> Result<(), WorkspaceError> {
    let comp_id = acquire_component_doc(ws, walk, asm_id, comp_ref)?;
    ensure_component_ready(ws, walk, comp_id, comp_ref)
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
        id: comp_id,
        reference,
        display_name,
    }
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
