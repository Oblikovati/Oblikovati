// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for Thread wire argument validation (#4432).

use super::wire_add::require_nonnegative_offset;
use crate::{document::PartDocument, feature::work_geometry::DatumLength};
use oblikovati_foundation::DocumentId;

#[test]
fn offset_beyond_face_length_is_accepted_and_negative_is_rejected() {
    let doc = PartDocument::new(DocumentId::new(1).expect("doc id"), "ThreadOffset");
    assert!(require_nonnegative_offset(&doc, None).is_ok());
    assert!(require_nonnegative_offset(&doc, Some(DatumLength::Constant(0.0))).is_ok());
    assert!(require_nonnegative_offset(&doc, Some(DatumLength::Constant(9.9))).is_ok());
    assert!(require_nonnegative_offset(&doc, Some(DatumLength::Constant(-0.1))).is_err());
}
