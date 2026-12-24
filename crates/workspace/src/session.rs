// SPDX-License-Identifier: GPL-2.0-only
//! Polymorphic `DocumentSession<D>` and `PresentationDocument` with transactional history.

pub use crate::open_document::OpenDocument;
use oblikovati_assets::DocumentAssets;
use oblikovati_foundation::{
    Document, DocumentBase, DocumentGuid, DocumentId, DocumentKind, DomainError, EditHistory,
    FileIdentity, ParameterId, UnitsOfMeasure,
};
use oblikovati_parameters::ParameterSheet;
use oblikovati_storage::RawDocumentPackage;
use std::path::{Path, PathBuf};

/// Non-fatal diagnostic reported while saving a document (e.g., optional cache skipped).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SaveWarning {
    pub code: String,
    pub detail: String,
}

/// Lightweight Presentation document aggregate root (`.ord`) implementing [`Document`].
#[derive(Clone, Debug)]
pub struct PresentationDocument {
    base: DocumentBase,
    parameters: ParameterSheet,
    assets: DocumentAssets,
    preserved_package: Option<RawDocumentPackage>,
    generation: u64,
}

impl PresentationDocument {
    pub fn new(id: DocumentId, display_name: impl Into<String>) -> Self {
        Self {
            base: DocumentBase::new(id, display_name),
            parameters: ParameterSheet::new(UnitsOfMeasure::default()),
            assets: DocumentAssets::default(),
            preserved_package: None,
            generation: 1,
        }
    }

    pub fn from_package(id: DocumentId, pkg: RawDocumentPackage) -> Self {
        let name = pkg.manifest().display_name.clone();
        Self {
            base: DocumentBase::new(id, name),
            parameters: ParameterSheet::new(UnitsOfMeasure::default()),
            assets: DocumentAssets::default(),
            preserved_package: Some(pkg),
            generation: 1,
        }
    }

    pub fn parameters(&self) -> &ParameterSheet {
        &self.parameters
    }

    pub fn parameters_mut(&mut self) -> &mut ParameterSheet {
        self.base.mark_dirty();
        self.generation += 1;
        &mut self.parameters
    }

    pub fn assets(&self) -> &DocumentAssets {
        &self.assets
    }

    pub fn assets_mut(&mut self) -> &mut DocumentAssets {
        self.base.mark_dirty();
        self.generation += 1;
        &mut self.assets
    }

    pub fn preserved_package(&self) -> Option<&RawDocumentPackage> {
        self.preserved_package.as_ref()
    }

    pub const fn generation(&self) -> u64 {
        self.generation
    }
}

impl Document for PresentationDocument {
    fn kind(&self) -> DocumentKind {
        DocumentKind::Presentation
    }

    fn base(&self) -> &DocumentBase {
        &self.base
    }

    fn base_mut(&mut self) -> &mut DocumentBase {
        &mut self.base
    }

    fn on_parameters_changed(&mut self, _changed: &[ParameterId]) -> Result<(), DomainError> {
        self.base.mark_dirty();
        self.generation += 1;
        Ok(())
    }
}

/// One recorded transaction label on the undo or redo stack.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct HistoryLabel {
    pub(crate) id: u64,
    pub(crate) name: String,
    pub(crate) generation: u64,
}

/// Transactional session owning one [`Document`] aggregate, undo/redo history, path, and identity.
#[derive(Debug)]
pub struct DocumentSession<D: Document> {
    history: EditHistory<D>,
    path: Option<PathBuf>,
    identity: FileIdentity,
    saved_generation: Option<u64>,
    open_tx_name: Option<String>,
    undo_labels: Vec<HistoryLabel>,
    redo_labels: Vec<HistoryLabel>,
    next_tx_id: u64,
    evaluated_generation: Option<u64>,
}

impl<D: Document> DocumentSession<D> {
    pub fn new(
        document: D,
        path: Option<PathBuf>,
        identity: FileIdentity,
        undo_depth: usize,
        saved: bool,
    ) -> Self {
        let saved_generation = saved.then_some(0);
        Self {
            history: EditHistory::new(document, undo_depth),
            path,
            identity,
            saved_generation,
            open_tx_name: None,
            undo_labels: Vec::new(),
            redo_labels: Vec::new(),
            next_tx_id: 1,
            evaluated_generation: None,
        }
    }

    pub fn document(&self) -> &D {
        self.history.current()
    }

    pub fn id(&self) -> DocumentId {
        self.history.current().base().id()
    }

    pub fn kind(&self) -> DocumentKind {
        self.history.current().kind()
    }

    pub fn guid(&self) -> DocumentGuid {
        self.identity.internal_name
    }

    pub fn identity(&self) -> &FileIdentity {
        &self.identity
    }

    pub fn path(&self) -> Option<&Path> {
        self.path.as_deref()
    }

    pub fn display_name(&self) -> &str {
        &self.history.current().base().metadata().display_name
    }

    pub fn set_display_name(&mut self, name: impl Into<String>) {
        if let Ok(doc) = self.history.begin_transaction() {
            doc.base_mut().metadata_mut().display_name = name.into();
            let _ = self.history.commit();
        }
    }

    pub fn adopt_saved(&mut self, path: PathBuf, identity: FileIdentity) {
        self.path = Some(path);
        self.identity = identity;
        self.saved_generation = Some(self.history.generation());
    }

    pub const fn generation(&self) -> u64 {
        self.history.generation()
    }

    /// Return `true` when the document has uncommitted or unsaved edits relative to the last save.
    ///
    /// # Example
    /// ```
    /// # use oblikovati_foundation::{DocumentId, FileIdentity, SystemGuidSource};
    /// # use oblikovati_workspace::{DocumentSession, PresentationDocument};
    /// let doc = PresentationDocument::new(DocumentId::new(1).unwrap(), "Demo");
    /// let id = FileIdentity::new("0.170.0", &mut SystemGuidSource).unwrap();
    /// let session = DocumentSession::new(doc, None, id, 8, true);
    /// assert!(!session.is_dirty());
    /// ```
    pub fn is_dirty(&self) -> bool {
        self.saved_generation.unwrap_or(0) != self.history.generation()
    }

    pub fn requires_update(&self) -> bool {
        self.evaluated_generation != Some(self.history.generation())
    }

    pub fn mark_evaluated(&mut self) {
        self.evaluated_generation = Some(self.history.generation());
    }

    pub fn in_transaction(&self) -> bool {
        self.open_tx_name.is_some()
    }

    pub fn open_transaction_name(&self) -> Option<&str> {
        self.open_tx_name.as_deref()
    }

    pub fn can_undo(&self) -> bool {
        self.history.can_undo()
    }

    pub fn can_redo(&self) -> bool {
        self.history.can_redo()
    }

    pub(crate) fn undo_labels(&self) -> &[HistoryLabel] {
        &self.undo_labels
    }

    pub(crate) fn redo_labels(&self) -> &[HistoryLabel] {
        &self.redo_labels
    }

    /// The identity that the next committed change gets; a new change always makes it larger.
    pub(crate) fn next_change(&self) -> u64 {
        self.next_tx_id
    }

    /// Begin an explicit named transaction, returning mutable access to the document aggregate.
    pub fn begin_transaction(&mut self, name: impl Into<String>) -> Result<&mut D, DomainError> {
        let doc = self.history.begin_transaction()?;
        self.open_tx_name = Some(name.into());
        Ok(doc)
    }

    /// Commit the open transaction, recording its undo entry and returning the new generation.
    pub fn commit(&mut self) -> Result<u64, DomainError> {
        let generation = self.history.commit()?;
        let name = self.open_tx_name.take().unwrap_or_else(|| "Edit".into());
        let id = self.next_tx_id;
        self.next_tx_id += 1;
        self.undo_labels.push(HistoryLabel {
            id,
            name,
            generation,
        });
        self.redo_labels.clear();
        Ok(generation)
    }

    /// Roll back the open transaction without advancing generation.
    pub fn rollback(&mut self) -> Result<(), DomainError> {
        self.history.rollback()?;
        self.open_tx_name = None;
        Ok(())
    }

    /// Run an atomic closure inside an implicit transaction, or stage into the active open
    /// transaction when one is already open (`transaction.begin` .. `transaction.end` / `abort`).
    pub fn edit_atomic<R>(
        &mut self,
        name: impl Into<String>,
        f: impl FnOnce(&mut D) -> Result<R, DomainError>,
    ) -> Result<(R, Option<u64>), DomainError> {
        if self.in_transaction() {
            let mut staged = self.history.current().clone();
            let result = f(&mut staged)?;
            *self.history.active_transaction_mut()? = staged;
            return Ok((result, None));
        }
        let doc = self.begin_transaction(name)?;
        match f(doc) {
            Ok(result) => Ok((result, Some(self.commit()?))),
            Err(err) => {
                let _ = self.rollback();
                Err(err)
            }
        }
    }

    /// Apply an evaluation-derived update in place without pushing an undo record,
    /// clearing redo history, or marking a clean document dirty.
    pub(crate) fn sync_derived_in_place(&mut self, f: impl FnOnce(&mut D)) {
        self.history.sync_derived_in_place(f);
    }

    /// Take a change of another document. The result must be evaluated again.
    pub(crate) fn sync_from_source(&mut self, f: impl FnOnce(&mut D)) {
        self.history.sync_derived_in_place(f);
        self.evaluated_generation = None;
    }

    /// Undo the latest committed transaction and return the updated generation.
    pub fn undo(&mut self) -> Result<u64, DomainError> {
        let generation = self.history.undo()?;
        if let Some(label) = self.undo_labels.pop() {
            self.redo_labels.push(label);
        }
        Ok(generation)
    }

    /// Redo the latest undone transaction and return the updated generation.
    pub fn redo(&mut self) -> Result<u64, DomainError> {
        let generation = self.history.redo()?;
        if let Some(label) = self.redo_labels.pop() {
            self.undo_labels.push(label);
        }
        Ok(generation)
    }
}
