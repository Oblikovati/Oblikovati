// SPDX-License-Identifier: GPL-2.0-only
//! `assembly.mirrorIntoPart`: a new part with the opposite hand for each mirrored component (#4428).

use super::{assembly_drawing::active_assembly_id, decode_wire_arguments, derived_parts};
use crate::{
    session::OpenDocument, workspace::Workspace,
    workspace_assembly_resolve::resolve_open_component_id,
};
use oblikovati_api::{Error, wire::*};
use oblikovati_assembly::AssemblyCommandSlice;
use oblikovati_foundation::{DocumentId, DocumentKind, GuidSource};
use oblikovati_storage::DocumentFiles;
use serde_json::{Value, json};
use std::collections::BTreeMap;

const METHOD: &str = METHOD_ASSEMBLY_MIRROR_INTO_PART;

/// The new parts, by the document that each one mirrors.
type Mirrors = BTreeMap<DocumentId, DocumentId>;

pub(super) fn dispatch<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    guids: &mut dyn GuidSource,
    version: &str,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    let assembly = active_assembly_id(&ws.state)?;
    let args: MirrorIntoPartArgs = decode_wire_arguments(METHOD, request)?;
    let sources = source_parts(ws, assembly, args.sources.as_deref().unwrap_or_default())?;
    let mut mirrors = Mirrors::new();
    let placed = build_mirrors(ws, guids, version, &sources, &mut mirrors)
        .and_then(|()| ws.state.set_active_document(assembly).map_err(refused))
        .and_then(|()| place_mirrors(ws, assembly, &args, &sources, &mirrors));
    if placed.is_err() {
        take_back(ws, assembly, &mirrors)?;
    }
    placed
}

fn build_mirrors<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    guids: &mut dyn GuidSource,
    version: &str,
    sources: &BTreeMap<u64, (DocumentId, String)>,
    mirrors: &mut Mirrors,
) -> Result<(), Error> {
    for (part, path) in sources.values() {
        if mirrors.contains_key(part) {
            continue;
        }
        let name = mirror_name(ws, *part);
        let id = ws
            .create_document(DocumentKind::Part, name, version, guids)
            .map_err(refused)?;
        let _ = mirrors.insert(*part, id);
        derive_mirror(ws, path)?;
    }
    Ok(())
}

/// The saved part of each source occurrence. A new part can read only a file.
fn source_parts<F: DocumentFiles>(
    ws: &Workspace<F>,
    assembly: DocumentId,
    occurrences: &[u64],
) -> Result<BTreeMap<u64, (DocumentId, String)>, Error> {
    if occurrences.is_empty() {
        return Err(Error(format!(
            "{METHOD}: no sources, expected one or more occurrences"
        )));
    }
    let found = occurrences.iter().map(|&occurrence| {
        let part = source_part(ws, assembly, occurrence)?;
        Ok((occurrence, part))
    });
    found.collect()
}

pub(crate) fn source_part<F: DocumentFiles>(
    ws: &Workspace<F>,
    assembly: DocumentId,
    occurrence: u64,
) -> Result<(DocumentId, String), Error> {
    let refusal = |cause: &str| Error(format!("{METHOD}: occurrence {occurrence}: {cause}"));
    let source = occurrence_source_id(ws, assembly, occurrence, &refusal)?;
    let part = ws
        .state
        .document(source)
        .filter(|doc| doc.kind() == DocumentKind::Part)
        .ok_or_else(|| refusal("is a subassembly, expected a part"))?;
    let path = part.path().ok_or_else(|| {
        refusal("its part has no file, expected a saved part because the new part reads the file")
    })?;
    Ok((source, path.to_string_lossy().into_owned()))
}

fn occurrence_source_id<F: DocumentFiles>(
    ws: &Workspace<F>,
    assembly: DocumentId,
    occurrence: u64,
    refusal: &dyn Fn(&str) -> Error,
) -> Result<DocumentId, Error> {
    let session = ws
        .state
        .document(assembly)
        .and_then(OpenDocument::as_assembly)
        .ok_or_else(|| refusal("expected an open assembly"))?;
    let mut rows = session.document().occurrences().iter();
    let row = rows
        .find(|row| row.session_id == occurrence)
        .ok_or_else(|| refusal("not in the assembly, expected a placed component"))?;
    ws.state
        .dependencies
        .source_of(assembly, &row.component)
        .ok_or_else(|| refusal("expected a component with an open document"))
}

fn mirror_name<F: DocumentFiles>(ws: &Workspace<F>, part: DocumentId) -> String {
    let document = ws.state.document(part);
    let name = document.map_or("Part", |document| document.display_name());
    format!("{}_MIR", name.trim_end_matches(".opd"))
}

/// Give the active part, which is new, the mirror of `path` in the YZ plane.
pub(crate) fn derive_mirror<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    path: &str,
) -> Result<(), Error> {
    let args = json!({"sourcePath": path, "mirror": true, "mirrorPlane": "YZ"});
    let feature = json!({"kind": "derive", "args": args}).to_string();
    let reply = derived_parts::try_dispatch(ws, METHOD_FEATURES_ADD, feature.as_bytes());
    let reply =
        reply.ok_or_else(|| Error(format!("{METHOD}: {path:?}: expected a part file")))??;
    let reply: Value = serde_json::from_slice(&reply).map_err(refused)?;
    if reply["healthy"] == true {
        return Ok(());
    }
    Err(Error(format!(
        "{METHOD}: {path:?} has no mirror image: {reply}"
    )))
}

fn place_mirrors<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    assembly: DocumentId,
    args: &MirrorIntoPartArgs,
    sources: &BTreeMap<u64, (DocumentId, String)>,
    mirrors: &Mirrors,
) -> Result<Vec<u8>, Error> {
    let mut placements = Vec::with_capacity(sources.len());
    for occurrence in args.sources.iter().flatten() {
        let mirror = mirrors[&sources[occurrence].0];
        let component = resolve_open_component_id(ws, assembly, mirror.raw(), METHOD);
        placements.push((*occurrence, component.map_err(refused)?.reference));
    }
    let plane = [args.origin, args.normal];
    let edited = ws.state.edit_assembly(assembly, METHOD, |doc| {
        AssemblyCommandSlice::place_opposite_hands(doc, &placements, plane)
    });
    let (reply, _) = edited.map_err(refused)?;
    Ok(reply.into_bytes())
}

/// A refused request leaves no part behind.
fn take_back<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    assembly: DocumentId,
    mirrors: &Mirrors,
) -> Result<(), Error> {
    for mirror in mirrors.values() {
        let _ = ws.state.close_document(*mirror, true).map_err(refused)?;
    }
    ws.state.set_active_document(assembly).map_err(refused)
}

fn refused(cause: impl std::fmt::Display) -> Error {
    Error(format!("{METHOD}: {cause}"))
}
