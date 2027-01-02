// SPDX-License-Identifier: GPL-2.0-only

use crate::{
    Document, DocumentBase, DocumentGuid, DocumentId, DocumentKind, DomainError, EditHistory,
    ParameterId,
};
use oblikovati_api::types::{
    DOCUMENT_ASSEMBLY, DOCUMENT_DRAWING, DOCUMENT_PART, DOCUMENT_PRESENTATION, DocumentType,
};

#[derive(Clone, Debug)]
struct TestPartDoc {
    base: DocumentBase,
    feature_count: u32,
    /// A reservation that the document keeps outside its base.
    given_names: u32,
}

impl Document for TestPartDoc {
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
        if !changed.is_empty() {
            self.base.mark_dirty();
        }
        Ok(())
    }

    fn keep_reservations_of(&mut self, live: &Self) {
        self.given_names = self.given_names.max(live.given_names);
    }
}

#[test]
fn document_kind_maps_all_wire_values_and_rejects_unknown() {
    for (kind, wire) in [
        (DocumentKind::Part, DOCUMENT_PART),
        (DocumentKind::Assembly, DOCUMENT_ASSEMBLY),
        (DocumentKind::Drawing, DOCUMENT_DRAWING),
        (DocumentKind::Presentation, DOCUMENT_PRESENTATION),
    ] {
        assert_eq!(kind.to_wire(), wire);
        assert_eq!(DocumentKind::from_wire(wire).unwrap(), kind);
        let json = serde_json::to_string(&kind).unwrap();
        assert_eq!(serde_json::from_str::<DocumentKind>(&json).unwrap(), kind);
    }
    let err = DocumentKind::from_wire(DocumentType(99)).unwrap_err();
    assert!(err.to_string().contains("documentType 99"));
}

#[test]
fn edit_history_supports_transactions_undo_redo_checkpoints_and_monotonic_ids() {
    let mut base = DocumentBase::new(DocumentId::new(42).unwrap(), "Bracket");
    let guid: DocumentGuid = "11111111-2222-3333-4444-555555555555".parse().unwrap();
    base.set_guid(guid);
    assert_eq!(base.id().raw(), 42);
    assert_eq!(base.guid(), Some(guid));
    assert!(!base.is_dirty());
    base.metadata_mut().sub_type = "sheet-metal".into();
    assert!(base.is_dirty());
    base.mark_clean();
    assert!(!base.is_dirty());

    let mut history = EditHistory::new(
        TestPartDoc {
            base,
            feature_count: 0,
            given_names: 0,
        },
        2,
    );
    assert!(!history.can_undo() && !history.can_redo());
    assert!(history.commit().is_err());
    assert!(history.rollback().is_err());
    assert!(history.undo().is_err());
    assert!(history.redo().is_err());

    let cp0 = history.checkpoint().unwrap();

    // Commit edit 1 with recipe ID reservation.
    let doc = history.begin_transaction().unwrap();
    assert_eq!(doc.base_mut().reservations_mut().allocate().unwrap(), 1);
    doc.feature_count = 1;
    assert!(history.begin_transaction().is_err());
    assert!(history.undo().is_err());
    assert_eq!(history.commit().unwrap(), 1);
    assert_eq!(history.generation(), 1);

    // Rollback edit 2 must NOT rewind reserved recipe ID 2.
    let doc = history.begin_transaction().unwrap();
    assert_eq!(doc.base_mut().reservations_mut().allocate().unwrap(), 2);
    doc.feature_count = 99;
    history.rollback().unwrap();
    assert_eq!(history.current().feature_count, 1);
    assert_eq!(history.current().base().reservations().high_water(), 2);

    // Undo and redo preserve high-water mark 2.
    assert_eq!(history.undo().unwrap(), 2);
    assert_eq!(history.current().feature_count, 0);
    assert_eq!(history.current().base().reservations().high_water(), 2);
    assert!(history.can_redo());
    assert_eq!(history.redo().unwrap(), 3);
    assert_eq!(history.current().feature_count, 1);

    // Bounded depth evicts oldest undo entry cleanly.
    for next in [2, 3] {
        let doc = history.begin_transaction().unwrap();
        doc.feature_count = next;
        history.commit().unwrap();
    }
    assert_eq!(history.current().feature_count, 3);

    // Restore checkpoint preserves high-water mark and advances generation.
    history.restore_checkpoint(cp0).unwrap();
    assert_eq!(history.current().feature_count, 0);
    assert_eq!(history.current().base().reservations().high_water(), 2);
}

/// A cancelled inspection after an undo leaves no redo (pattern-circular-08).
#[test]
fn a_forgotten_redo_keeps_the_document_and_its_undo_steps() {
    let base = DocumentBase::new(DocumentId::new(1).unwrap(), "Bracket");
    let first = TestPartDoc {
        base,
        feature_count: 0,
        given_names: 0,
    };
    let mut history = EditHistory::new(first, 4);
    for count in [1, 2] {
        history.begin_transaction().unwrap().feature_count = count;
        history.commit().unwrap();
    }
    history.undo().unwrap();
    history.forget_redo();
    assert!(!history.can_redo() && history.can_undo());
    assert_eq!(history.current().feature_count, 1);
}

#[test]
fn a_smaller_depth_removes_the_oldest_undo_steps() {
    let base = DocumentBase::new(DocumentId::new(1).unwrap(), "Bracket");
    let first = TestPartDoc {
        base,
        feature_count: 0,
        given_names: 0,
    };
    let mut history = EditHistory::new(first, 4);
    for count in 1..=6 {
        history.begin_transaction().unwrap().feature_count = count;
        history.commit().unwrap();
    }
    assert_eq!(history.undo_count(), 4);
    history.set_max_depth(2);
    assert_eq!(history.undo_count(), 2);
    history.undo().unwrap();
    history.undo().unwrap();
    assert!(!history.can_undo());
    assert_eq!(history.current().feature_count, 4);
}

/// A dimension name was free again after an undo (dimension-settings-18, #4430).
#[test]
fn each_way_back_keeps_the_reservations_of_the_document() {
    let base = DocumentBase::new(DocumentId::new(1).unwrap(), "Bracket");
    let first = TestPartDoc {
        base,
        feature_count: 0,
        given_names: 0,
    };
    let mut history = EditHistory::new(first, 4);
    let start = history.checkpoint().unwrap();
    history.begin_transaction().unwrap().given_names = 1;
    history.commit().unwrap();
    history.undo().unwrap();
    assert_eq!(history.current().given_names, 1, "undo");
    history.redo().unwrap();
    history.begin_transaction().unwrap().given_names = 2;
    history.rollback().unwrap();
    assert_eq!(history.current().given_names, 2, "rollback");
    history.undo().unwrap();
    history.redo().unwrap();
    assert_eq!(history.current().given_names, 2, "redo");
    history.restore_checkpoint(start).unwrap();
    assert_eq!(history.current().given_names, 2, "checkpoint");
}
