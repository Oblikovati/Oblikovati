// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for `normalize_edit_scalars` explicit enum-slot gating.
use super::*;
use oblikovati_api::wire::ScalarEdit;
use oblikovati_foundation::DocumentId;

fn test_doc() -> PartDocument {
    PartDocument::new(DocumentId::new(1).unwrap(), "Test")
}

fn edit_req(index: i64, value: &str) -> EditFeatureArgs {
    EditFeatureArgs {
        id: 1,
        scalars: Some(vec![ScalarEdit {
            index,
            value: value.to_owned(),
        }]),
        repick: None,
        args: Default::default(),
    }
}

#[test]
fn numeric_unitless_slot_rejects_undefined_parameter_reference() {
    let doc = test_doc();
    let count_scalar = scalar(0, "Pattern Count", "ul", 3.0);
    let slots = [ScalarEditSlot {
        scalar: &count_scalar,
        allowed_tokens: &[],
    }];
    let mut req = edit_req(0, "my_count");

    let err = normalize_edit_scalars(&doc, &slots, &mut req)
        .expect_err("undefined parameter on numeric ul slot must fail");
    assert!(
        matches!(err, DomainError::Validation { .. }),
        "expected Validation error, got {err:?}"
    );
}

#[test]
fn enum_declared_slot_accepts_alphanumeric_continuity_tokens() {
    let doc = test_doc();
    let continuity = scalar(0, "Continuity", "ul", 0.0);
    let slots = [ScalarEditSlot {
        scalar: &continuity,
        allowed_tokens: &["g0", "g1", "g2"],
    }];

    for token in ["g0", "g1", "g2", "G1"] {
        let mut req = edit_req(0, token);
        normalize_edit_scalars(&doc, &slots, &mut req)
            .unwrap_or_else(|e| panic!("expected enum token {token:?} to succeed, got {e:?}"));
        assert_eq!(req.scalars.as_ref().unwrap()[0].value, token);
    }
}

#[test]
fn enum_declared_slot_rejects_invalid_token() {
    let doc = test_doc();
    let continuity = scalar(0, "Continuity", "ul", 0.0);
    let slots = [ScalarEditSlot {
        scalar: &continuity,
        allowed_tokens: &["g0", "g1", "g2"],
    }];

    for bad in ["g9", "bogus", "my_count"] {
        let mut req = edit_req(0, bad);
        let err = normalize_edit_scalars(&doc, &slots, &mut req)
            .expect_err(&format!("invalid enum token {bad:?} must fail"));
        assert!(
            matches!(err, DomainError::Validation { .. }),
            "expected Validation error for {bad:?}, got {err:?}"
        );
    }
}
