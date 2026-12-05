// SPDX-License-Identifier: GPL-2.0-only
//! Shared base `Document` contract, metadata, package section map, and generic `EditHistory<D>`.

use crate::{
    diagnostics::DomainError,
    ids::{DocumentId, ParameterId, RecipeIdAllocator},
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Document type discriminant matching Oblikovati wire codes.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub enum DocumentKind {
    Part,
    Assembly,
    Drawing,
    Presentation,
}

impl DocumentKind {
    pub const fn wire_code(self) -> u32 {
        match self {
            Self::Part => 1,
            Self::Assembly => 2,
            Self::Drawing => 3,
            Self::Presentation => 4,
        }
    }

    pub fn from_wire_code(code: u32) -> Result<Self, DomainError> {
        match code {
            1 => Ok(Self::Part),
            2 => Ok(Self::Assembly),
            3 => Ok(Self::Drawing),
            4 => Ok(Self::Presentation),
            _ => Err(DomainError::InvalidId {
                kind: "DocumentKind",
                value: code.to_string(),
                expected: "1 (Part), 2 (Assembly), 3 (Drawing), or 4 (Presentation)",
            }),
        }
    }
}

/// Typed property or attribute value stored in document metadata.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum PropertyValue {
    Text(String),
    Integer(i64),
    Real(f64),
    Bool(bool),
    Bytes(Vec<u8>),
}

/// Generic document metadata owned by `DocumentBase` across all document kinds.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DocumentMetadata {
    pub properties: BTreeMap<String, PropertyValue>,
    pub attributes: BTreeMap<String, BTreeMap<String, PropertyValue>>,
    pub attachments: BTreeMap<String, Vec<u8>>,
    pub interests: BTreeMap<String, String>,
    pub resources: BTreeMap<String, Vec<u8>>,
}

/// Encapsulated base state composed by every Aggregate Root (`PartDocument`,
/// `AssemblyDocument`, `DrawingDocument`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DocumentBase {
    id: DocumentId,
    display_name: String,
    metadata: DocumentMetadata,
    dirty: bool,
    generation: u64,
    allocator: RecipeIdAllocator,
}

impl DocumentBase {
    pub fn new(id: DocumentId, display_name: impl Into<String>) -> Self {
        Self {
            id,
            display_name: display_name.into(),
            metadata: DocumentMetadata::default(),
            dirty: false,
            generation: 0,
            allocator: RecipeIdAllocator::new(),
        }
    }

    pub const fn id(&self) -> DocumentId {
        self.id
    }

    pub fn display_name(&self) -> &str {
        &self.display_name
    }

    pub fn set_display_name(&mut self, name: impl Into<String>) {
        self.display_name = name.into();
        self.dirty = true;
    }

    pub fn metadata(&self) -> &DocumentMetadata {
        &self.metadata
    }

    pub fn metadata_mut(&mut self) -> &mut DocumentMetadata {
        self.dirty = true;
        &mut self.metadata
    }

    pub const fn is_dirty(&self) -> bool {
        self.dirty
    }

    pub fn mark_dirty(&mut self) {
        self.dirty = true;
    }

    pub fn mark_clean(&mut self) {
        self.dirty = false;
    }

    pub const fn generation(&self) -> u64 {
        self.generation
    }

    pub fn bump_generation(&mut self) -> u64 {
        self.generation = self.generation.saturating_add(1);
        self.dirty = true;
        self.generation
    }

    pub fn allocator(&self) -> &RecipeIdAllocator {
        &self.allocator
    }

    pub fn allocator_mut(&mut self) -> &mut RecipeIdAllocator {
        &mut self.allocator
    }
}

/// Format-agnostic package sections exchanged between `Document` codecs and `oblikovati-storage`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RawPackageSections {
    pub schema_version: u32,
    pub document_kind: DocumentKind,
    pub display_name: String,
    pub sections: BTreeMap<String, String>,
    pub streams: BTreeMap<String, Vec<u8>>,
}

impl RawPackageSections {
    pub fn new(
        schema_version: u32,
        document_kind: DocumentKind,
        display_name: impl Into<String>,
    ) -> Self {
        Self {
            schema_version,
            document_kind,
            display_name: display_name.into(),
            sections: BTreeMap::new(),
            streams: BTreeMap::new(),
        }
    }
}

/// Polymorphic contract implemented by every document Aggregate Root.
pub trait Document: Clone + Sized {
    fn kind(&self) -> DocumentKind;
    fn base(&self) -> &DocumentBase;
    fn base_mut(&mut self) -> &mut DocumentBase;
    fn on_parameters_changed(&mut self, changed: &[ParameterId]) -> Result<(), DomainError>;
    fn encode_package(&self) -> Result<RawPackageSections, DomainError>;
    fn decode_package(id: DocumentId, sections: &RawPackageSections) -> Result<Self, DomainError>;
}

/// Named record describing one committed edit transaction in `EditHistory`.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct EditTransaction {
    pub label: String,
    pub generation: u64,
}

/// Saved checkpoint marker inside `EditHistory`.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct HistoryCheckpoint {
    pub generation: u64,
    pub undo_depth: usize,
}

/// Generic transactional snapshot history providing Undo, Redo, and checkpoints
/// for any `Document` Aggregate Root.
#[derive(Clone, Debug)]
pub struct EditHistory<D: Document> {
    current: D,
    undo_stack: Vec<(EditTransaction, D)>,
    redo_stack: Vec<(EditTransaction, D)>,
    max_depth: usize,
}

impl<D: Document> EditHistory<D> {
    pub fn new(initial: D) -> Self {
        Self {
            current: initial,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            max_depth: 256,
        }
    }

    pub fn with_max_depth(mut self, max_depth: usize) -> Self {
        self.max_depth = max_depth.max(1);
        self
    }

    pub fn current(&self) -> &D {
        &self.current
    }

    pub fn can_undo(&self) -> bool {
        !self.undo_stack.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo_stack.is_empty()
    }

    pub fn undo_labels(&self) -> Vec<&str> {
        self.undo_stack
            .iter()
            .map(|(tx, _)| tx.label.as_str())
            .collect()
    }

    pub fn checkpoint(&self) -> HistoryCheckpoint {
        HistoryCheckpoint {
            generation: self.current.base().generation(),
            undo_depth: self.undo_stack.len(),
        }
    }

    /// Execute an atomic edit transaction; returning `Err` leaves the live document untouched.
    pub fn transact<F, R>(&mut self, label: impl Into<String>, edit: F) -> Result<R, DomainError>
    where
        F: FnOnce(&mut D) -> Result<R, DomainError>,
    {
        let mut candidate = self.current.clone();
        let output = edit(&mut candidate)?;
        let generation = candidate.base_mut().bump_generation();
        let previous = std::mem::replace(&mut self.current, candidate);
        self.undo_stack.push((
            EditTransaction {
                label: label.into(),
                generation,
            },
            previous,
        ));
        if self.undo_stack.len() > self.max_depth {
            self.undo_stack.remove(0);
        }
        self.redo_stack.clear();
        Ok(output)
    }

    /// Undo the most recent transaction, restoring the prior snapshot.
    pub fn undo(&mut self) -> Result<EditTransaction, DomainError> {
        let (tx, prior) = self
            .undo_stack
            .pop()
            .ok_or_else(|| DomainError::invariant("EditHistory::undo", "undo stack is empty"))?;
        let replaced = std::mem::replace(&mut self.current, prior);
        self.redo_stack.push((tx.clone(), replaced));
        Ok(tx)
    }

    /// Redo the most recently undone transaction.
    pub fn redo(&mut self) -> Result<EditTransaction, DomainError> {
        let (tx, next) = self
            .redo_stack
            .pop()
            .ok_or_else(|| DomainError::invariant("EditHistory::redo", "redo stack is empty"))?;
        let replaced = std::mem::replace(&mut self.current, next);
        self.undo_stack.push((tx.clone(), replaced));
        Ok(tx)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone, Debug, PartialEq)]
    struct StubDoc {
        base: DocumentBase,
        notes: Vec<String>,
        invalidated_params: Vec<ParameterId>,
    }

    impl Document for StubDoc {
        fn kind(&self) -> DocumentKind {
            DocumentKind::Part
        }
        fn base(&self) -> &DocumentBase {
            &self.base
        }
        fn base_mut(&mut self) -> &mut DocumentBase {
            &mut self.base
        }
        fn on_parameters_changed(&mut self, changed: &[ParameterId]) -> Result<(), DomainError> {
            self.invalidated_params.extend_from_slice(changed);
            Ok(())
        }
        fn encode_package(&self) -> Result<RawPackageSections, DomainError> {
            let mut raw = RawPackageSections::new(3, self.kind(), self.base.display_name());
            raw.sections.insert("notes".into(), self.notes.join("\n"));
            Ok(raw)
        }
        fn decode_package(id: DocumentId, raw: &RawPackageSections) -> Result<Self, DomainError> {
            let notes = raw
                .sections
                .get("notes")
                .map(|s| s.lines().map(str::to_owned).collect())
                .unwrap_or_default();
            Ok(Self {
                base: DocumentBase::new(id, raw.display_name.clone()),
                notes,
                invalidated_params: Vec::new(),
            })
        }
    }

    #[test]
    fn document_kind_wire_codes_round_trip() {
        for kind in [
            DocumentKind::Part,
            DocumentKind::Assembly,
            DocumentKind::Drawing,
            DocumentKind::Presentation,
        ] {
            assert_eq!(
                DocumentKind::from_wire_code(kind.wire_code()).unwrap(),
                kind
            );
        }
        assert!(DocumentKind::from_wire_code(99).is_err());
    }

    #[test]
    fn edit_history_commits_aborts_undoes_and_redoes_cleanly() {
        let doc = StubDoc {
            base: DocumentBase::new(DocumentId::try_new(1).unwrap(), "Part1"),
            notes: vec![],
            invalidated_params: vec![],
        };
        let mut history = EditHistory::new(doc).with_max_depth(2);
        let cp = history.checkpoint();
        assert_eq!(cp.generation, 0);
        assert!(history.undo().is_err());
        assert!(history.redo().is_err());

        history
            .transact("Add note", |d| {
                d.notes.push("first".into());
                d.base_mut()
                    .metadata_mut()
                    .properties
                    .insert("Author".into(), PropertyValue::Text("CAD".into()));
                Ok(())
            })
            .unwrap();
        assert_eq!(history.current().base().generation(), 1);
        assert!(history.current().base().is_dirty());
        assert_eq!(history.undo_labels(), vec!["Add note"]);

        // Failed transaction must leave state untouched.
        let failed = history.transact::<_, ()>("Bad edit", |d| {
            d.notes.push("corrupt".into());
            Err(DomainError::invariant("notes", "rejected"))
        });
        assert!(failed.is_err());
        assert_eq!(history.current().notes, vec!["first"]);
        assert_eq!(history.current().base().generation(), 1);

        let undone = history.undo().unwrap();
        assert_eq!(undone.label, "Add note");
        assert!(history.current().notes.is_empty());
        assert!(history.can_redo());

        let redone = history.redo().unwrap();
        assert_eq!(redone.label, "Add note");
        assert_eq!(history.current().notes, vec!["first"]);

        // Max depth eviction keeps newest 2 transactions.
        history
            .transact("Second", |d| {
                d.notes.push("2".into());
                Ok(())
            })
            .unwrap();
        history
            .transact("Third", |d| {
                d.notes.push("3".into());
                Ok(())
            })
            .unwrap();
        assert_eq!(history.undo_labels(), vec!["Second", "Third"]);
    }
}
