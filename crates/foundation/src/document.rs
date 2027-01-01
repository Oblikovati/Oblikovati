// SPDX-License-Identifier: GPL-2.0-only
//! Shared base `Document` contract, generic metadata, and transactional `EditHistory<D>`.

use crate::{
    allocation::RecipeIdAllocator,
    attachment::DocumentAttachments,
    attribute::DocumentAttributes,
    diagnostics::DomainError,
    guid::DocumentGuid,
    ids::{DocumentId, ParameterId},
    interest::DocumentInterests,
    named_view::NamedViews,
    property::DocumentProperties,
    resource::DocumentResource,
};
use oblikovati_api::types::{
    DOCUMENT_ASSEMBLY, DOCUMENT_DRAWING, DOCUMENT_PART, DOCUMENT_PRESENTATION, DocumentType,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Canonical CAD document kind mapped directly to `oblikovati-api` wire `DocumentType`.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub enum DocumentKind {
    Part,
    Assembly,
    Drawing,
    Presentation,
}

impl DocumentKind {
    /// Convert to the canonical `oblikovati_api::types::DocumentType` wire value.
    pub const fn to_wire(self) -> DocumentType {
        match self {
            Self::Part => DOCUMENT_PART,
            Self::Assembly => DOCUMENT_ASSEMBLY,
            Self::Drawing => DOCUMENT_DRAWING,
            Self::Presentation => DOCUMENT_PRESENTATION,
        }
    }

    /// Decode from an `oblikovati_api::types::DocumentType` wire value.
    pub fn from_wire(wire: DocumentType) -> Result<Self, DomainError> {
        match wire {
            DOCUMENT_PART => Ok(Self::Part),
            DOCUMENT_ASSEMBLY => Ok(Self::Assembly),
            DOCUMENT_DRAWING => Ok(Self::Drawing),
            DOCUMENT_PRESENTATION => Ok(Self::Presentation),
            other => Err(DomainError::InvalidDocumentKind {
                wire_value: other.0,
            }),
        }
    }
}

/// Generic metadata owned by every CAD document independently of domain recipes.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DocumentMetadata {
    pub display_name: String,
    pub sub_type: String,
    pub properties: DocumentProperties,
    pub attributes: DocumentAttributes,
    pub attachments: DocumentAttachments,
    pub interests: DocumentInterests,
    /// The cameras that the user keeps under a name.
    pub named_views: NamedViews,
    pub resources: BTreeMap<String, DocumentResource>,
}

/// Common base state shared by every [`Document`] aggregate root.
#[derive(Debug)]
pub struct DocumentBase {
    id: DocumentId,
    guid: Option<DocumentGuid>,
    metadata: DocumentMetadata,
    dirty: bool,
    reservations: RecipeIdAllocator,
}

impl Clone for DocumentBase {
    fn clone(&self) -> Self {
        let high_water = self.reservations.high_water();
        let reservations = RecipeIdAllocator::restore(Some(high_water), &[])
            .expect("saved high-water mark restores cleanly");
        Self {
            id: self.id,
            guid: self.guid,
            metadata: self.metadata.clone(),
            dirty: self.dirty,
            reservations,
        }
    }
}

impl DocumentBase {
    /// Create a fresh document base with the given typed ID and display name.
    pub fn new(id: DocumentId, display_name: impl Into<String>) -> Self {
        let metadata = DocumentMetadata {
            display_name: display_name.into(),
            ..DocumentMetadata::default()
        };
        Self {
            id,
            guid: None,
            metadata,
            dirty: false,
            reservations: RecipeIdAllocator::default(),
        }
    }

    /// Return the document's session-scoped identifier.
    pub const fn id(&self) -> DocumentId {
        self.id
    }

    /// Give the document the identifier under which its owner keeps it.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::{DocumentBase, DocumentId};
    /// let mut base = DocumentBase::new(DocumentId::new(1).unwrap(), "Part1");
    /// base.set_id(DocumentId::new(2).unwrap());
    /// assert_eq!(base.id().raw(), 2);
    /// ```
    pub const fn set_id(&mut self, id: DocumentId) {
        self.id = id;
    }

    /// Return the document's persistent GUID, if one has been assigned.
    pub const fn guid(&self) -> Option<DocumentGuid> {
        self.guid
    }

    /// Assign the document's persistent GUID.
    pub fn set_guid(&mut self, guid: DocumentGuid) {
        self.guid = Some(guid);
    }

    /// Borrow the document's generic metadata.
    pub fn metadata(&self) -> &DocumentMetadata {
        &self.metadata
    }

    /// Borrow the document's generic metadata mutably and mark the document dirty.
    pub fn metadata_mut(&mut self) -> &mut DocumentMetadata {
        self.dirty = true;
        &mut self.metadata
    }

    /// Report whether the document has unsaved modifications.
    pub const fn is_dirty(&self) -> bool {
        self.dirty
    }

    /// Mark the document as having unsaved modifications.
    pub fn mark_dirty(&mut self) {
        self.dirty = true;
    }

    /// Clear the document's unsaved-modifications flag.
    pub fn mark_clean(&mut self) {
        self.dirty = false;
    }

    /// Borrow the monotonic recipe ID allocator for this document.
    pub fn reservations(&self) -> &RecipeIdAllocator {
        &self.reservations
    }

    /// Borrow the monotonic recipe ID allocator mutably.
    pub fn reservations_mut(&mut self) -> &mut RecipeIdAllocator {
        &mut self.reservations
    }
}

/// Polymorphic document aggregate contract implemented by Part, Assembly, and Drawing contexts.
pub trait Document: Clone + Sized {
    fn kind(&self) -> DocumentKind;
    fn base(&self) -> &DocumentBase;
    fn base_mut(&mut self) -> &mut DocumentBase;
    fn on_parameters_changed(&mut self, changed: &[ParameterId]) -> Result<(), DomainError>;

    /// Keep the names and numbers that `live` already gave, when the history puts this snapshot
    /// in its place. The recipe ids of [`DocumentBase`] are kept already; a document with more
    /// reservations adds them here.
    ///
    /// # Example
    /// `snapshot.keep_reservations_of(&live);`
    fn keep_reservations_of(&mut self, _live: &Self) {}
}

/// Opaque identifier of a named rollback checkpoint inside [`EditHistory`].
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct CheckpointId(u64);

/// Transactional snapshot history with undo, redo, and checkpoints.
/// Never rewinds `DocumentBase::reservations` high-water marks across undo/rollback.
#[derive(Debug)]
pub struct EditHistory<D: Document> {
    current: D,
    undo_stack: Vec<D>,
    redo_stack: Vec<D>,
    pending_before: Option<D>,
    checkpoints: BTreeMap<CheckpointId, D>,
    next_checkpoint: u64,
    generation: u64,
    max_depth: usize,
}

impl<D: Document> EditHistory<D> {
    /// Create a transactional edit history with bounded undo depth (`>= 1`).
    pub fn new(initial: D, max_depth: usize) -> Self {
        Self {
            current: initial,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            pending_before: None,
            checkpoints: BTreeMap::new(),
            next_checkpoint: 1,
            generation: 0,
            max_depth: max_depth.max(1),
        }
    }

    /// Borrow the current document snapshot.
    pub fn current(&self) -> &D {
        &self.current
    }

    /// Return the monotonically increasing committed edit generation.
    pub const fn generation(&self) -> u64 {
        self.generation
    }

    /// Change how many transactions can be undone. The oldest ones go away first.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::{Document, EditHistory};
    /// fn keep_ten<D: Document>(history: &mut EditHistory<D>) {
    ///     history.set_max_depth(10);
    ///     assert!(history.undo_count() <= 10);
    /// }
    /// ```
    pub fn set_max_depth(&mut self, max_depth: usize) {
        self.max_depth = max_depth.max(1);
        self.drop_oldest();
    }

    /// The number of committed transactions that can be undone.
    pub fn undo_count(&self) -> usize {
        self.undo_stack.len()
    }

    /// Report whether at least one committed transaction can be undone.
    pub fn can_undo(&self) -> bool {
        !self.undo_stack.is_empty()
    }

    /// Report whether at least one undone transaction can be redone.
    pub fn can_redo(&self) -> bool {
        !self.redo_stack.is_empty()
    }

    /// Drop the undone transactions, because the user started different work after the undo.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::{Document, EditHistory};
    /// fn start_other_work<D: Document>(history: &mut EditHistory<D>) {
    ///     history.forget_redo();
    ///     assert!(!history.can_redo());
    /// }
    /// ```
    pub fn forget_redo(&mut self) {
        self.redo_stack.clear();
    }

    /// Begin a mutable edit transaction; nested transactions are refused explicitly.
    pub fn begin_transaction(&mut self) -> Result<&mut D, DomainError> {
        if self.pending_before.is_some() {
            return Err(DomainError::History {
                operation: "begin_transaction",
                detail: "a transaction is already open".into(),
            });
        }
        self.pending_before = Some(self.current.clone());
        Ok(&mut self.current)
    }

    /// Borrow the staged document inside an already-open transaction.
    pub fn active_transaction_mut(&mut self) -> Result<&mut D, DomainError> {
        if self.pending_before.is_none() {
            return Err(DomainError::History {
                operation: "active_transaction_mut",
                detail: "no open transaction".into(),
            });
        }
        Ok(&mut self.current)
    }

    /// Apply an evaluation-derived synchronization in place without pushing an undo record,
    /// clearing redo history, or advancing the authored generation.
    pub fn sync_derived_in_place(&mut self, f: impl FnOnce(&mut D)) {
        f(&mut self.current);
    }

    /// Commit the open transaction as one undo record and advance evaluation generation.
    pub fn commit(&mut self) -> Result<u64, DomainError> {
        let Some(before) = self.pending_before.take() else {
            return Err(DomainError::History {
                operation: "commit",
                detail: "no open transaction to commit".into(),
            });
        };
        self.push_undo(before);
        self.redo_stack.clear();
        self.generation += 1;
        Ok(self.generation)
    }

    /// Abort the open transaction, restoring state while preserving monotonic ID reservations.
    pub fn rollback(&mut self) -> Result<(), DomainError> {
        let Some(mut before) = self.pending_before.take() else {
            return Err(DomainError::History {
                operation: "rollback",
                detail: "no open transaction to roll back".into(),
            });
        };
        preserve_high_water(&self.current, &mut before);
        self.current = before;
        Ok(())
    }

    /// Undo the latest committed transaction while preserving monotonic ID reservations.
    pub fn undo(&mut self) -> Result<u64, DomainError> {
        self.ensure_no_open_transaction("undo")?;
        let Some(mut previous) = self.undo_stack.pop() else {
            return Err(DomainError::History {
                operation: "undo",
                detail: "undo stack is empty".into(),
            });
        };
        preserve_high_water(&self.current, &mut previous);
        let replaced = std::mem::replace(&mut self.current, previous);
        self.redo_stack.push(replaced);
        self.generation += 1;
        Ok(self.generation)
    }

    /// Redo the latest undone transaction while preserving monotonic ID reservations.
    pub fn redo(&mut self) -> Result<u64, DomainError> {
        self.ensure_no_open_transaction("redo")?;
        let Some(mut next) = self.redo_stack.pop() else {
            return Err(DomainError::History {
                operation: "redo",
                detail: "redo stack is empty".into(),
            });
        };
        preserve_high_water(&self.current, &mut next);
        let replaced = std::mem::replace(&mut self.current, next);
        self.push_undo(replaced);
        self.generation += 1;
        Ok(self.generation)
    }

    /// Capture a named rollback checkpoint outside the linear undo stack.
    pub fn checkpoint(&mut self) -> Result<CheckpointId, DomainError> {
        self.ensure_no_open_transaction("checkpoint")?;
        let id = CheckpointId(self.next_checkpoint);
        self.next_checkpoint += 1;
        self.checkpoints.insert(id, self.current.clone());
        Ok(id)
    }

    /// Restore a previously captured checkpoint while preserving monotonic ID reservations.
    pub fn restore_checkpoint(&mut self, id: CheckpointId) -> Result<u64, DomainError> {
        self.ensure_no_open_transaction("restore_checkpoint")?;
        let Some(mut snapshot) = self.checkpoints.get(&id).cloned() else {
            return Err(DomainError::History {
                operation: "restore_checkpoint",
                detail: format!("unknown checkpoint {}", id.0),
            });
        };
        preserve_high_water(&self.current, &mut snapshot);
        let replaced = std::mem::replace(&mut self.current, snapshot);
        self.push_undo(replaced);
        self.redo_stack.clear();
        self.generation += 1;
        Ok(self.generation)
    }

    fn push_undo(&mut self, snapshot: D) {
        self.undo_stack.push(snapshot);
        self.drop_oldest();
    }

    fn drop_oldest(&mut self) {
        let extra = self.undo_stack.len().saturating_sub(self.max_depth);
        self.undo_stack.drain(..extra);
    }

    fn ensure_no_open_transaction(&self, op: &'static str) -> Result<(), DomainError> {
        if self.pending_before.is_some() {
            return Err(DomainError::History {
                operation: op,
                detail: "cannot run while a transaction is open".into(),
            });
        }
        Ok(())
    }
}

fn preserve_high_water<D: Document>(live: &D, target: &mut D) {
    let live_hw = live.base().reservations().high_water();
    let target_hw = target.base().reservations().high_water();
    let max_hw = live_hw.max(target_hw);
    *target.base_mut().reservations_mut() =
        RecipeIdAllocator::restore(Some(max_hw), &[]).expect("high-water mark restores cleanly");
    target.keep_reservations_of(live);
}
