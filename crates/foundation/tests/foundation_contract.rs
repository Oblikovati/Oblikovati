// SPDX-License-Identifier: GPL-2.0-only
//! Tier-2 black-box integration tests for the `oblikovati-foundation` public facade.
#![allow(unused_crate_dependencies)]

use oblikovati_foundation::{
    BodyKey, Defect, Diagnostic, Dimension, Document, DocumentBase, DocumentId, DocumentKind,
    DomainError, EditHistory, FaceKey, FeatureId, ParameterId, ProvenanceRecord, Quantity,
    RecipeIdAllocator, ReferenceKey, Severity,
};

#[derive(Clone)]
struct DummyDocument {
    base: DocumentBase,
    revision: u32,
}

impl Document for DummyDocument {
    fn kind(&self) -> DocumentKind {
        DocumentKind::Assembly
    }
    fn base(&self) -> &DocumentBase {
        &self.base
    }
    fn base_mut(&mut self) -> &mut DocumentBase {
        &mut self.base
    }
    fn on_parameters_changed(&mut self, changed: &[ParameterId]) -> Result<(), DomainError> {
        self.revision += changed.len() as u32;
        Ok(())
    }
    fn encode_package(&self) -> Result<Vec<u8>, DomainError> {
        Ok(vec![self.revision as u8])
    }
    fn decode_package(bytes: &[u8]) -> Result<Self, DomainError> {
        let rev = *bytes.first().ok_or_else(|| DomainError::Validation {
            subject: "package".into(),
            expected: "at least 1 byte".into(),
        })?;
        Ok(Self {
            base: DocumentBase::new(DocumentId::new(1).unwrap(), "Asm"),
            revision: rev as u32,
        })
    }
}

#[test]
fn foundation_public_facade_round_trips_ids_quantities_and_history() {
    let doc_id = DocumentId::new(10).unwrap();
    let feat_id = FeatureId::new(20).unwrap();
    let body = BodyKey::decode_hex("01020304").unwrap();
    let face = FaceKey::new(vec![0xaa, 0xbb]).unwrap();
    let reference = ReferenceKey::decode_hex("cafe").unwrap();
    let prov = ProvenanceRecord::new(doc_id, feat_id, "side-face", reference).unwrap();
    assert_eq!(body.encode_hex(), "01020304");
    assert_eq!(face.encode_hex(), "aabb");
    assert_eq!(prov.feature, feat_id);

    let q = Quantity::new(10.0, Dimension::Length);
    assert_eq!(q.checked_add(q).unwrap().value, 20.0);

    let mut alloc = RecipeIdAllocator::default();
    assert_eq!(alloc.allocate().unwrap(), 1);

    let doc = DummyDocument {
        base: DocumentBase::new(doc_id, "Assembly1"),
        revision: 0,
    };
    let mut history = EditHistory::new(doc, 8);
    let tx = history.begin_transaction().unwrap();
    tx.on_parameters_changed(&[ParameterId::new(1).unwrap()])
        .unwrap();
    history.commit().unwrap();
    assert_eq!(history.current().revision, 1);
    assert_eq!(history.current().kind(), DocumentKind::Assembly);

    let diag = Diagnostic::new(Severity::Warning, "W01", "stale")
        .with_defect(Defect::new("W01", "Asm", "0", "1"));
    assert_eq!(diag.code, "W01");
}
