// SPDX-License-Identifier: GPL-2.0-only
//! Tagged `OpenDocument` enum delegating uniform session operations across all four document kinds.

use crate::session::{DocumentSession, HistoryLabel, PresentationDocument};
use oblikovati_assembly::AssemblyDocument;
use oblikovati_assets::DocumentAssets;
use oblikovati_drawing::DrawingDocument;
use oblikovati_foundation::{
    Document, DocumentGuid, DocumentId, DocumentKind, DocumentMetadata, DomainError, FileIdentity,
};
use oblikovati_parameters::ParameterSheet;
use oblikovati_part::PartDocument;
use std::path::{Path, PathBuf};

/// Tagged enum of every open document session managed by [`crate::Workspace`].
#[derive(Debug)]
pub enum OpenDocument {
    Part(Box<DocumentSession<PartDocument>>),
    Assembly(Box<DocumentSession<AssemblyDocument>>),
    Drawing(Box<DocumentSession<DrawingDocument>>),
    Presentation(Box<DocumentSession<PresentationDocument>>),
}

macro_rules! delegate_ref {
    ($self:expr, $method:ident) => {
        match $self {
            Self::Part(s) => s.$method(),
            Self::Assembly(s) => s.$method(),
            Self::Drawing(s) => s.$method(),
            Self::Presentation(s) => s.$method(),
        }
    };
}

macro_rules! delegate_mut {
    ($self:expr, $method:ident $(, $arg:expr)*) => {
        match $self {
            Self::Part(s) => s.$method($($arg),*),
            Self::Assembly(s) => s.$method($($arg),*),
            Self::Drawing(s) => s.$method($($arg),*),
            Self::Presentation(s) => s.$method($($arg),*),
        }
    };
}

impl OpenDocument {
    /// Return the session-scoped identifier of this open document.
    ///
    /// # Example
    /// ```no_run
    /// # let document: oblikovati_workspace::OpenDocument = todo!();
    /// let _id = document.id();
    /// ```
    pub fn id(&self) -> DocumentId {
        delegate_ref!(self, id)
    }

    /// Return the document kind (`Part`, `Assembly`, `Drawing`, or `Presentation`).
    ///
    /// # Example
    /// ```no_run
    /// # let document: oblikovati_workspace::OpenDocument = todo!();
    /// let _kind = document.kind();
    /// ```
    pub fn kind(&self) -> DocumentKind {
        match self {
            Self::Part(_) => DocumentKind::Part,
            Self::Assembly(_) => DocumentKind::Assembly,
            Self::Drawing(_) => DocumentKind::Drawing,
            Self::Presentation(_) => DocumentKind::Presentation,
        }
    }

    /// Return the persistent internal GUID of this document.
    ///
    /// # Example
    /// ```no_run
    /// # let document: oblikovati_workspace::OpenDocument = todo!();
    /// let _guid = document.guid();
    /// ```
    pub fn guid(&self) -> DocumentGuid {
        delegate_ref!(self, guid)
    }

    /// Return the file identity metadata for this document.
    ///
    /// # Example
    /// ```no_run
    /// # let document: oblikovati_workspace::OpenDocument = todo!();
    /// let _identity = document.identity();
    /// ```
    pub fn identity(&self) -> &FileIdentity {
        delegate_ref!(self, identity)
    }

    /// Return the filesystem path if this document has been saved or loaded from disk.
    ///
    /// # Example
    /// ```no_run
    /// # let document: oblikovati_workspace::OpenDocument = todo!();
    /// let _path = document.path();
    /// ```
    pub fn path(&self) -> Option<&Path> {
        delegate_ref!(self, path)
    }

    /// Return the user-visible display name of this document.
    ///
    /// # Example
    /// ```no_run
    /// # let document: oblikovati_workspace::OpenDocument = todo!();
    /// let _name = document.display_name();
    /// ```
    pub fn display_name(&self) -> &str {
        delegate_ref!(self, display_name)
    }

    /// Return the monotonically increasing edit generation counter.
    ///
    /// # Example
    /// ```no_run
    /// # let document: oblikovati_workspace::OpenDocument = todo!();
    /// let _gen = document.generation();
    /// ```
    pub fn generation(&self) -> u64 {
        delegate_ref!(self, generation)
    }

    /// Return `true` when the document has unsaved edits relative to the last save.
    pub fn is_dirty(&self) -> bool {
        delegate_ref!(self, is_dirty)
    }

    /// Return `true` when the current generation has not yet been evaluated.
    pub fn requires_update(&self) -> bool {
        delegate_ref!(self, requires_update)
    }

    /// Mark the current edit generation as evaluated.
    pub fn mark_evaluated(&mut self) {
        delegate_mut!(self, mark_evaluated)
    }

    /// Return `true` when at least one committed edit can be undone.
    pub fn can_undo(&self) -> bool {
        delegate_ref!(self, can_undo)
    }

    pub(crate) fn set_undo_depth(&mut self, depth: usize) {
        delegate_mut!(self, set_undo_depth, depth)
    }

    /// Return `true` when at least one undone edit can be redone.
    pub fn can_redo(&self) -> bool {
        delegate_ref!(self, can_redo)
    }

    /// Return `true` while an explicit transaction is open on this document.
    pub fn in_transaction(&self) -> bool {
        delegate_ref!(self, in_transaction)
    }

    /// Undo the latest committed transaction and return the updated generation.
    pub fn undo(&mut self) -> Result<u64, DomainError> {
        delegate_mut!(self, undo)
    }

    /// Redo the latest undone transaction and return the updated generation.
    pub fn redo(&mut self) -> Result<u64, DomainError> {
        delegate_mut!(self, redo)
    }

    /// Commit the open transaction and return the new edit generation.
    pub fn commit(&mut self) -> Result<u64, DomainError> {
        delegate_mut!(self, commit)
    }

    /// Roll back the open transaction without advancing generation.
    pub fn rollback(&mut self) -> Result<(), DomainError> {
        delegate_mut!(self, rollback)
    }

    /// Record the saved filesystem path and identity and mark the current generation clean.
    pub fn adopt_saved(&mut self, path: PathBuf, identity: FileIdentity) {
        delegate_mut!(self, adopt_saved, path, identity)
    }

    /// Say that the content is not the content of the file at `path`.
    pub(crate) fn replace_file_content(&mut self, path: Option<PathBuf>) {
        delegate_mut!(self, replace_file_content, path)
    }

    /// Return the parameter sheet for documents that carry parameters.
    pub fn parameters(&self) -> Option<&ParameterSheet> {
        match self {
            Self::Part(s) => Some(s.document().parameters()),
            Self::Assembly(s) => Some(s.document().parameters()),
            Self::Drawing(_) => None,
            Self::Presentation(s) => Some(s.document().parameters()),
        }
    }

    /// Return the material and appearance asset library for documents that carry assets.
    pub fn assets(&self) -> Option<&DocumentAssets> {
        match self {
            Self::Part(s) => Some(s.document().assets()),
            Self::Assembly(s) => Some(s.document().assets()),
            Self::Drawing(_) => None,
            Self::Presentation(s) => Some(s.document().assets()),
        }
    }

    /// Borrow the underlying part session if this document is a part.
    pub fn as_part(&self) -> Option<&DocumentSession<PartDocument>> {
        match self {
            Self::Part(s) => Some(s),
            _ => None,
        }
    }

    /// Mutably borrow the underlying part session if this document is a part.
    pub fn as_part_mut(&mut self) -> Option<&mut DocumentSession<PartDocument>> {
        match self {
            Self::Part(s) => Some(s),
            _ => None,
        }
    }

    /// Borrow the underlying assembly session if this document is an assembly.
    pub fn as_assembly(&self) -> Option<&DocumentSession<AssemblyDocument>> {
        match self {
            Self::Assembly(s) => Some(s),
            _ => None,
        }
    }

    /// Mutably borrow the underlying assembly session if this document is an assembly.
    pub fn as_assembly_mut(&mut self) -> Option<&mut DocumentSession<AssemblyDocument>> {
        match self {
            Self::Assembly(s) => Some(s),
            _ => None,
        }
    }

    /// Borrow the underlying drawing session if this document is a drawing.
    pub fn as_drawing(&self) -> Option<&DocumentSession<DrawingDocument>> {
        match self {
            Self::Drawing(s) => Some(s),
            _ => None,
        }
    }

    /// Mutably borrow the underlying drawing session if this document is a drawing.
    pub fn as_drawing_mut(&mut self) -> Option<&mut DocumentSession<DrawingDocument>> {
        match self {
            Self::Drawing(s) => Some(s),
            _ => None,
        }
    }

    /// The type, the author, and the other facts of the document itself.
    ///
    /// # Example
    /// ```no_run
    /// # let document: oblikovati_workspace::OpenDocument = todo!();
    /// let sub_type = &document.metadata().sub_type;
    /// ```
    pub fn metadata(&self) -> &DocumentMetadata {
        match self {
            Self::Part(s) => s.document().base().metadata(),
            Self::Assembly(s) => s.document().base().metadata(),
            Self::Drawing(s) => s.document().base().metadata(),
            Self::Presentation(s) => s.document().base().metadata(),
        }
    }

    pub(crate) fn edit_metadata<R>(
        &mut self,
        label: &str,
        f: impl FnOnce(&mut DocumentMetadata) -> Result<R, DomainError>,
    ) -> Result<(R, Option<u64>), DomainError> {
        match self {
            Self::Part(s) => s.edit_atomic(label, |d| f(d.base_mut().metadata_mut())),
            Self::Assembly(s) => s.edit_atomic(label, |d| f(d.base_mut().metadata_mut())),
            Self::Drawing(s) => s.edit_atomic(label, |d| f(d.base_mut().metadata_mut())),
            Self::Presentation(s) => s.edit_atomic(label, |d| f(d.base_mut().metadata_mut())),
        }
    }

    /// Give a document that was made now its type, without an undo step.
    pub(crate) fn declare_sub_type(&mut self, sub_type: &str) {
        let sub_type = sub_type.to_owned();
        match self {
            Self::Part(s) => {
                s.sync_derived_in_place(|d| d.base_mut().metadata_mut().sub_type = sub_type)
            }
            Self::Assembly(s) => {
                s.sync_derived_in_place(|d| d.base_mut().metadata_mut().sub_type = sub_type)
            }
            Self::Drawing(s) => {
                s.sync_derived_in_place(|d| d.base_mut().metadata_mut().sub_type = sub_type)
            }
            Self::Presentation(s) => {
                s.sync_derived_in_place(|d| d.base_mut().metadata_mut().sub_type = sub_type)
            }
        }
    }

    pub(crate) fn set_display_name(&mut self, name: String) {
        delegate_mut!(self, set_display_name, name)
    }

    pub(crate) fn undo_labels(&self) -> &[HistoryLabel] {
        delegate_ref!(self, undo_labels)
    }

    pub(crate) fn redo_labels(&self) -> &[HistoryLabel] {
        delegate_ref!(self, redo_labels)
    }

    pub(crate) fn open_transaction_name(&self) -> Option<&str> {
        delegate_ref!(self, open_transaction_name)
    }

    pub(crate) fn next_change(&self) -> u64 {
        delegate_ref!(self, next_change)
    }
}
