// SPDX-License-Identifier: GPL-2.0-only
//! The part that has the sketches of a document (#4428). A sketch or a work plane of an assembly
//! is the same thing as in a part, thus a part borrows them and the parameters of the assembly,
//! the work runs on that part, and the assembly takes them back as one change.
//!
//! The part has no body. Work that needs one is refused as in a part that does not have it.

use crate::{
    events::DomainEventBus,
    open_document::OpenDocument,
    propagation::WorkspaceDependencies,
    session::{DocumentSession, HistoryLabel},
    types::WorkspaceError,
    workspace_state::WorkspaceState,
};
use oblikovati_api::{types::SketchSettings, wire::METHOD_ASSEMBLY_CONSTRAINTS_SOLVE};
use oblikovati_assembly::{AssemblyCommandSlice, AssemblyDocument};
use oblikovati_command_core::default_sketch_settings;
use oblikovati_foundation::{Document, DocumentId, DomainError};
use oblikovati_parameters::ParameterSheet;
use oblikovati_part::{EvaluatedPart, PartDocument};
use oblikovati_sketch::DocumentSketches;
use std::collections::BTreeMap;

/// One change of a sketch needs one step; the assembly has the history.
const UNDO_DEPTH: usize = 1;

impl WorkspaceState {
    /// Run `work` while the part with the sketches of `document` has the identity of that
    /// document. A part is that part itself.
    pub(crate) fn on_sketch_owner<T>(
        &mut self,
        document: DocumentId,
        work: impl FnOnce(&mut Self) -> T,
    ) -> Result<T, WorkspaceError> {
        let Some(assembly) = self.require_document(document)?.as_assembly() else {
            return Ok(work(self));
        };
        let mut aside = SetAside::for_borrower(document, borrower(assembly)?);
        aside.trade(self);
        let done = work(self);
        aside.trade(self);
        self.return_borrowed_part(aside.documents.remove(&document))?;
        Ok(done)
    }

    fn return_borrowed_part(
        &mut self,
        borrowed: Option<OpenDocument>,
    ) -> Result<(), WorkspaceError> {
        if let Some(part) = borrowed.as_ref().and_then(OpenDocument::as_part)
            && let Some(label) = part.undo_labels().last()
        {
            give_back(self, part.document(), label)?;
        }
        Ok(())
    }

    /// Change the sketches of a part or of an assembly as one undo step.
    pub(crate) fn edit_sketch_owner<T>(
        &mut self,
        document: DocumentId,
        label: impl Into<String>,
        change: impl FnOnce(&mut PartDocument) -> Result<T, DomainError>,
    ) -> Result<T, WorkspaceError> {
        let edited =
            self.on_sketch_owner(document, |state| state.edit_part(document, label, change))?;
        edited.map(|(value, _)| value)
    }

    /// Read the solved sketches of a part or of an assembly.
    pub(crate) fn read_sketch_owner<T>(
        &mut self,
        document: DocumentId,
        read: impl FnOnce(&EvaluatedPart, &PartDocument) -> Result<T, DomainError>,
    ) -> Result<T, WorkspaceError> {
        self.on_sketch_owner(document, |state| {
            let evaluated = state.evaluate_part(document)?;
            let part = state.require_part(document)?.document();
            Ok(read(&evaluated, part)?)
        })?
    }

    pub(crate) fn sketches_of(&self, document: DocumentId) -> Option<&DocumentSketches> {
        let open = self.document(document)?;
        let of_part = open.as_part().map(|part| part.document().sketches());
        of_part.or_else(|| Some(open.as_assembly()?.document().sketches()))
    }

    pub(crate) fn sketch_parameters(&self, document: DocumentId) -> Option<&ParameterSheet> {
        let open = self.document(document)?;
        let of_part = open.as_part().map(|part| part.document().parameters());
        of_part.or_else(|| Some(open.as_assembly()?.document().parameters()))
    }

    /// An assembly keeps no sketch settings, thus its sketches use the default ones.
    pub(crate) fn sketch_settings_of(&self, document: DocumentId) -> SketchSettings {
        let part = self.document(document).and_then(OpenDocument::as_part);
        let own = part.map(|part| part.document().sketch_settings());
        own.unwrap_or_else(default_sketch_settings)
    }
}

/// The part that borrows the sketches. It has the identity of the assembly, thus the options and
/// the open sketch session of that document apply to the work.
fn borrower(assembly: &DocumentSession<AssemblyDocument>) -> Result<OpenDocument, DomainError> {
    let part = assembly.document().lend_part()?;
    let identity = assembly.identity().clone();
    let session = DocumentSession::new(part, None, identity, UNDO_DEPTH, false);
    Ok(OpenDocument::Part(Box::new(session)))
}

/// The documents of the user are out of the workspace while the part is in it, thus nobody gets an
/// event about the part.
struct SetAside {
    documents: BTreeMap<DocumentId, OpenDocument>,
    dependencies: WorkspaceDependencies,
    events: DomainEventBus,
}

impl SetAside {
    fn for_borrower(document: DocumentId, part: OpenDocument) -> Self {
        Self {
            documents: BTreeMap::from([(document, part)]),
            dependencies: WorkspaceDependencies::new(),
            events: DomainEventBus::new(),
        }
    }

    fn trade(&mut self, ws: &mut WorkspaceState) {
        std::mem::swap(&mut self.documents, &mut ws.documents);
        std::mem::swap(&mut self.dependencies, &mut ws.dependencies);
        std::mem::swap(&mut self.events, &mut ws.events);
    }
}

/// A relationship can hold a component on a work plane, thus the components follow the change.
fn give_back(
    ws: &mut WorkspaceState,
    part: &PartDocument,
    label: &HistoryLabel,
) -> Result<(), WorkspaceError> {
    let id = part.base().id();
    let sources = ws.assembly_sources(id);
    let edited = ws.edit_assembly(id, label.name.clone(), |doc| {
        let followers = doc.uses_work_features();
        doc.take_back(part)?;
        if followers {
            let solve = METHOD_ASSEMBLY_CONSTRAINTS_SOLVE;
            AssemblyCommandSlice::dispatch_wire_with_sources(doc, &sources, solve, "{}")?;
        }
        Ok(())
    });
    edited.map(drop)
}
