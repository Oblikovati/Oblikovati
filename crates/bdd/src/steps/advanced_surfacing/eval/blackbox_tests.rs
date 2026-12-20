// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for `blackbox::validate_existing_feature_kind` (#4304).

use super::blackbox::validate_existing_feature_kind;
use oblikovati_api::wire::featureargs;

#[test]
fn validate_existing_feature_kind_rejects_conflated_freeform_kinds() {
    let plane = featureargs::KIND_FREEFORM_PLANE;
    let bx = featureargs::KIND_FREEFORM_BOX;
    assert!(validate_existing_feature_kind("Patch1", plane, "freeform", Some(plane)).is_ok());
    let err = validate_existing_feature_kind("Patch1", plane, "freeform", Some(bx)).unwrap_err();
    assert!(err.contains(bx) && err.contains(plane), "{err}");
    let ambig = validate_existing_feature_kind("Patch1", plane, "freeform", None).unwrap_err();
    assert!(
        ambig.contains("freeform") && ambig.contains(plane),
        "{ambig}"
    );
}
