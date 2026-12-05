// SPDX-License-Identifier: GPL-2.0-only
//! Unified headless `Workspace` coordinator and cross-document snapshot propagation (ADR-0046, T09 #4272).

use crate::types::{
    CameraState, DesignProject, DocumentSession, DomainEvent, OpenDocument, SelectionEngine,
    UserPreferences,
};
use oblikovati_assembly::{
    AssemblyDocument, AssemblyEvaluationService, ComponentSnapshot, EvaluatedAssembly,
    register_assembly_commands,
};
use oblikovati_assets::{AssetCatalog, register_assets_slices};
use oblikovati_command_core::{CommandCatalog, CommandLine};
use oblikovati_drawing::{
    DrawingDocument, DrawingProjectionService, ProjectedView, register_drawing_commands,
};
use oblikovati_foundation::{Document, DocumentId, DocumentKind, DomainError};
use oblikovati_parameters::register_parameters_slices;
use oblikovati_part::{EvaluatedPart, PartDocument, PartEvaluationService, register_part_commands};
use oblikovati_sketch::register_sketch_slices;
use oblikovati_storage::{DocumentFiles, RawDocumentPackage, replace_file};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
    sync::Arc,
};

/// Single headless application coordinator owning all open documents, command catalog,
/// Command Bar REPL, evaluators, immutable snapshot cache, and cross-document propagation.
pub struct Workspace {
    pub project: DesignProject,
    pub preferences: UserPreferences,
    pub camera: CameraState,
    pub selection: SelectionEngine,
    pub catalog: CommandCatalog,
    pub cmdline: CommandLine,
    pub asset_catalog: AssetCatalog,
    documents: BTreeMap<DocumentId, OpenDocument>,
    active: Option<DocumentId>,
    next_doc_id: u64,
    pub(crate) part_eval: PartEvaluationService,
    pub(crate) asm_eval: AssemblyEvaluationService,
    pub(crate) dwg_proj: DrawingProjectionService,
    snapshots: BTreeMap<DocumentId, ComponentSnapshot>,
    drawing_views: BTreeMap<(DocumentId, u64), ProjectedView>,
    dependents: BTreeMap<DocumentId, BTreeSet<DocumentId>>,
    events: Vec<DomainEvent>,
}

impl Default for Workspace {
    fn default() -> Self {
        Self::new()
    }
}

impl Workspace {
    pub fn new() -> Self {
        let mut catalog = CommandCatalog::new();
        let _ = register_parameters_slices(&mut catalog);
        let _ = register_assets_slices(&mut catalog);
        let _ = register_sketch_slices(&mut catalog);
        let _ = register_part_commands(&mut catalog);
        let _ = register_assembly_commands(&mut catalog);
        let _ = register_drawing_commands(&mut catalog);
        Self {
            project: DesignProject::default(),
            preferences: UserPreferences::default(),
            camera: CameraState::default(),
            selection: SelectionEngine::default(),
            catalog,
            cmdline: CommandLine::new(256),
            asset_catalog: AssetCatalog::with_builtins(),
            documents: BTreeMap::new(),
            active: None,
            next_doc_id: 1,
            part_eval: PartEvaluationService::new(),
            asm_eval: AssemblyEvaluationService::new(),
            dwg_proj: DrawingProjectionService::new(),
            snapshots: BTreeMap::new(),
            drawing_views: BTreeMap::new(),
            dependents: BTreeMap::new(),
            events: Vec::new(),
        }
    }

    pub fn create_part(&mut self, name: impl Into<String>) -> Result<DocumentId, DomainError> {
        let id = self.alloc_doc_id()?;
        let doc = PartDocument::new(id, name);
        self.documents.insert(
            id,
            OpenDocument::Part(Box::new(DocumentSession::new(doc, None))),
        );
        self.active = Some(id);
        self.events.push(DomainEvent::DocumentOpened {
            id,
            kind: DocumentKind::Part,
        });
        Ok(id)
    }

    pub fn create_assembly(&mut self, name: impl Into<String>) -> Result<DocumentId, DomainError> {
        let id = self.alloc_doc_id()?;
        let doc = AssemblyDocument::new(id, name);
        self.documents.insert(
            id,
            OpenDocument::Assembly(Box::new(DocumentSession::new(doc, None))),
        );
        self.active = Some(id);
        self.events.push(DomainEvent::DocumentOpened {
            id,
            kind: DocumentKind::Assembly,
        });
        Ok(id)
    }

    pub fn create_drawing(&mut self, name: impl Into<String>) -> Result<DocumentId, DomainError> {
        let id = self.alloc_doc_id()?;
        let doc = DrawingDocument::new(id, name);
        self.documents.insert(
            id,
            OpenDocument::Drawing(Box::new(DocumentSession::new(doc, None))),
        );
        self.active = Some(id);
        self.events.push(DomainEvent::DocumentOpened {
            id,
            kind: DocumentKind::Drawing,
        });
        Ok(id)
    }

    pub fn open_package<F: DocumentFiles>(
        &mut self,
        files: &mut F,
        path: &Path,
    ) -> Result<DocumentId, DomainError> {
        let bytes = files
            .read_bytes(path)
            .map_err(|e| DomainError::codec("open_package", e.to_string()))?;
        let raw_pkg = RawDocumentPackage::decode(&bytes)
            .map_err(|e| DomainError::codec("open_package", e.to_string()))?;
        let raw = raw_pkg
            .to_foundation_sections()
            .map_err(|e| DomainError::codec("open_package", e.to_string()))?;
        let id = self.alloc_doc_id()?;
        let open = match raw.document_kind {
            DocumentKind::Part => OpenDocument::Part(Box::new(DocumentSession::new(
                PartDocument::decode_package(id, &raw)?,
                Some(path.to_path_buf()),
            ))),
            DocumentKind::Assembly => OpenDocument::Assembly(Box::new(DocumentSession::new(
                AssemblyDocument::decode_package(id, &raw)?,
                Some(path.to_path_buf()),
            ))),
            DocumentKind::Drawing => OpenDocument::Drawing(Box::new(DocumentSession::new(
                DrawingDocument::decode_package(id, &raw)?,
                Some(path.to_path_buf()),
            ))),
            DocumentKind::Presentation => {
                return Err(DomainError::invariant(
                    "open_package",
                    "presentation documents are not supported yet",
                ));
            }
        };
        let kind = open.kind();
        self.documents.insert(id, open);
        self.active = Some(id);
        self.events.push(DomainEvent::DocumentOpened { id, kind });
        self.refresh_and_propagate(id)?;
        Ok(id)
    }

    pub fn save_package<F: DocumentFiles>(
        &mut self,
        id: DocumentId,
        files: &mut F,
        path: &Path,
    ) -> Result<(), DomainError> {
        let raw = match self.document_mut(id)? {
            OpenDocument::Part(s) => {
                s.path = Some(path.to_path_buf());
                s.document.encode_package()?
            }
            OpenDocument::Assembly(s) => {
                s.path = Some(path.to_path_buf());
                s.document.encode_package()?
            }
            OpenDocument::Drawing(s) => {
                s.path = Some(path.to_path_buf());
                s.document.encode_package()?
            }
        };
        let pkg = RawDocumentPackage::from_foundation_sections(&raw)
            .map_err(|e| DomainError::codec("save_package", e.to_string()))?;
        let encoded = pkg
            .encode()
            .map_err(|e| DomainError::codec("save_package", e.to_string()))?;
        replace_file(path, &encoded, files)
            .map_err(|e| DomainError::codec("save_package", e.to_string()))
    }

    pub fn active_id(&self) -> Option<DocumentId> {
        self.active
    }

    pub fn set_active(&mut self, id: DocumentId) -> Result<(), DomainError> {
        if !self.documents.contains_key(&id) {
            return Err(DomainError::NotFound {
                kind: "Document",
                key: id.to_string(),
            });
        }
        self.active = Some(id);
        Ok(())
    }

    pub fn close_document(&mut self, id: DocumentId) -> Result<(), DomainError> {
        if self.documents.remove(&id).is_none() {
            return Err(DomainError::NotFound {
                kind: "Document",
                key: id.to_string(),
            });
        }
        self.snapshots.remove(&id);
        self.dependents.remove(&id);
        if self.active == Some(id) {
            self.active = self.documents.keys().next().copied();
        }
        self.events.push(DomainEvent::DocumentClosed { id });
        Ok(())
    }

    pub fn document(&self, id: DocumentId) -> Option<&OpenDocument> {
        self.documents.get(&id)
    }

    pub fn document_mut(&mut self, id: DocumentId) -> Result<&mut OpenDocument, DomainError> {
        self.documents
            .get_mut(&id)
            .ok_or_else(|| DomainError::NotFound {
                kind: "Document",
                key: id.to_string(),
            })
    }

    pub fn document_ids(&self) -> Vec<DocumentId> {
        self.documents.keys().copied().collect()
    }

    pub fn register_dependency(&mut self, upstream: DocumentId, downstream: DocumentId) {
        self.dependents
            .entry(upstream)
            .or_default()
            .insert(downstream);
    }

    pub fn evaluated_part(&self, id: DocumentId) -> Option<Arc<EvaluatedPart>> {
        match self.snapshots.get(&id) {
            Some(ComponentSnapshot::Part(p)) => Some(Arc::clone(p)),
            _ => None,
        }
    }

    pub fn evaluated_assembly(&self, id: DocumentId) -> Option<Arc<EvaluatedAssembly>> {
        match self.snapshots.get(&id) {
            Some(ComponentSnapshot::SubAssembly(a)) => Some(Arc::clone(a)),
            _ => None,
        }
    }

    pub fn projected_view(&self, doc_id: DocumentId, view_id: u64) -> Option<&ProjectedView> {
        self.drawing_views.get(&(doc_id, view_id))
    }

    pub fn snapshots(&self) -> &BTreeMap<DocumentId, ComponentSnapshot> {
        &self.snapshots
    }

    pub fn events(&self) -> &[DomainEvent] {
        &self.events
    }

    pub fn push_event(&mut self, event: DomainEvent) {
        self.events.push(event);
    }

    /// Commit the current state of `id`, evaluate its snapshot, and propagate to downstream documents.
    pub fn commit_document(
        &mut self,
        id: DocumentId,
        label: impl Into<String>,
    ) -> Result<u64, DomainError> {
        let label = label.into();
        let (kind, generation) = match self.document_mut(id)? {
            OpenDocument::Part(s) => (DocumentKind::Part, s.commit(label.clone())?),
            OpenDocument::Assembly(s) => (DocumentKind::Assembly, s.commit(label.clone())?),
            OpenDocument::Drawing(s) => (DocumentKind::Drawing, s.commit(label.clone())?),
        };
        self.events.push(DomainEvent::DocumentCommitted {
            id,
            kind,
            generation,
            label,
        });
        self.refresh_and_propagate(id)?;
        Ok(generation)
    }

    /// Undo the latest committed transaction on `id` and propagate restored geometry downstream.
    pub fn undo_document(&mut self, id: DocumentId) -> Result<u64, DomainError> {
        let (kind, generation) = match self.document_mut(id)? {
            OpenDocument::Part(s) => (DocumentKind::Part, s.undo()?),
            OpenDocument::Assembly(s) => (DocumentKind::Assembly, s.undo()?),
            OpenDocument::Drawing(s) => (DocumentKind::Drawing, s.undo()?),
        };
        self.events.push(DomainEvent::DocumentCommitted {
            id,
            kind,
            generation,
            label: "Undo".into(),
        });
        self.refresh_and_propagate(id)?;
        Ok(generation)
    }

    /// Redo the last undone transaction on `id` and propagate downstream.
    pub fn redo_document(&mut self, id: DocumentId) -> Result<u64, DomainError> {
        let (kind, generation) = match self.document_mut(id)? {
            OpenDocument::Part(s) => (DocumentKind::Part, s.redo()?),
            OpenDocument::Assembly(s) => (DocumentKind::Assembly, s.redo()?),
            OpenDocument::Drawing(s) => (DocumentKind::Drawing, s.redo()?),
        };
        self.events.push(DomainEvent::DocumentCommitted {
            id,
            kind,
            generation,
            label: "Redo".into(),
        });
        self.refresh_and_propagate(id)?;
        Ok(generation)
    }

    /// Re-evaluate `id` and propagate immutable generation-stamped snapshots to every dependent.
    pub fn refresh_and_propagate(&mut self, id: DocumentId) -> Result<(), DomainError> {
        self.refresh_single(id)?;
        let mut queue: Vec<DocumentId> = self
            .dependents
            .get(&id)
            .into_iter()
            .flatten()
            .copied()
            .collect();
        let mut visited = BTreeSet::new();
        visited.insert(id);
        while let Some(next) = queue.pop() {
            if !visited.insert(next) {
                continue;
            }
            self.refresh_single(next)?;
            if let Some(children) = self.dependents.get(&next) {
                queue.extend(children.iter().copied());
            }
        }
        Ok(())
    }

    fn refresh_single(&mut self, id: DocumentId) -> Result<(), DomainError> {
        let mut discovered_upstreams = Vec::new();
        match self.documents.get(&id) {
            Some(OpenDocument::Assembly(s)) => {
                for occ in s.document.occurrences() {
                    discovered_upstreams.push(occ.component_doc_id);
                }
            }
            Some(OpenDocument::Drawing(s)) => {
                for sheet in s.document.sheets() {
                    for view in &sheet.views {
                        discovered_upstreams.push(view.source_doc_id);
                    }
                }
            }
            _ => {}
        }
        for up in discovered_upstreams {
            self.register_dependency(up, id);
        }

        match self.documents.get_mut(&id) {
            Some(OpenDocument::Part(s)) => {
                let eval = self.part_eval.evaluate(&mut s.document);
                self.snapshots.insert(id, ComponentSnapshot::Part(eval));
            }
            Some(OpenDocument::Assembly(s)) => {
                let eval = self.asm_eval.evaluate(&s.document, &self.snapshots);
                s.generation = eval.generation;
                self.snapshots
                    .insert(id, ComponentSnapshot::SubAssembly(eval));
            }
            Some(OpenDocument::Drawing(s)) => {
                let views: Vec<_> = s
                    .document
                    .sheets()
                    .into_iter()
                    .flat_map(|sh| sh.views.iter().cloned())
                    .collect();
                for view in views {
                    if let Some(snap) = self.snapshots.get(&view.source_doc_id) {
                        let proj = match snap {
                            ComponentSnapshot::Part(p) => self.dwg_proj.project_part(&view, p).ok(),
                            ComponentSnapshot::SubAssembly(a) => {
                                self.dwg_proj.project_assembly(&view, a).ok()
                            }
                        };
                        if let Some(p) = proj {
                            s.generation = p.generation;
                            self.drawing_views.insert((id, view.id), p);
                        }
                    }
                }
            }
            None => {}
        }
        Ok(())
    }

    fn alloc_doc_id(&mut self) -> Result<DocumentId, DomainError> {
        let raw = self.next_doc_id;
        self.next_doc_id = self.next_doc_id.saturating_add(1);
        DocumentId::try_new(raw)
    }
}
