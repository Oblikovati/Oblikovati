// SPDX-License-Identifier: GPL-2.0-only
//! Polymorphic `DocumentSession<D>` and `PresentationDocument` with transactional history.

pub use crate::open_document::OpenDocument;
use oblikovati_assets::DocumentAssets;
use oblikovati_foundation::{
    Document, DocumentBase, DocumentGuid, DocumentId, DocumentKind, DomainError, EditHistory,
    FileIdentity, ParameterId, UnitsOfMeasure,
};
use oblikovati_parameters::ParameterSheet;
use oblikovati_part::PartDocument;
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
    /// Create a new empty presentation document with the given identifier and display name.
    pub fn new(id: DocumentId, display_name: impl Into<String>) -> Self {
        Self {
            base: DocumentBase::new(id, display_name),
            parameters: ParameterSheet::new(UnitsOfMeasure::default()),
            assets: DocumentAssets::default(),
            preserved_package: None,
            generation: 1,
        }
    }

    /// Wrap a raw presentation package loaded from disk while preserving its original entries.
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

    /// Borrow the presentation document's parameter sheet.
    pub fn parameters(&self) -> &ParameterSheet {
        &self.parameters
    }

    /// Mutably borrow the parameter sheet, marking the document dirty and bumping generation.
    pub fn parameters_mut(&mut self) -> &mut ParameterSheet {
        self.base.mark_dirty();
        self.generation += 1;
        &mut self.parameters
    }

    /// Borrow the presentation document's material and appearance assets.
    pub fn assets(&self) -> &DocumentAssets {
        &self.assets
    }

    /// Mutably borrow the asset library, marking the document dirty and bumping generation.
    pub fn assets_mut(&mut self) -> &mut DocumentAssets {
        self.base.mark_dirty();
        self.generation += 1;
        &mut self.assets
    }

    /// Return the preserved raw package when this presentation was loaded from storage.
    pub fn preserved_package(&self) -> Option<&RawDocumentPackage> {
        self.preserved_package.as_ref()
    }

    /// Return the monotonically increasing edit generation counter.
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
    evaluated: EvaluatedContent,
    /// The content of the kept result while an edit waits for an update.
    shown: Option<Box<D>>,
}

/// What the last evaluation of a document read.
#[derive(Debug, Default)]
struct EvaluatedContent {
    generation: Option<u64>,
    /// Counts each access that can change the content. The generation cannot tell this, because a
    /// change in an open transaction and a derived change do not make it larger.
    changes: u64,
    /// The count of the changes at the evaluation.
    read: Option<u64>,
    /// The count of the changes at the last edit that waits for an update by the user.
    deferred: Option<u64>,
}

impl DocumentSession<PartDocument> {
    /// Take the body places of the sketches from an evaluated copy. They are not a change of the
    /// content, thus the evaluated result stays valid.
    pub(crate) fn keep_sketch_frames(&mut self, evaluated: &PartDocument) {
        let take = |part: &mut PartDocument| part.take_sketch_frames(evaluated);
        self.history.sync_derived_in_place(take);
    }
}

impl<D: Document> DocumentSession<D> {
    /// Wrap a document aggregate in a transactional session with bounded undo history.
    pub fn new(
        document: D,
        path: Option<PathBuf>,
        identity: FileIdentity,
        undo_depth: usize,
        saved: bool,
    ) -> Self {
        Self {
            history: EditHistory::new(document, undo_depth),
            path,
            identity,
            saved_generation: saved.then_some(0),
            open_tx_name: None,
            undo_labels: Vec::new(),
            redo_labels: Vec::new(),
            next_tx_id: 1,
            evaluated: EvaluatedContent::default(),
            shown: None,
        }
    }

    /// Borrow the current document aggregate snapshot.
    pub fn document(&self) -> &D {
        self.history.current()
    }

    /// Return the session-scoped identifier of this document.
    pub fn id(&self) -> DocumentId {
        self.history.current().base().id()
    }

    /// Return the document kind.
    pub fn kind(&self) -> DocumentKind {
        self.history.current().kind()
    }

    /// Return the persistent internal GUID of this document.
    pub fn guid(&self) -> DocumentGuid {
        self.identity.internal_name
    }

    /// Return the file identity metadata for this document.
    pub fn identity(&self) -> &FileIdentity {
        &self.identity
    }

    /// Return the filesystem path if this document has been saved or loaded from disk.
    pub fn path(&self) -> Option<&Path> {
        self.path.as_deref()
    }

    /// Return the user-visible display name of this document.
    pub fn display_name(&self) -> &str {
        &self.history.current().base().metadata().display_name
    }

    /// Update the document display name in a committed history step.
    pub fn set_display_name(&mut self, name: impl Into<String>) {
        self.evaluated.changes += 1;
        if let Ok(doc) = self.history.begin_transaction() {
            doc.base_mut().metadata_mut().display_name = name.into();
            let _ = self.history.commit();
        }
    }

    /// Record the saved filesystem path and identity and mark the current generation clean.
    pub fn adopt_saved(&mut self, path: PathBuf, identity: FileIdentity) {
        self.path = Some(path);
        self.identity = identity;
        self.saved_generation = Some(self.history.generation());
    }

    /// The content comes from another file than `path`, thus the document has changes to save. No
    /// edit reaches the generation `u64::MAX`.
    pub(crate) fn replace_file_content(&mut self, path: Option<PathBuf>) {
        self.path = path;
        self.saved_generation = Some(u64::MAX);
    }

    /// Return the monotonically increasing edit generation counter.
    pub const fn generation(&self) -> u64 {
        self.history.generation()
    }

    /// Return `true` when the document has uncommitted or unsaved edits relative to the last save.
    ///
    /// # Example
    /// ```
    /// fn has_unsaved_edits(document: &oblikovati_workspace::OpenDocument) -> bool {
    ///     document.as_part().is_some_and(|part| part.is_dirty())
    /// }
    /// ```
    pub fn is_dirty(&self) -> bool {
        self.saved_generation.unwrap_or(0) != self.history.generation()
    }

    /// Return `true` when the current generation has not yet been evaluated.
    pub fn requires_update(&self) -> bool {
        self.evaluated.generation != Some(self.history.generation())
    }

    /// Mark the current edit generation as evaluated.
    pub fn mark_evaluated(&mut self) {
        self.evaluated.generation = Some(self.history.generation());
    }

    /// Return `true` when nothing changed the content after [`Self::keep_evaluated_content`].
    pub(crate) fn has_evaluated_content(&self) -> bool {
        self.evaluated.read == Some(self.evaluated.changes)
    }

    /// The kept result stays in use until an update or a different change (#4430).
    pub(crate) fn defer_update(&mut self, shown: Box<D>) {
        self.evaluated.deferred = Some(self.evaluated.changes);
        self.shown = Some(shown);
    }

    /// The content that the kept result has: the current one, or the one before a waiting edit.
    pub(crate) fn shown_document(&self) -> &D {
        let shown = self.shown.as_deref().filter(|_| self.waits_for_update());
        shown.unwrap_or(self.document())
    }

    /// The next evaluation reads the current content.
    pub(crate) fn resume_update(&mut self) {
        self.evaluated.deferred = None;
        self.shown = None;
    }

    /// Return `true` while the last change waits for an update by the user.
    pub(crate) fn waits_for_update(&self) -> bool {
        self.evaluated.deferred == Some(self.evaluated.changes)
    }

    /// Mark the current content as evaluated, thus the kept result is the result of this content.
    pub(crate) fn keep_evaluated_content(&mut self) {
        self.mark_evaluated();
        self.evaluated.read = Some(self.evaluated.changes);
    }

    /// The kept result is not valid, although the content is the same.
    pub(crate) fn drop_evaluated_content(&mut self) {
        self.evaluated.read = None;
    }

    /// Return `true` while an explicit transaction is open on this session.
    pub fn in_transaction(&self) -> bool {
        self.open_tx_name.is_some()
    }

    /// Return the name of the currently open transaction, if any.
    pub fn open_transaction_name(&self) -> Option<&str> {
        self.open_tx_name.as_deref()
    }

    /// Return `true` when at least one committed edit can be undone.
    pub fn can_undo(&self) -> bool {
        self.history.can_undo()
    }

    /// Return `true` when at least one undone edit can be redone.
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

    /// Rename the undo steps that were made from the change `first` on.
    pub(crate) fn name_changes_since(&mut self, first: u64, name: &str) {
        let made = self.undo_labels.iter_mut().filter(|step| step.id >= first);
        made.for_each(|step| name.clone_into(&mut step.name));
    }

    /// Begin an explicit named transaction, returning mutable access to the document aggregate.
    pub fn begin_transaction(&mut self, name: impl Into<String>) -> Result<&mut D, DomainError> {
        self.evaluated.changes += 1;
        let doc = self.history.begin_transaction()?;
        self.open_tx_name = Some(name.into());
        Ok(doc)
    }

    /// Commit the open transaction, recording its undo entry and returning the new generation.
    pub fn commit(&mut self) -> Result<u64, DomainError> {
        self.evaluated.changes += 1;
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
        self.drop_old_labels();
        Ok(generation)
    }

    /// Change how many edits can be undone. The oldest ones go away first.
    pub(crate) fn set_undo_depth(&mut self, depth: usize) {
        self.history.set_max_depth(depth);
        self.drop_old_labels();
    }

    /// Each label belongs to one undo step, and the history has a limited number of steps.
    fn drop_old_labels(&mut self) {
        let extra = self.undo_labels.len();
        let extra = extra.saturating_sub(self.history.undo_count());
        self.undo_labels.drain(..extra);
    }

    /// Roll back the open transaction without advancing generation.
    pub fn rollback(&mut self) -> Result<(), DomainError> {
        self.evaluated.changes += 1;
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
            self.sync_derived_in_place(|document| *document = staged);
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
        self.evaluated.changes += 1;
        self.history.sync_derived_in_place(f);
    }

    /// Take a change of another document. The result must be evaluated again.
    pub(crate) fn sync_from_source(&mut self, f: impl FnOnce(&mut D)) {
        self.sync_derived_in_place(f);
        self.evaluated.generation = None;
    }

    /// Undo the latest committed transaction and return the updated generation.
    pub fn undo(&mut self) -> Result<u64, DomainError> {
        self.evaluated.changes += 1;
        let generation = self.history.undo()?;
        if let Some(label) = self.undo_labels.pop() {
            self.redo_labels.push(label);
        }
        Ok(generation)
    }

    /// Drop the undone changes. The document and its undo steps stay.
    pub(crate) fn forget_redo(&mut self) {
        self.history.forget_redo();
        self.redo_labels.clear();
    }

    /// Redo the latest undone transaction and return the updated generation.
    pub fn redo(&mut self) -> Result<u64, DomainError> {
        self.evaluated.changes += 1;
        let generation = self.history.redo()?;
        if let Some(label) = self.redo_labels.pop() {
            self.undo_labels.push(label);
        }
        Ok(generation)
    }
}
