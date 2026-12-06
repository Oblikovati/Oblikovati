// SPDX-License-Identifier: GPL-2.0-only
//! Transactional edits, undo/redo, evaluation, and cross-document propagation on `Workspace`.

use crate::{
    events::DomainEvent,
    propagation::DownstreamRefreshReport,
    session::{DocumentSession, OpenDocument},
    workspace::{Workspace, WorkspaceError},
};
use oblikovati_assembly::{AssemblyDocument, EvaluatedAssembly};
use oblikovati_drawing::{DrawingDocument, ProjectedDrawingView};
use oblikovati_foundation::{DocumentId, DocumentKind, DomainError};
use oblikovati_part::{EvaluatedPart, PartDocument, PartEvaluationService};
use oblikovati_storage::DocumentFiles;
use std::sync::Arc;

impl<F: DocumentFiles> Workspace<F> {
    /// Execute an atomic edit against an open [`PartDocument`], commit, and propagate downstream.
    pub fn edit_part<R>(
        &mut self,
        id: DocumentId,
        label: impl Into<String>,
        f: impl FnOnce(&mut PartDocument) -> Result<R, DomainError>,
    ) -> Result<(R, DownstreamRefreshReport), WorkspaceError> {
        let (result, generation) = self.require_part_mut(id)?.edit_atomic(label, f)?;
        let report = self.after_document_mutated(id, DocumentKind::Part, generation)?;
        Ok((result, report))
    }

    /// Execute an atomic edit against an open [`AssemblyDocument`], commit, and propagate downstream.
    pub fn edit_assembly<R>(
        &mut self,
        id: DocumentId,
        label: impl Into<String>,
        f: impl FnOnce(&mut AssemblyDocument) -> Result<R, DomainError>,
    ) -> Result<(R, DownstreamRefreshReport), WorkspaceError> {
        let (result, generation) = self.require_assembly_mut(id)?.edit_atomic(label, f)?;
        let report = self.after_document_mutated(id, DocumentKind::Assembly, generation)?;
        Ok((result, report))
    }

    /// Execute an atomic edit against an open [`DrawingDocument`] and emit commit events.
    pub fn edit_drawing<R>(
        &mut self,
        id: DocumentId,
        label: impl Into<String>,
        f: impl FnOnce(&mut DrawingDocument) -> Result<R, DomainError>,
    ) -> Result<(R, DownstreamRefreshReport), WorkspaceError> {
        let (result, generation) = self.require_drawing_mut(id)?.edit_atomic(label, f)?;
        let report = self.after_document_mutated(id, DocumentKind::Drawing, generation)?;
        Ok((result, report))
    }

    /// Undo the latest committed transaction on `id` and propagate updated snapshots downstream.
    pub fn undo(&mut self, id: DocumentId) -> Result<DownstreamRefreshReport, WorkspaceError> {
        let (kind, generation) = {
            let doc = self.require_document_mut(id)?;
            let generation = doc.undo()?;
            (doc.kind(), generation)
        };
        self.after_document_mutated(id, kind, Some(generation))
    }

    /// Redo the latest undone transaction on `id` and propagate updated snapshots downstream.
    pub fn redo(&mut self, id: DocumentId) -> Result<DownstreamRefreshReport, WorkspaceError> {
        let (kind, generation) = {
            let doc = self.require_document_mut(id)?;
            let generation = doc.redo()?;
            (doc.kind(), generation)
        };
        self.after_document_mutated(id, kind, Some(generation))
    }

    /// Evaluate an open [`PartDocument`] and update its cached `Arc<EvaluatedPart>` snapshot.
    pub fn evaluate_part(&mut self, id: DocumentId) -> Result<Arc<EvaluatedPart>, WorkspaceError> {
        let mut copy = self.require_part(id)?.document().clone();
        let snapshot = self.dependencies.evaluate_part(id, &mut copy)?;
        if let Some(OpenDocument::Part(session)) = self.documents.get_mut(&id) {
            session.mark_evaluated();
        }
        Ok(snapshot)
    }

    /// Evaluate an open [`AssemblyDocument`] using cached upstream snapshots.
    pub fn evaluate_assembly(
        &mut self,
        id: DocumentId,
    ) -> Result<Arc<EvaluatedAssembly>, WorkspaceError> {
        let doc = self.require_assembly(id)?.document().clone();
        let snapshot = self.dependencies.evaluate_assembly(id, &doc)?;
        if let Some(OpenDocument::Assembly(session)) = self.documents.get_mut(&id) {
            session.mark_evaluated();
        }
        Ok(snapshot)
    }

    /// Project an open [`DrawingDocument`] against its linked upstream Part or Assembly snapshot.
    pub fn project_drawing(
        &mut self,
        id: DocumentId,
    ) -> Result<Vec<ProjectedDrawingView>, WorkspaceError> {
        let doc = self.require_drawing(id)?.document().clone();
        let views = self.dependencies.project_drawing(id, &doc)?;
        if let Some(OpenDocument::Drawing(session)) = self.documents.get_mut(&id) {
            session.mark_evaluated();
        }
        Ok(views)
    }

    /// Propagate an upstream change on `source` to every transitive Assembly & Drawing consumer.
    pub fn sync_downstream(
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

    /// Access the per-document [`PartEvaluationService`] for direct part wire operations.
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
        self.events.publish(DomainEvent::DocumentCommitted {
            id,
            kind,
            generation,
        });
        let auto = self.preferences.options.auto_recompute_downstream;
        if auto && !self.dependencies.transitive_consumers(id).is_empty() {
            return self.sync_downstream(id);
        }
        Ok(DownstreamRefreshReport::default())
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

    pub(crate) fn require_document(&self, id: DocumentId) -> Result<&OpenDocument, WorkspaceError> {
        self.documents
            .get(&id)
            .ok_or_else(|| WorkspaceError::NotFound(format!("document {}: not open", id.raw())))
    }

    pub(crate) fn require_document_mut(
        &mut self,
        id: DocumentId,
    ) -> Result<&mut OpenDocument, WorkspaceError> {
        self.documents
            .get_mut(&id)
            .ok_or_else(|| WorkspaceError::NotFound(format!("document {}: not open", id.raw())))
    }

    fn require_part(
        &self,
        id: DocumentId,
    ) -> Result<&DocumentSession<PartDocument>, WorkspaceError> {
        self.require_document(id)?.as_part().ok_or_else(|| {
            WorkspaceError::Invalid(format!("document {}: expected a Part", id.raw()))
        })
    }

    fn require_part_mut(
        &mut self,
        id: DocumentId,
    ) -> Result<&mut DocumentSession<PartDocument>, WorkspaceError> {
        self.require_document_mut(id)?.as_part_mut().ok_or_else(|| {
            WorkspaceError::Invalid(format!("document {}: expected a Part", id.raw()))
        })
    }

    fn require_assembly(
        &self,
        id: DocumentId,
    ) -> Result<&DocumentSession<AssemblyDocument>, WorkspaceError> {
        self.require_document(id)?.as_assembly().ok_or_else(|| {
            WorkspaceError::Invalid(format!("document {}: expected an Assembly", id.raw()))
        })
    }

    fn require_assembly_mut(
        &mut self,
        id: DocumentId,
    ) -> Result<&mut DocumentSession<AssemblyDocument>, WorkspaceError> {
        self.require_document_mut(id)?
            .as_assembly_mut()
            .ok_or_else(|| {
                WorkspaceError::Invalid(format!("document {}: expected an Assembly", id.raw()))
            })
    }

    fn require_drawing(
        &self,
        id: DocumentId,
    ) -> Result<&DocumentSession<DrawingDocument>, WorkspaceError> {
        self.require_document(id)?.as_drawing().ok_or_else(|| {
            WorkspaceError::Invalid(format!("document {}: expected a Drawing", id.raw()))
        })
    }

    fn require_drawing_mut(
        &mut self,
        id: DocumentId,
    ) -> Result<&mut DocumentSession<DrawingDocument>, WorkspaceError> {
        self.require_document_mut(id)?
            .as_drawing_mut()
            .ok_or_else(|| {
                WorkspaceError::Invalid(format!("document {}: expected a Drawing", id.raw()))
            })
    }
}
