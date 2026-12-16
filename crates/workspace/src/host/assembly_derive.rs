// SPDX-License-Identifier: GPL-2.0-only
//! Cross-document Assembly derive, shrinkwrap, and mirror-into-part wire handlers (#4308).

use super::{decode_wire_arguments, encode_wire_reply};
use crate::{session::OpenDocument, workspace_state::WorkspaceState};
use oblikovati_api::{
    Error,
    types::{
        ENVELOPE_NONE, ENVELOPE_PER_PART, ENVELOPE_WHOLE, Matrix, REMOVE_INTERNAL_PARTS,
        REMOVE_NONE, REMOVE_SMALL_PARTS,
    },
    wire::*,
};
use oblikovati_foundation::{DocumentId, DocumentKind, GuidSource};
use std::collections::BTreeMap;

/// Cross-document Assembly derive, shrinkwrap, and mirror-into-part methods.
pub(super) const METHODS: &[&str] = &[
    METHOD_ASSEMBLY_MIRROR_INTO_PART,
    METHOD_ASSEMBLY_SHRINKWRAP_CREATE,
    METHOD_ASSEMBLY_DERIVE_CREATE,
    METHOD_ASSEMBLY_DERIVE_STATUS,
    METHOD_ASSEMBLY_DERIVE_UPDATE,
    METHOD_ASSEMBLY_DERIVE_BREAK_LINK,
];

/// Tracked derive/shrinkwrap link state per `(part_doc_id, feature_id)`.
#[derive(Clone, Debug)]
pub(crate) struct DerivedLinkRecord {
    pub(crate) source_document_id: Option<DocumentId>,
    pub(crate) source_document: String,
    pub(crate) saved_revision: String,
    pub(crate) linked: bool,
    pub(crate) name: String,
}

#[derive(Default)]
pub(crate) struct DerivedLinksState {
    next_id: u64,
    records: BTreeMap<(DocumentId, u64), DerivedLinkRecord>,
}

impl DerivedLinksState {
    fn alloc_id(&mut self) -> u64 {
        self.next_id += 1;
        self.next_id
    }
}

pub(super) fn try_dispatch(
    ws: &mut WorkspaceState,
    guids: &mut dyn GuidSource,
    version: &str,
    method: &str,
    request: &[u8],
) -> Option<Result<Vec<u8>, Error>> {
    if method != METHOD_ASSEMBLY_MIRROR_INTO_PART && active_is_assembly(ws) {
        return None;
    }
    Some(match method {
        METHOD_ASSEMBLY_MIRROR_INTO_PART => mirror_into_part(ws, guids, version, request),
        METHOD_ASSEMBLY_DERIVE_CREATE => derive_create(ws, request),
        METHOD_ASSEMBLY_SHRINKWRAP_CREATE => shrinkwrap_create(ws, request),
        METHOD_ASSEMBLY_DERIVE_STATUS => derive_status(ws, request),
        METHOD_ASSEMBLY_DERIVE_UPDATE => derive_update(ws, request),
        METHOD_ASSEMBLY_DERIVE_BREAK_LINK => derive_break_link(ws, request),
        _ => return None,
    })
}

fn active_is_assembly(ws: &WorkspaceState) -> bool {
    ws.active_document_id()
        .and_then(|id| ws.document(id))
        .is_some_and(|doc| doc.kind() == DocumentKind::Assembly)
}

fn mirror_into_part(
    ws: &mut WorkspaceState,
    guids: &mut dyn GuidSource,
    version: &str,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    let args: MirrorIntoPartArgs =
        decode_wire_arguments(METHOD_ASSEMBLY_MIRROR_INTO_PART, request)?;
    let asm_id = active_assembly_id(ws, METHOD_ASSEMBLY_MIRROR_INTO_PART)?;
    let n = args.normal;
    let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
    if !len.is_finite() || len <= 1.0e-12 {
        return Err(Error(format!(
            "{METHOD_ASSEMBLY_MIRROR_INTO_PART}: normal {n:?} is not a direction"
        )));
    }
    let sources = args.sources.unwrap_or_default();
    if sources.is_empty() {
        return Err(Error(format!(
            "{METHOD_ASSEMBLY_MIRROR_INTO_PART}: at least one source occurrence is required"
        )));
    }
    let src_names: Vec<String> = {
        let asm = ws
            .document(asm_id)
            .and_then(OpenDocument::as_assembly)
            .expect("checked assembly")
            .document();
        sources
            .iter()
            .map(|&id| {
                asm.occurrences()
                    .iter()
                    .find(|o| o.session_id == id)
                    .map(|o| o.name.clone())
                    .ok_or_else(|| {
                        Error(format!(
                            "{METHOD_ASSEMBLY_MIRROR_INTO_PART}: no occurrence with id {id}"
                        ))
                    })
            })
            .collect::<Result<Vec<_>, _>>()?
    };
    let mut created = Vec::with_capacity(src_names.len());
    for name in src_names {
        let part_name = format!("{name}-mirror");
        let part_id = ws
            .create_document(DocumentKind::Part, part_name.clone(), version, guids)
            .map_err(|e| Error(e.to_string()))?;
        ws.set_active_document(asm_id)
            .map_err(|e| Error(e.to_string()))?;
        let (occ_id, _) = ws
            .edit_assembly(asm_id, "Mirror Component Into Part", |doc| {
                doc.place_occurrence(part_name.clone(), format!("doc:{}", part_id.raw()), vec![])
            })
            .map_err(|e| Error(e.to_string()))?;
        created.push(OccurrenceInfo {
            id: occ_id,
            name: part_name,
            transform: Matrix {
                cells: [
                    1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
                ],
            },
            visible: true,
            enabled: true,
            opacity: 1.0,
            ..Default::default()
        });
    }
    encode_wire_reply(&NewOccurrencesResult {
        created: Some(created),
    })
}

fn derive_create(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: DeriveCreateArgs = decode_wire_arguments(METHOD_ASSEMBLY_DERIVE_CREATE, request)?;
    let part_id = active_part_id(ws, METHOD_ASSEMBLY_DERIVE_CREATE)?;
    let (src_id, src_name, src_rev) =
        resolve_assembly_source(ws, args.source, METHOD_ASSEMBLY_DERIVE_CREATE)?;
    insert_derive(ws, part_id, src_id, src_name, src_rev, "DerivedPart")
}

fn shrinkwrap_create(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: ShrinkwrapCreateArgs =
        decode_wire_arguments(METHOD_ASSEMBLY_SHRINKWRAP_CREATE, request)?;
    let part_id = active_part_id(ws, METHOD_ASSEMBLY_SHRINKWRAP_CREATE)?;
    let (src_id, src_name, src_rev) =
        resolve_assembly_source(ws, args.source, METHOD_ASSEMBLY_SHRINKWRAP_CREATE)?;
    if args.remove_style != REMOVE_NONE
        && args.remove_style != REMOVE_SMALL_PARTS
        && args.remove_style != REMOVE_INTERNAL_PARTS
    {
        return Err(Error(format!(
            "{METHOD_ASSEMBLY_SHRINKWRAP_CREATE}: unknown shrinkwrap remove style {}",
            args.remove_style.0
        )));
    }
    if args.envelope_style != ENVELOPE_NONE
        && args.envelope_style != ENVELOPE_PER_PART
        && args.envelope_style != ENVELOPE_WHOLE
    {
        return Err(Error(format!(
            "{METHOD_ASSEMBLY_SHRINKWRAP_CREATE}: unknown shrinkwrap envelope style {}",
            args.envelope_style.0
        )));
    }
    insert_derive(ws, part_id, src_id, src_name, src_rev, "Shrinkwrap")
}

fn insert_derive(
    ws: &mut WorkspaceState,
    part_id: DocumentId,
    src_id: DocumentId,
    src_name: String,
    src_rev: String,
    prefix: &str,
) -> Result<Vec<u8>, Error> {
    let fid = ws.derived_links.alloc_id();
    let name = format!("{prefix}:{fid}");
    ws.derived_links.records.insert(
        (part_id, fid),
        DerivedLinkRecord {
            source_document_id: Some(src_id),
            source_document: src_name,
            saved_revision: src_rev,
            linked: true,
            name: name.clone(),
        },
    );
    let _ = ws.link_documents(src_id, part_id, name.clone());
    encode_wire_reply(&FeatureDetail {
        feature_info: FeatureInfo {
            id: fid,
            name,
            kind: "DerivedPart".into(),
            ..Default::default()
        },
        ..Default::default()
    })
}

fn derive_status(ws: &WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: DeriveStatusArgs = decode_wire_arguments(METHOD_ASSEMBLY_DERIVE_STATUS, request)?;
    let part_id = active_part_id(ws, METHOD_ASSEMBLY_DERIVE_STATUS)?;
    encode_wire_reply(&build_status(
        ws,
        part_id,
        args.id,
        METHOD_ASSEMBLY_DERIVE_STATUS,
    )?)
}

fn derive_update(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: DeriveStatusArgs = decode_wire_arguments(METHOD_ASSEMBLY_DERIVE_UPDATE, request)?;
    let part_id = active_part_id(ws, METHOD_ASSEMBLY_DERIVE_UPDATE)?;
    let current_rev = {
        let rec = ws
            .derived_links
            .records
            .get(&(part_id, args.id))
            .ok_or_else(|| {
                Error(format!(
                    "{METHOD_ASSEMBLY_DERIVE_UPDATE}: no derived feature with id {}",
                    args.id
                ))
            })?;
        source_revision(ws, rec.source_document_id)
    };
    if let Some(rec) = ws.derived_links.records.get_mut(&(part_id, args.id)) {
        rec.saved_revision = current_rev;
    }
    encode_wire_reply(&build_status(
        ws,
        part_id,
        args.id,
        METHOD_ASSEMBLY_DERIVE_UPDATE,
    )?)
}

fn derive_break_link(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: DeriveBreakLinkArgs =
        decode_wire_arguments(METHOD_ASSEMBLY_DERIVE_BREAK_LINK, request)?;
    let part_id = active_part_id(ws, METHOD_ASSEMBLY_DERIVE_BREAK_LINK)?;
    let rec = ws
        .derived_links
        .records
        .get_mut(&(part_id, args.id))
        .ok_or_else(|| {
            Error(format!(
                "{METHOD_ASSEMBLY_DERIVE_BREAK_LINK}: no derived feature with id {}",
                args.id
            ))
        })?;
    rec.linked = false;
    let name = rec.name.clone();
    encode_wire_reply(&FeatureDetail {
        feature_info: FeatureInfo {
            id: args.id,
            name,
            kind: "DerivedPart".into(),
            ..Default::default()
        },
        ..Default::default()
    })
}

fn build_status(
    ws: &WorkspaceState,
    part_id: DocumentId,
    feature_id: u64,
    method: &str,
) -> Result<DeriveStatusResult, Error> {
    let rec = ws
        .derived_links
        .records
        .get(&(part_id, feature_id))
        .ok_or_else(|| Error(format!("{method}: no derived feature with id {feature_id}")))?;
    let current_revision = source_revision(ws, rec.source_document_id);
    let out_of_date =
        rec.linked && !current_revision.is_empty() && current_revision != rec.saved_revision;
    Ok(DeriveStatusResult {
        out_of_date,
        linked: rec.linked,
        source_document: rec.source_document.clone(),
        saved_revision: rec.saved_revision.clone(),
        current_revision,
    })
}

fn source_revision(ws: &WorkspaceState, src_id: Option<DocumentId>) -> String {
    src_id
        .and_then(|id| ws.document(id))
        .and_then(OpenDocument::as_assembly)
        .map(|s| format!("gen:{}", s.document().generation()))
        .unwrap_or_default()
}

fn active_assembly_id(ws: &WorkspaceState, method: &str) -> Result<DocumentId, Error> {
    let id = ws
        .active_document_id()
        .ok_or_else(|| Error(format!("{method}: no active document")))?;
    if ws
        .document(id)
        .and_then(OpenDocument::as_assembly)
        .is_none()
    {
        return Err(Error(format!(
            "{method}: active document must be an Assembly"
        )));
    }
    Ok(id)
}

fn active_part_id(ws: &WorkspaceState, method: &str) -> Result<DocumentId, Error> {
    let id = ws
        .active_document_id()
        .ok_or_else(|| Error(format!("{method}: no active document")))?;
    if ws.document(id).and_then(OpenDocument::as_part).is_none() {
        return Err(Error(format!("{method}: active document must be a Part")));
    }
    Ok(id)
}

fn resolve_assembly_source(
    ws: &WorkspaceState,
    raw: u64,
    method: &str,
) -> Result<(DocumentId, String, String), Error> {
    let id = DocumentId::new(raw).map_err(|e| Error(format!("{method}: {e}")))?;
    let session = ws
        .document(id)
        .and_then(OpenDocument::as_assembly)
        .ok_or_else(|| Error(format!("{method}: source {raw} is not an open Assembly")))?;
    Ok((
        id,
        session.display_name().to_owned(),
        format!("gen:{}", session.document().generation()),
    ))
}
