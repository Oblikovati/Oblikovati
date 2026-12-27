// SPDX-License-Identifier: GPL-2.0-only
//! The extended name of a feature tells its operation and its first size (#4404).
use super::{
    PartFeatureSlice,
    test_args_fixture::Fixture,
    test_modify_fixture::{block, drilled_box, rod},
};
use serde_json::json;

/// The extended name of the last feature.
fn last_name(part: &Fixture) -> Option<String> {
    let last = part.doc.features().features().last().expect("a feature");
    PartFeatureSlice::extended_name(&part.doc, last.id())
}

#[test]
fn an_extrusion_tells_its_operation_and_its_depth() {
    assert_eq!(last_name(&rod()).as_deref(), Some("New Solid, 30 mm"));
}

#[test]
fn a_hole_tells_its_size_and_no_operation() {
    let name = last_name(&drilled_box()).expect("the size of the hole");
    assert_eq!(name, "6 mm");
}

#[test]
fn a_feature_without_a_size_has_no_extended_name() {
    let (mut part, top) = block();
    part.add(
        "finish",
        json!({ "faceRefs": [top], "type": "Heat Treatment" }),
    );
    assert_eq!(last_name(&part), None);
}
