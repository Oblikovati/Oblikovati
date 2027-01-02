// SPDX-License-Identifier: GPL-2.0-only
//! Find an open document by its number, its file, or a reference to it, and link the documents
//! that refer to each other.

use crate::{
    session::{DocumentSession, OpenDocument},
    workspace::WorkspaceError,
    workspace_state::WorkspaceState,
};
use oblikovati_assembly::AssemblyDocument;
use oblikovati_drawing::DrawingDocument;
use oblikovati_foundation::{DocumentId, DocumentKind};
use oblikovati_part::PartDocument;
use std::path::{Path, PathBuf};

impl WorkspaceState {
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

    pub(crate) fn require_part_mut(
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

    pub(crate) fn require_assembly_mut(
        &mut self,
        id: DocumentId,
    ) -> Result<&mut DocumentSession<AssemblyDocument>, WorkspaceError> {
        self.require_document_mut(id)?
            .as_assembly_mut()
            .ok_or_else(|| expected_kind(id, "an Assembly"))
    }

    pub(crate) fn require_drawing(
        &self,
        id: DocumentId,
    ) -> Result<&DocumentSession<DrawingDocument>, WorkspaceError> {
        self.require_document(id)?
            .as_drawing()
            .ok_or_else(|| expected_kind(id, "a Drawing"))
    }

    pub(crate) fn require_drawing_mut(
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

pub(crate) fn collect_document_references(doc: &OpenDocument) -> Vec<String> {
    match doc {
        OpenDocument::Assembly(s) => {
            crate::workspace_assembly_resolve::assembly_component_refs(s.document(), true)
        }
        OpenDocument::Drawing(s) => crate::drawing_models::model_references(s.document()),
        OpenDocument::Part(_) | OpenDocument::Presentation(_) => Vec::new(),
    }
}
