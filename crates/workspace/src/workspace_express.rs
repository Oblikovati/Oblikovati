// SPDX-License-Identifier: GPL-2.0-only
//! Express assembly validation (`#3964`, `#3966`) and `documents.loadFull` upgrade on [`Workspace`].

use crate::{
    session::OpenDocument, types::WorkspaceError, workspace::Workspace,
    workspace_io::decode_document,
};
use oblikovati_assembly::{SavedAssemblyTriangle, SavedAssemblyView};
use oblikovati_foundation::{DocumentId, DocumentKind, GuidSource};
use oblikovati_storage::DocumentFiles;
use std::path::{Path, PathBuf};

const EXPRESS_CHORD_LIMIT: f64 = 0.05; // tol:tessellation display linear chord deflection
const EXPRESS_ANGULAR_LIMIT: f64 = 0.25; // tol:tessellation display angular deflection in radians

impl<F: DocumentFiles> Workspace<F> {
    /// Inject the producer executable-digest resolver validated before Express registration (#3964).
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// ws.set_producer_digest_provider(|| Ok("a".repeat(64)));
    /// ```
    pub fn set_producer_digest_provider(
        &mut self,
        provider: impl FnMut() -> Result<String, String> + 'static,
    ) {
        self.state.set_producer_digest_provider(provider);
    }

    /// Return `true` when `id` is currently open as an Express-mode assembly presentation.
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_foundation::DocumentId;
    /// # use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(!ws.is_express_document(DocumentId::new(1).unwrap()));
    /// ```
    pub fn is_express_document(&self, id: DocumentId) -> bool {
        self.state.is_express_document(id)
    }

    /// Open a document in either Full or Express mode, validating producer provenance before registering.
    ///
    /// # Example
    /// ```no_run
    /// # use std::path::Path;
    /// # use oblikovati_foundation::GuidSource;
    /// # use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// fn open_express(ws: &mut Workspace<MemoryDocumentFiles>, guids: &mut dyn GuidSource) {
    ///     let _ = ws.open_document_with_options(Path::new("/mem/asm.oad"), true, "0.170.0", guids);
    /// }
    /// ```
    pub fn open_document_with_options(
        &mut self,
        path: &Path,
        express: bool,
        version: &str,
        guids: &mut dyn GuidSource,
    ) -> Result<DocumentId, WorkspaceError> {
        if !express {
            return self.open_document(path, version, guids);
        }
        self.open_express_assembly(path, version, guids)
    }

    /// Upgrade an open Express-mode assembly to Full mode by loading and evaluating child components (#3966).
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_foundation::{DocumentId, GuidSource};
    /// # use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// fn upgrade(ws: &mut Workspace<MemoryDocumentFiles>, id: DocumentId, guids: &mut dyn GuidSource) {
    ///     let _ = ws.load_full_document(id, "0.170.0", guids);
    /// }
    /// ```
    pub fn load_full_document(
        &mut self,
        id: DocumentId,
        version: &str,
        guids: &mut dyn GuidSource,
    ) -> Result<(), WorkspaceError> {
        let (refs, parent_dir) = self.assembly_component_refs(id)?;
        let opened_children =
            self.open_missing_child_references(&refs, parent_dir.as_deref(), version, guids)?;
        for child_id in opened_children {
            self.evaluate_child_document(child_id)?;
        }
        self.finalize_full_assembly_upgrade(id)
    }

    fn finalize_full_assembly_upgrade(&mut self, id: DocumentId) -> Result<(), WorkspaceError> {
        self.state.relink_document_references(id);
        let asm_doc = self.clone_assembly_document(id)?;
        self.state.dependencies.load_full_assembly(id, &asm_doc)?;
        self.state.clear_express(id);
        self.state.set_active_document(id)?;
        self.mark_assembly_evaluated(id);
        Ok(())
    }

    fn mark_assembly_evaluated(&mut self, id: DocumentId) {
        if let Some(OpenDocument::Assembly(session)) = self.state.documents.get_mut(&id) {
            session.mark_evaluated();
        }
    }

    /// Stage a validated Express display snapshot on open assembly `id` prior to saving (#3964).
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_foundation::DocumentId;
    /// # use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// let id = DocumentId::new(1).unwrap();
    /// let _ = ws.stage_express_view(id, "a".repeat(64), "b".repeat(64), Vec::new());
    /// ```
    pub fn stage_express_view(
        &mut self,
        id: DocumentId,
        producer_digest: impl Into<String>,
        catalog_digest: impl Into<String>,
        triangles: Vec<[[f32; 3]; 3]>,
    ) -> Result<(), WorkspaceError> {
        let producer = producer_digest.into();
        let catalog = catalog_digest.into();
        let saved_tris = wrap_saved_triangles(triangles);
        self.state
            .edit_assembly(id, "Stage Express View", |asm| {
                let view = build_express_view(asm, producer, catalog, saved_tris);
                asm.set_express_view(Some(view))
            })
            .map(|_| ())
    }

    fn open_express_assembly(
        &mut self,
        path: &Path,
        version: &str,
        guids: &mut dyn GuidSource,
    ) -> Result<DocumentId, WorkspaceError> {
        let expected_producer = self.state.resolve_producer_digest()?;
        let (canonical, bytes) = self.read_canonical(path)?;
        let id = self.state.allocate_document_id()?;
        let undo = self.state.preferences.options.undo_depth;
        let (session, camera) = decode_document(id, &bytes, canonical, version, guids, undo)?;
        let (asm_doc, view) = extract_validated_express_view(&session, &expected_producer)?;
        self.state
            .dependencies
            .evaluate_assembly_express(id, &asm_doc, &view)?;
        self.state.mark_express(id);
        self.state
            .insert_opened_with_camera(id, DocumentKind::Assembly, session, camera);
        self.mark_assembly_evaluated(id);
        Ok(id)
    }

    fn assembly_component_refs(
        &self,
        id: DocumentId,
    ) -> Result<(Vec<String>, Option<PathBuf>), WorkspaceError> {
        let doc = self.state.require_document(id)?;
        let session = doc.as_assembly().ok_or_else(|| {
            WorkspaceError::Invalid(format!(
                "loadFull document {}: expected an Assembly",
                id.raw()
            ))
        })?;
        let refs = session
            .document()
            .occurrences()
            .iter()
            .filter(|occ| !occ.suppressed && !occ.virtual_)
            .map(|occ| occ.component.clone())
            .collect();
        let parent_dir = session.path().and_then(Path::parent).map(Path::to_path_buf);
        Ok((refs, parent_dir))
    }

    fn open_missing_child_references(
        &mut self,
        refs: &[String],
        parent_dir: Option<&Path>,
        version: &str,
        guids: &mut dyn GuidSource,
    ) -> Result<Vec<DocumentId>, WorkspaceError> {
        let mut child_ids = Vec::new();
        for reference in refs {
            if let Some(existing) = self.state.find_open_by_reference(reference, parent_dir) {
                child_ids.push(existing);
                continue;
            }
            if let Some(path) = self.resolve_existing_child_path(reference, parent_dir) {
                let opened = self.open_document(&path, version, guids)?;
                child_ids.push(opened);
            }
        }
        Ok(child_ids)
    }

    fn resolve_existing_child_path(
        &mut self,
        reference: &str,
        parent_dir: Option<&Path>,
    ) -> Option<PathBuf> {
        let resolved = self.state.project.resolve_reference(reference, parent_dir);
        for candidate in resolved.candidates {
            if self.files_mut().canonical_path(&candidate).is_ok() {
                return Some(candidate);
            }
        }
        let raw = PathBuf::from(reference);
        self.files_mut().canonical_path(&raw).ok().map(|_| raw)
    }

    fn evaluate_child_document(&mut self, child_id: DocumentId) -> Result<(), WorkspaceError> {
        match self.state.require_document(child_id)?.kind() {
            DocumentKind::Part => {
                let _ = self.state.evaluate_part(child_id)?;
            }
            DocumentKind::Assembly => {
                let _ = self.state.evaluate_assembly(child_id)?;
            }
            DocumentKind::Drawing | DocumentKind::Presentation => {}
        }
        Ok(())
    }

    fn clone_assembly_document(
        &self,
        id: DocumentId,
    ) -> Result<oblikovati_assembly::AssemblyDocument, WorkspaceError> {
        self.state
            .require_document(id)?
            .as_assembly()
            .map(|s| s.document().clone())
            .ok_or_else(|| {
                WorkspaceError::Invalid(format!(
                    "loadFull document {}: expected an Assembly",
                    id.raw()
                ))
            })
    }
}

fn wrap_saved_triangles(triangles: Vec<[[f32; 3]; 3]>) -> Vec<SavedAssemblyTriangle> {
    triangles
        .into_iter()
        .map(|positions| SavedAssemblyTriangle {
            positions,
            color: [0.6, 0.7, 0.8, 1.0],
            face_index: Some(0),
        })
        .collect()
}

fn build_express_view(
    asm: &oblikovati_assembly::AssemblyDocument,
    producer_digest: String,
    catalog_digest: String,
    triangles: Vec<SavedAssemblyTriangle>,
) -> SavedAssemblyView {
    SavedAssemblyView {
        version: SavedAssemblyView::VERSION,
        occurrences: asm.occurrences().to_vec(),
        sources: Vec::new(),
        catalog_digest,
        producer_digest,
        chord_error: EXPRESS_CHORD_LIMIT,
        angular_error: EXPRESS_ANGULAR_LIMIT,
        triangles,
    }
}

fn extract_validated_express_view(
    session: &OpenDocument,
    expected_producer: &str,
) -> Result<(oblikovati_assembly::AssemblyDocument, SavedAssemblyView), WorkspaceError> {
    let asm_session = session.as_assembly().ok_or_else(|| {
        WorkspaceError::Invalid("express open: expected an Assembly document".into())
    })?;
    let view = asm_session
        .document()
        .express_view()
        .cloned()
        .ok_or_else(|| {
            WorkspaceError::Invalid("express open: assembly has no cached Express view".into())
        })?;
    view.validate_content()?;
    view.validate_producer(expected_producer)?;
    view.validate_display_quality(EXPRESS_CHORD_LIMIT, EXPRESS_ANGULAR_LIMIT)?;
    Ok((asm_session.document().clone(), view))
}
