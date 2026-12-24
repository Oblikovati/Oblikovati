// SPDX-License-Identifier: GPL-2.0-only
//! The sketch requests on an assembly (#4428). A sketch of an assembly is the same thing as a
//! sketch of a part, thus a part borrows the sketches and the parameters of the assembly, the
//! request runs on that part, and the assembly takes them back as one change.
//!
//! The part has no body and no work plane. A request that needs one is refused as in a part that
//! does not have it.

use super::{sketch, sketch_extra, sketch_regions, sketch3d};
use crate::{
    events::DomainEventBus,
    open_document::OpenDocument,
    propagation::WorkspaceDependencies,
    session::{DocumentSession, HistoryLabel},
    types::WorkspaceError,
    workspace_state::WorkspaceState,
};
use oblikovati_api::Error;
use oblikovati_assembly::AssemblyDocument;
use oblikovati_foundation::{Document, DocumentId, DomainError};
use oblikovati_part::PartDocument;
use std::collections::BTreeMap;

type Reply = Result<Vec<u8>, Error>;

/// One change of a sketch needs one step; the assembly has the history.
const UNDO_DEPTH: usize = 1;

/// `None` when the document in front is not an assembly, or when the method is not for a sketch.
pub(super) fn try_dispatch(ws: &mut WorkspaceState, method: &str, request: &[u8]) -> Option<Reply> {
    let front = ws.active_document_id()?;
    let assembly = ws.document(front)?.as_assembly()?;
    if !is_sketch_method(method) {
        return None;
    }
    let part = borrower(front, assembly).map_err(|cause| Error(cause.to_string()));
    Some(part.and_then(|part| run(ws, part, (method, request))))
}

fn is_sketch_method(method: &str) -> bool {
    [sketch::METHODS, sketch_regions::METHODS, sketch3d::METHODS]
        .iter()
        .any(|methods| methods.contains(&method))
        || oblikovati_sketch::SketchToolSlice::EXTRA_WIRE_METHODS.contains(&method)
}

/// The part that borrows the sketches. It has the identity of the assembly, thus the options and
/// the open sketch session of that document apply to the request.
fn borrower(
    id: DocumentId,
    assembly: &DocumentSession<AssemblyDocument>,
) -> Result<OpenDocument, DomainError> {
    let (sketches, parameters, last_id) = assembly.document().lend_sketches();
    let mut part = PartDocument::new(id, "Assembly Sketches");
    part.edit_spatial_sketches(|own, _, ids| {
        *own = sketches;
        ids.reserve_through(last_id);
        Ok(())
    })?;
    // This also solves the sketches for the present values of the parameters.
    part.replace_parameters(parameters)?;
    let identity = assembly.identity().clone();
    let session = DocumentSession::new(part, None, identity, UNDO_DEPTH, false);
    Ok(OpenDocument::Part(Box::new(session)))
}

fn run(ws: &mut WorkspaceState, part: OpenDocument, (method, request): (&str, &[u8])) -> Reply {
    let id = part.id();
    let mut aside = SetAside {
        documents: BTreeMap::from([(id, part)]),
        dependencies: WorkspaceDependencies::new(),
        events: DomainEventBus::new(),
    };
    aside.trade(ws);
    let reply = dispatch(ws, method, request);
    aside.trade(ws);
    let part = aside.documents.remove(&id);
    let part = part.as_ref().and_then(OpenDocument::as_part);
    let reply = reply?;
    if let Some((part, label)) = part.and_then(|part| Some((part, part.undo_labels().last()?))) {
        let given = give_back(ws, part.document(), label);
        given.map_err(|cause| Error(cause.to_string()))?;
    }
    Ok(reply)
}

/// The documents of the user are out of the workspace while the part is in it, thus nobody gets an
/// event about the part.
struct SetAside {
    documents: BTreeMap<DocumentId, OpenDocument>,
    dependencies: WorkspaceDependencies,
    events: DomainEventBus,
}

impl SetAside {
    fn trade(&mut self, ws: &mut WorkspaceState) {
        std::mem::swap(&mut self.documents, &mut ws.documents);
        std::mem::swap(&mut self.dependencies, &mut ws.dependencies);
        std::mem::swap(&mut self.events, &mut ws.events);
    }
}

fn give_back(
    ws: &mut WorkspaceState,
    part: &PartDocument,
    label: &HistoryLabel,
) -> Result<(), WorkspaceError> {
    let sketches = part.sketches().clone();
    let last_id = part.base().reservations().high_water();
    let returned = (sketches, part.parameters().clone(), last_id);
    let edited = ws.edit_assembly(part.base().id(), label.name.clone(), |doc| {
        doc.return_sketches(returned);
        Ok(())
    });
    edited.map(drop)
}

fn dispatch(ws: &mut WorkspaceState, method: &str, request: &[u8]) -> Reply {
    sketch::try_dispatch(ws, method, request)
        .or_else(|| sketch_regions::try_dispatch(ws, method, request))
        .or_else(|| sketch_extra::try_dispatch(ws, method, request))
        .or_else(|| sketch3d::try_dispatch(ws, method, request))
        .unwrap_or_else(|| Err(Error(format!("{method}: expected a method for a sketch"))))
}
