// SPDX-License-Identifier: GPL-2.0-only
//! Transactional edits, undo/redo, evaluation, and cross-document propagation on `WorkspaceState`.

use crate::{
    events::DomainEvent,
    propagation::DownstreamRefreshReport,
    session::{DocumentSession, OpenDocument},
    workspace::{Workspace, WorkspaceError},
    workspace_state::WorkspaceState,
};
use oblikovati_assembly::{AssemblyDocument, EvaluatedAssembly};
use oblikovati_drawing::{DrawingDocument, ProjectedDrawingView};
use oblikovati_foundation::{DocumentId, DocumentKind, DomainError};
use oblikovati_part::{EvaluatedPart, PartDocument, PartEvaluationService, PartFeatureSlice};
use oblikovati_storage::DocumentFiles;
use std::{
    path::{Path, PathBuf},
    sync::Arc,
};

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
        let (result, generation) = self.require_part_mut(id)?.edit_atomic(label, f)?;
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
        let (kind, generation) = {
            let doc = self.require_document_mut(id)?;
            let generation = doc.undo()?;
            (doc.kind(), generation)
        };
        self.relink_document_references(id);
        // An older state of the document has older copies of its sources.
        self.refresh_from_sources(id)?;
        self.after_document_mutated(id, kind, Some(generation))
    }

    pub(crate) fn redo(
        &mut self,
        id: DocumentId,
    ) -> Result<DownstreamRefreshReport, WorkspaceError> {
        let (kind, generation) = {
            let doc = self.require_document_mut(id)?;
            let generation = doc.redo()?;
            (doc.kind(), generation)
        };
        self.relink_document_references(id);
        // An older state of the document has older copies of its sources.
        self.refresh_from_sources(id)?;
        self.after_document_mutated(id, kind, Some(generation))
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
        let mut copy = self.require_part(id)?.document().clone();
        let snapshot = self.dependencies.evaluate_part(id, &mut copy)?;
        if let Some(OpenDocument::Part(session)) = self.documents.get_mut(&id) {
            session.mark_evaluated();
        }
        Ok(snapshot)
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
        self.settle_assembly(id)?;
        let doc = self.require_assembly(id)?.document().clone();
        let snapshot = self.dependencies.evaluate_assembly(id, &doc)?;
        if let Some(OpenDocument::Assembly(session)) = self.documents.get_mut(&id) {
            session.mark_evaluated();
        }
        Ok(snapshot)
    }

    pub(crate) fn project_drawing(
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
        self.events.publish(DomainEvent::DocumentCommitted {
            id,
            kind,
            generation,
        });
        self.refresh_readers(id)?;
        let auto = self.preferences.options.auto_recompute_downstream;
        if auto && !self.dependencies.transitive_consumers(id).is_empty() {
            return self.sync_downstream(id);
        }
        Ok(DownstreamRefreshReport::default())
    }

    pub(crate) fn relink_document_references(&mut self, id: DocumentId) {
        let is_consumer = matches!(
            self.documents.get(&id).map(OpenDocument::kind),
            Some(DocumentKind::Assembly | DocumentKind::Drawing)
        );
        if !is_consumer {
            return;
        }
        self.dependencies.clear_consumer_edges(id);
        self.auto_link_references(id);
    }

    pub(crate) fn auto_link_references(&mut self, opened_id: DocumentId) {
        let Some(doc) = self.documents.get(&opened_id) else {
            return;
        };
        let refs = collect_document_references(doc);
        let dir = doc.path().and_then(Path::parent).map(Path::to_path_buf);
        for reference in refs {
            if let Some(source) = self.find_open_by_reference(&reference, dir.as_deref()) {
                self.dependencies.link(source, opened_id, reference);
            }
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

    pub(crate) fn find_open_by_reference(
        &self,
        reference: &str,
        dir: Option<&Path>,
    ) -> Option<DocumentId> {
        if let Some(id) = self.find_open_by_doc_token(reference) {
            return Some(id);
        }
        let resolved = self.project.resolve_reference(reference, dir);
        self.documents
            .iter()
            .find_map(|(&id, doc)| match_open_doc(id, doc, reference, &resolved.candidates))
    }

    pub(crate) fn find_open_by_path(&self, path: &Path) -> Option<DocumentId> {
        self.documents
            .iter()
            .find_map(|(&id, doc)| (doc.path() == Some(path)).then_some(id))
    }

    fn find_open_by_doc_token(&self, reference: &str) -> Option<DocumentId> {
        let raw = reference.strip_prefix("doc:")?.parse::<u64>().ok()?;
        let id = DocumentId::new(raw).ok()?;
        self.documents.contains_key(&id).then_some(id)
    }

    pub(crate) fn require_part(
        &self,
        id: DocumentId,
    ) -> Result<&DocumentSession<PartDocument>, WorkspaceError> {
        self.require_document(id)?
            .as_part()
            .ok_or_else(|| expected_kind(id, "a Part"))
    }

    fn require_part_mut(
        &mut self,
        id: DocumentId,
    ) -> Result<&mut DocumentSession<PartDocument>, WorkspaceError> {
        self.require_document_mut(id)?
            .as_part_mut()
            .ok_or_else(|| expected_kind(id, "a Part"))
    }

    pub(crate) fn require_assembly(
        &self,
        id: DocumentId,
    ) -> Result<&DocumentSession<AssemblyDocument>, WorkspaceError> {
        self.require_document(id)?
            .as_assembly()
            .ok_or_else(|| expected_kind(id, "an Assembly"))
    }

    fn require_assembly_mut(
        &mut self,
        id: DocumentId,
    ) -> Result<&mut DocumentSession<AssemblyDocument>, WorkspaceError> {
        self.require_document_mut(id)?
            .as_assembly_mut()
            .ok_or_else(|| expected_kind(id, "an Assembly"))
    }

    fn require_drawing(
        &self,
        id: DocumentId,
    ) -> Result<&DocumentSession<DrawingDocument>, WorkspaceError> {
        self.require_document(id)?
            .as_drawing()
            .ok_or_else(|| expected_kind(id, "a Drawing"))
    }

    fn require_drawing_mut(
        &mut self,
        id: DocumentId,
    ) -> Result<&mut DocumentSession<DrawingDocument>, WorkspaceError> {
        self.require_document_mut(id)?
            .as_drawing_mut()
            .ok_or_else(|| expected_kind(id, "a Drawing"))
    }
}

fn expected_kind(id: DocumentId, kind: &str) -> WorkspaceError {
    WorkspaceError::Invalid(format!("document {}: expected {kind}", id.raw()))
}

fn match_open_doc(
    id: DocumentId,
    doc: &OpenDocument,
    reference: &str,
    candidates: &[PathBuf],
) -> Option<DocumentId> {
    if let Some(path) = doc.path()
        && candidates
            .iter()
            .any(|cand| cand == path || path.ends_with(reference))
    {
        return Some(id);
    }
    (doc.display_name() == reference).then_some(id)
}

fn collect_document_references(doc: &OpenDocument) -> Vec<String> {
    match doc {
        OpenDocument::Assembly(s) => {
            crate::workspace_assembly_resolve::assembly_component_refs(s.document(), true)
        }
        OpenDocument::Drawing(s) => Some(s.document().model_reference().trim())
            .filter(|r| !r.is_empty())
            .map(|r| vec![r.to_owned()])
            .unwrap_or_default(),
        OpenDocument::Part(_) | OpenDocument::Presentation(_) => Vec::new(),
    }
}
