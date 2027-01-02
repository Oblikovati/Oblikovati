// SPDX-License-Identifier: GPL-2.0-only
//! Transactional edits, undo/redo, evaluation, and cross-document propagation on `WorkspaceState`.

use crate::{
    events::DomainEvent,
    propagation::DownstreamRefreshReport,
    session::OpenDocument,
    workspace::{Workspace, WorkspaceError},
    workspace_state::WorkspaceState,
};
use oblikovati_assembly::{AssemblyDocument, EvaluatedAssembly};
use oblikovati_drawing::{DrawingDocument, ProjectedDrawingView};
use oblikovati_foundation::{DocumentId, DocumentKind, DomainError};
use oblikovati_part::{EvaluatedPart, PartDocument, PartEvaluationService, PartFeatureSlice};
use oblikovati_storage::DocumentFiles;
use std::sync::Arc;

impl<F: DocumentFiles> Workspace<F> {
    /// Execute an atomic edit against an open [`PartDocument`], commit, and propagate downstream.
    ///
    /// # Example
    /// ```no_run
    /// let mut ws = oblikovati_workspace::Workspace::new(oblikovati_workspace::MemoryDocumentFiles::default()); let _ = ws.edit_part(oblikovati_foundation::DocumentId::new(1).unwrap(), "Edit", |_| Ok(()));
    /// ```
    pub fn edit_part<R>(
        &mut self,
        id: DocumentId,
        label: impl Into<String>,
        f: impl FnOnce(&mut PartDocument) -> Result<R, DomainError>,
    ) -> Result<(R, DownstreamRefreshReport), WorkspaceError> {
        self.state.edit_part(id, label, f)
    }

    /// Execute an atomic edit against an open [`AssemblyDocument`], commit, and propagate downstream.
    ///
    /// # Example
    /// ```no_run
    /// let mut ws = oblikovati_workspace::Workspace::new(oblikovati_workspace::MemoryDocumentFiles::default()); let _ = ws.edit_assembly(oblikovati_foundation::DocumentId::new(1).unwrap(), "Edit", |_| Ok(()));
    /// ```
    pub fn edit_assembly<R>(
        &mut self,
        id: DocumentId,
        label: impl Into<String>,
        f: impl FnOnce(&mut AssemblyDocument) -> Result<R, DomainError>,
    ) -> Result<(R, DownstreamRefreshReport), WorkspaceError> {
        self.state.edit_assembly(id, label, f)
    }

    /// Execute an atomic edit against an open [`DrawingDocument`] and emit commit events.
    ///
    /// # Example
    /// ```no_run
    /// let mut ws = oblikovati_workspace::Workspace::new(oblikovati_workspace::MemoryDocumentFiles::default()); let _ = ws.edit_drawing(oblikovati_foundation::DocumentId::new(1).unwrap(), "Edit", |_| Ok(()));
    /// ```
    pub fn edit_drawing<R>(
        &mut self,
        id: DocumentId,
        label: impl Into<String>,
        f: impl FnOnce(&mut DrawingDocument) -> Result<R, DomainError>,
    ) -> Result<(R, DownstreamRefreshReport), WorkspaceError> {
        self.state.edit_drawing(id, label, f)
    }

    /// Undo the latest committed transaction on `id` and propagate updated snapshots downstream.
    ///
    /// # Example
    /// ```no_run
    /// let mut ws = oblikovati_workspace::Workspace::new(oblikovati_workspace::MemoryDocumentFiles::default()); let _ = ws.undo(oblikovati_foundation::DocumentId::new(1).unwrap());
    /// ```
    pub fn undo(&mut self, id: DocumentId) -> Result<DownstreamRefreshReport, WorkspaceError> {
        self.state.undo(id)
    }

    /// Redo the latest undone transaction on `id` and propagate updated snapshots downstream.
    ///
    /// # Example
    /// ```no_run
    /// let mut ws = oblikovati_workspace::Workspace::new(oblikovati_workspace::MemoryDocumentFiles::default()); let _ = ws.redo(oblikovati_foundation::DocumentId::new(1).unwrap());
    /// ```
    pub fn redo(&mut self, id: DocumentId) -> Result<DownstreamRefreshReport, WorkspaceError> {
        self.state.redo(id)
    }

    /// Evaluate an open [`PartDocument`] and update its cached `Arc<EvaluatedPart>` snapshot.
    ///
    /// # Example
    /// ```no_run
    /// let mut ws = oblikovati_workspace::Workspace::new(oblikovati_workspace::MemoryDocumentFiles::default()); let _ = ws.evaluate_part(oblikovati_foundation::DocumentId::new(1).unwrap());
    /// ```
    pub fn evaluate_part(&mut self, id: DocumentId) -> Result<Arc<EvaluatedPart>, WorkspaceError> {
        self.state.evaluate_part(id)
    }

    /// Evaluate an open [`AssemblyDocument`] using cached upstream snapshots.
    ///
    /// # Example
    /// ```no_run
    /// let mut ws = oblikovati_workspace::Workspace::new(oblikovati_workspace::MemoryDocumentFiles::default()); let _ = ws.evaluate_assembly(oblikovati_foundation::DocumentId::new(1).unwrap());
    /// ```
    pub fn evaluate_assembly(
        &mut self,
        id: DocumentId,
    ) -> Result<Arc<EvaluatedAssembly>, WorkspaceError> {
        self.state.evaluate_assembly(id)
    }

    /// Project an open [`DrawingDocument`] against its linked upstream Part or Assembly snapshot.
    ///
    /// # Example
    /// ```no_run
    /// let mut ws = oblikovati_workspace::Workspace::new(oblikovati_workspace::MemoryDocumentFiles::default()); let _ = ws.project_drawing(oblikovati_foundation::DocumentId::new(1).unwrap());
    /// ```
    pub fn project_drawing(
        &mut self,
        id: DocumentId,
    ) -> Result<Vec<ProjectedDrawingView>, WorkspaceError> {
        self.state.project_drawing(id)
    }

    /// Propagate an upstream change on `source` to every transitive Assembly & Drawing consumer.
    ///
    /// # Example
    /// ```no_run
    /// let mut ws = oblikovati_workspace::Workspace::new(oblikovati_workspace::MemoryDocumentFiles::default()); let _ = ws.sync_downstream(oblikovati_foundation::DocumentId::new(1).unwrap());
    /// ```
    pub fn sync_downstream(
        &mut self,
        source: DocumentId,
    ) -> Result<DownstreamRefreshReport, WorkspaceError> {
        self.state.sync_downstream(source)
    }
}

impl WorkspaceState {
    pub(crate) fn edit_part<R>(
        &mut self,
        id: DocumentId,
        label: impl Into<String>,
        f: impl FnOnce(&mut PartDocument) -> Result<R, DomainError>,
    ) -> Result<(R, DownstreamRefreshReport), WorkspaceError> {
        // The edit reports a sketch without a place, thus a failed evaluation does not stop it.
        let _ = self.locate_body_sketches(id);
        let (result, generation) = self.require_part_mut(id)?.edit_atomic(label, f)?;
        let report = self.after_document_mutated(id, DocumentKind::Part, generation)?;
        Ok((result, report))
    }

    /// [`Self::edit_part`] with the evaluation service of the document. The service has the bodies
    /// of the features before the edit, thus nothing evaluates them again (#4482).
    pub(crate) fn edit_evaluated_part<R>(
        &mut self,
        id: DocumentId,
        label: impl Into<String>,
        f: impl FnOnce(&mut PartDocument, &mut PartEvaluationService) -> Result<R, DomainError>,
    ) -> Result<(R, DownstreamRefreshReport), WorkspaceError> {
        let _ = self.locate_body_sketches(id);
        // The document and its service have one owner, thus the edit borrows the service.
        let mut eval = std::mem::take(self.part_service_mut(id));
        let edited = self.require_part_mut(id).map(|part| {
            let made = part.edit_atomic(label, |doc| f(doc, &mut eval));
            made.map_err(WorkspaceError::from)
        });
        *self.part_service_mut(id) = eval;
        let (result, generation) = edited??;
        let report = self.after_document_mutated(id, DocumentKind::Part, generation)?;
        Ok((result, report))
    }

    pub(crate) fn edit_assembly<R>(
        &mut self,
        id: DocumentId,
        label: impl Into<String>,
        f: impl FnOnce(&mut AssemblyDocument) -> Result<R, DomainError>,
    ) -> Result<(R, DownstreamRefreshReport), WorkspaceError> {
        let (result, generation) = self.require_assembly_mut(id)?.edit_atomic(label, f)?;
        if generation.is_some() {
            self.relink_document_references(id);
        }
        let report = self.after_document_mutated(id, DocumentKind::Assembly, generation)?;
        Ok((result, report))
    }

    pub(crate) fn edit_drawing<R>(
        &mut self,
        id: DocumentId,
        label: impl Into<String>,
        f: impl FnOnce(&mut DrawingDocument) -> Result<R, DomainError>,
    ) -> Result<(R, DownstreamRefreshReport), WorkspaceError> {
        let (result, generation) = self.require_drawing_mut(id)?.edit_atomic(label, f)?;
        let report = self.after_document_mutated(id, DocumentKind::Drawing, generation)?;
        Ok((result, report))
    }

    pub(crate) fn undo(
        &mut self,
        id: DocumentId,
    ) -> Result<DownstreamRefreshReport, WorkspaceError> {
        let selected = self.selected_bodies(id);
        let (kind, generation) = {
            let doc = self.require_document_mut(id)?;
            let generation = doc.undo()?;
            (doc.kind(), generation)
        };
        self.relink_document_references(id);
        let report = self.after_document_mutated(id, kind, Some(generation));
        self.deselect_missing_bodies(id, &selected);
        report
    }

    pub(crate) fn redo(
        &mut self,
        id: DocumentId,
    ) -> Result<DownstreamRefreshReport, WorkspaceError> {
        let selected = self.selected_bodies(id);
        let (kind, generation) = {
            let doc = self.require_document_mut(id)?;
            let generation = doc.redo()?;
            (doc.kind(), generation)
        };
        self.relink_document_references(id);
        let report = self.after_document_mutated(id, kind, Some(generation));
        self.deselect_missing_bodies(id, &selected);
        report
    }

    pub(crate) fn sync_part_cut_edges(&mut self, id: DocumentId) -> Result<bool, WorkspaceError> {
        let Some(OpenDocument::Part(session)) = self.documents.get_mut(&id) else {
            return Ok(false);
        };
        let svc = self.dependencies.part_service_mut(id);
        let mut outcome = Ok(false);
        session.sync_derived_in_place(|doc| {
            outcome = PartFeatureSlice::sync_cut_edge_projections(doc, svc);
        });
        outcome.map_err(Into::into)
    }

    pub(crate) fn evaluate_part(
        &mut self,
        id: DocumentId,
    ) -> Result<Arc<EvaluatedPart>, WorkspaceError> {
        // Each pick reads the result, and the copy of a large part costs more than the pick (#4430).
        if let Some(kept) = self.kept_part_result(id) {
            return Ok(kept);
        }
        let mut copy = self.require_part(id)?.document().clone();
        let snapshot = self.dependencies.evaluate_part(id, &mut copy)?;
        if let Some(OpenDocument::Part(session)) = self.documents.get_mut(&id) {
            session.keep_sketch_frames(&copy);
            session.keep_evaluated_content();
        }
        Ok(snapshot)
    }

    /// Remove the kept results of a part, thus the next evaluation builds each feature again.
    pub(crate) fn forget_part_evaluation(&mut self, id: DocumentId) {
        self.dependencies.part_service_mut(id).clear();
        if let Some(OpenDocument::Part(session)) = self.documents.get_mut(&id) {
            session.drop_evaluated_content();
        }
    }

    pub(crate) fn evaluate_assembly(
        &mut self,
        id: DocumentId,
    ) -> Result<Arc<EvaluatedAssembly>, WorkspaceError> {
        if self.is_express_document(id)
            && let Some(cached) = self.dependencies.assembly_snapshot(id)
        {
            return Ok(Arc::clone(cached));
        }
        self.evaluate_open_components(id);
        self.settle_assembly(id)?;
        let doc = self.require_assembly(id)?.document().clone();
        let snapshot = self.dependencies.evaluate_assembly(id, &doc)?;
        if let Some(OpenDocument::Assembly(session)) = self.documents.get_mut(&id) {
            session.mark_evaluated();
        }
        Ok(snapshot)
    }

    pub(crate) fn sync_downstream(
        &mut self,
        source: DocumentId,
    ) -> Result<DownstreamRefreshReport, WorkspaceError> {
        let source_gen = self.evaluate_source_document(source)?;
        let consumers = self.dependencies.transitive_consumers(source);
        let mut report = DownstreamRefreshReport {
            source: Some(source),
            source_generation: source_gen,
            ..DownstreamRefreshReport::default()
        };
        for consumer in consumers {
            self.refresh_consumer(consumer, &mut report)?;
        }
        self.publish_invalidation_if_any(source, source_gen, &report);
        Ok(report)
    }

    pub(crate) fn part_service_mut(&mut self, id: DocumentId) -> &mut PartEvaluationService {
        self.dependencies.part_service_mut(id)
    }

    pub(crate) fn after_document_mutated(
        &mut self,
        id: DocumentId,
        kind: DocumentKind,
        generation: Option<u64>,
    ) -> Result<DownstreamRefreshReport, WorkspaceError> {
        let Some(generation) = generation else {
            return Ok(DownstreamRefreshReport::default());
        };
        if kind == DocumentKind::Part && !self.waits_for_update(id) {
            let _ = self.sync_part_projections(id);
        }
        self.events.publish(DomainEvent::DocumentCommitted {
            id,
            kind,
            generation,
        });
        self.refresh_links(id)?;
        self.refresh_downstream(id)
    }

    fn evaluate_source_document(&mut self, source: DocumentId) -> Result<u64, WorkspaceError> {
        match self.require_document(source)?.kind() {
            DocumentKind::Part => Ok(self.evaluate_part(source)?.generation()),
            DocumentKind::Assembly => Ok(self.evaluate_assembly(source)?.generation()),
            DocumentKind::Drawing | DocumentKind::Presentation => {
                Ok(self.require_document(source)?.generation())
            }
        }
    }

    fn refresh_consumer(
        &mut self,
        consumer: DocumentId,
        report: &mut DownstreamRefreshReport,
    ) -> Result<(), WorkspaceError> {
        let Some(kind) = self.documents.get(&consumer).map(OpenDocument::kind) else {
            return Ok(());
        };
        if kind == DocumentKind::Assembly {
            let _ = self.evaluate_assembly(consumer)?;
            report.refreshed_assemblies.push(consumer);
        } else if kind == DocumentKind::Drawing {
            let _ = self.project_drawing(consumer)?;
            report.refreshed_drawings.push(consumer);
        }
        Ok(())
    }

    fn publish_invalidation_if_any(
        &mut self,
        source: DocumentId,
        source_generation: u64,
        report: &DownstreamRefreshReport,
    ) {
        let affected = report.affected_documents();
        if !affected.is_empty() {
            self.events.publish(DomainEvent::DownstreamInvalidated {
                source,
                source_generation,
                affected,
            });
        }
    }
}
