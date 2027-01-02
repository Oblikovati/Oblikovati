// SPDX-License-Identifier: GPL-2.0-only
//! The names and the types that serde gives for a contract type (#4405).
use super::contract::fields_of;
use oblikovati_api::wire::featureargs;

#[test]
fn a_contract_type_gives_its_names_and_json_types() {
    let fields = fields_of::<featureargs::SurfaceOffset>();
    for expected in [
        ("distance", "string"),
        ("surfaceKeys", "array"),
        ("structure", "object"),
        ("shrinkToTrim", "boolean"),
    ] {
        assert!(fields.contains(&expected), "{expected:?}: {fields:?}");
    }
    assert!(fields_of::<featureargs::Trim>().contains(&("toolBodyIndex", "integer")));
    assert!(fields_of::<featureargs::SurfaceFillet>().contains(&("rangeStart", "number")));
}

#[test]
fn a_fixed_list_and_a_free_value_have_a_type() {
    assert!(fields_of::<featureargs::Deform>().contains(&("latticeCounts", "array")));
    assert!(fields_of::<featureargs::MeshRegion>().contains(&("reach", "object")));
}

#[test]
fn a_type_without_fields_gives_no_names() {
    assert!(fields_of::<Vec<String>>().is_empty());
}
