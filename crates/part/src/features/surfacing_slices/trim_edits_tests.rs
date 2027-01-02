// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::features::{
    PartFeatureKind,
    test_args_fixture::{Fixture, fixture, identity_in, selected, typed},
};
use oblikovati_api::wire::METHOD_FEATURES_EDIT;

fn edit(part: &mut Fixture, id: &Value, args: Value) -> Result<Value, String> {
    part.request(METHOD_FEATURES_EDIT, &json!({ "id": id, "args": args }))
}

/// A flat surface from 0 to 6 cm with the part before the plane x = 2 cm.
fn trimmed() -> (Fixture, Value) {
    let mut part = fixture();
    let values = [
        ("base_plane", selected(["origin/plane/yz"])),
        ("distance", typed("20 mm")),
    ];
    let plane = identity_in(&part.panel(PartFeatureKind::WorkPlaneOffset, &values));
    part.add_surface(0.0, 0.0);
    let tool = format!("plane/{plane}");
    let made = part.add("trim", json!({ "toolRef": tool, "trimMode": "keepInside" }));
    (part, made["id"].clone())
}

#[test]
fn an_edit_changes_between_a_mode_and_pins() {
    let (mut part, id) = trimmed();
    let pins = json!([{ "uv": [0.9, 0.5], "action": "keep" }]);
    edit(&mut part, &id, json!({ "regionPins": pins })).unwrap();
    assert_eq!(part.span_x(), [2.0, 6.0]);
    let error = edit(&mut part, &id, json!({ "trimMode": "keepInside" })).unwrap_err();
    assert!(error.contains("regionPins"), "{error}");
    edit(&mut part, &id, json!({ "regionPins": null })).unwrap();
    assert_eq!(part.span_x(), [0.0, 2.0]);
}

#[test]
fn only_the_region_arguments_use_the_add_path() {
    assert!(changes_regions(Some(&json!({ "stages": [] }))));
    assert!(!changes_regions(Some(&json!({ "trimMode": "divide" }))));
    assert!(!changes_regions(None));
    assert!(refuse_mode_with_pins(&TrimRegions::default()).is_ok());
}
