// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use oblikovati_foundation::UnitsOfMeasure;

#[test]
fn parse_rejects_duplicate_and_incomplete_numeric_entries() {
    for xml in [
        "<parameters><parameter name=\"a\"/></parameters>",
        "<parameters><parameter name=\"a\" expression=\"1\"/><parameter name=\"a\" expression=\"2\"/></parameters>",
        "<other><parameter name=\"a\" expression=\"1\"/></other>",
    ] {
        assert!(parse(xml).is_err(), "{xml}");
    }
}

#[test]
fn export_preserves_user_literals() {
    let mut parameters = ParameterCollection::new(UnitsOfMeasure::default());
    parameters.insert_text(1, "material", "steel").unwrap();
    parameters
        .insert_expression(2, "depth", USER_PARAM, "2 cm")
        .unwrap();
    let xml = export(&parameters).unwrap().xml;
    assert!(xml.contains("name=\"material\""));
    assert!(xml.contains("valueType=\"text\""));
    assert!(xml.contains("name=\"depth\""));
}
