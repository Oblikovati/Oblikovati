// SPDX-License-Identifier: GPL-2.0-only
//! `assembly.occurrences` with the components of each subassembly under its row (#4428).

use crate::{session::OpenDocument, workspace_state::WorkspaceState};
use oblikovati_api::{
    Error,
    wire::{METHOD_ASSEMBLY_OCCURRENCES, OccurrenceInfo, OccurrencesResult},
};
use oblikovati_assembly::{AssemblyCommandSlice, AssemblyDocument, AssemblySources};
use oblikovati_foundation::DocumentId;

/// The tree of components. The workspace refuses a cycle when it places a component; the list of
/// owners also ends a cycle that a file from another program has.
pub(super) fn occurrences(ws: &WorkspaceState, assembly: DocumentId) -> Result<Vec<u8>, Error> {
    let rows = level(ws, assembly, &mut Vec::new())?;
    let tree = OccurrencesResult {
        occurrences: Some(rows),
    };
    serde_json::to_vec(&tree).map_err(|cause| Error(cause.to_string()))
}

fn level(
    ws: &WorkspaceState,
    assembly: DocumentId,
    owners: &mut Vec<DocumentId>,
) -> Result<Vec<OccurrenceInfo>, Error> {
    let Some(document) = open_assembly(ws, assembly) else {
        return Ok(Vec::new());
    };
    let mut rows = own_rows(document)?;
    owners.push(assembly);
    for (row, placed) in rows.iter_mut().zip(document.occurrences()) {
        attach_children(ws, assembly, &placed.component, row, owners)?;
    }
    let _ = owners.pop();
    Ok(rows)
}

fn attach_children(
    ws: &WorkspaceState,
    assembly: DocumentId,
    component: &str,
    row: &mut OccurrenceInfo,
    owners: &mut Vec<DocumentId>,
) -> Result<(), Error> {
    let source = ws
        .dependencies
        .source_of(assembly, component)
        .filter(|source| !owners.contains(source));
    if let Some(source) = source {
        let children = level(ws, source, owners)?;
        row.children = (!children.is_empty()).then_some(children);
    }
    Ok(())
}

fn open_assembly(ws: &WorkspaceState, id: DocumentId) -> Option<&AssemblyDocument> {
    let session = ws.document(id).and_then(OpenDocument::as_assembly)?;
    Some(session.document())
}

fn own_rows(document: &AssemblyDocument) -> Result<Vec<OccurrenceInfo>, Error> {
    let sources = AssemblySources::default();
    let send = AssemblyCommandSlice::dispatch_query_with_sources;
    let reply = send(document, &sources, METHOD_ASSEMBLY_OCCURRENCES, "{}");
    let reply = reply.map_err(|cause| Error(cause.to_string()))?;
    let listed: OccurrencesResult =
        serde_json::from_str(&reply).map_err(|cause| Error(cause.to_string()))?;
    Ok(listed.occurrences.unwrap_or_default())
}
