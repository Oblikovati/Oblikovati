// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use oblikovati_foundation::DatumFeatureId as FeatureId;
fn extrude(suppressed: bool) -> GuiBrowserFeature {
    GuiBrowserFeature {
        id: FeatureId(1),
        name: "Extrude1".into(),
        suppressed,
        extended: Some("New Solid, 20 mm".into()),
        kind: "Extrusion",
        perf_summary: None,
    }
}
#[test]
fn a_row_says_its_operation_and_depth_only_when_extended_names_are_on() {
    assert_eq!(feature_label(&extrude(false), false), "Extrude1");
    assert_eq!(
        feature_label(&extrude(false), true),
        "Extrude1 (New Solid, 20 mm)"
    );
    assert_eq!(
        feature_label(&extrude(true), false),
        "Extrude1 (suppressed)"
    );
}
