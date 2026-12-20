// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for `blackbox::validate_existing_feature_kind` (#4304).

use super::blackbox::validate_existing_feature_kind;
use oblikovati_api::wire::featureargs;

#[test]
fn validate_existing_feature_kind_rejects_conflated_freeform_kinds() {
    let ok = validate_existing_feature_kind(
        "Patch1",
        featureargs::KIND_FREEFORM_PLANE,
        "freeform",
        Some(featureargs::KIND_FREEFORM_PLANE),
    );
    assert!(ok.is_ok(), "{ok:?}");
    let err = validate_existing_feature_kind(
        "Patch1",
        featureargs::KIND_FREEFORM_PLANE,
        "freeform",
        Some(featureargs::KIND_FREEFORM_BOX),
    )
    .unwrap_err();
    assert!(
        err.contains(featureargs::KIND_FREEFORM_BOX)
            && err.contains(featureargs::KIND_FREEFORM_PLANE),
        "{err}"
    );
}
