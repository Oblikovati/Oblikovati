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

/// The table has a user text, a user length, and a measured value that no file can set.
fn mixed_parameters() -> ParameterCollection<u64> {
    let mut parameters = ParameterCollection::new(UnitsOfMeasure::default());
    parameters.insert_text(1, "material", "a<b & c").unwrap();
    parameters
        .insert_expression(2, "depth", USER_PARAM, "2 cm")
        .unwrap();
    let measured = parameters.evaluate_expression("5 mm").unwrap();
    parameters
        .insert_value(3, "span", oblikovati_api::types::REFERENCE_PARAM, measured)
        .unwrap();
    parameters
}

#[test]
fn a_file_with_each_kind_can_be_read_again() {
    let mut parameters = mixed_parameters();
    parameters.set_boolean(2, true).unwrap_err();
    parameters
        .edit_annotations(2, |notes| notes.comment = "outer".into())
        .unwrap();
    let xml = export_file(&parameters, false).unwrap();
    assert!(xml.contains("name=\"span\" kind=\"reference\""), "{xml}");
    let mut copy = ParameterCollection::new(UnitsOfMeasure::default());
    let mut last = 0;
    let mut allocate = || {
        last += 1;
        Ok(last)
    };
    let request = || ParameterImportArgs { xml: xml.clone() };
    let first = import(&mut copy, &mut allocate, request()).unwrap();
    assert_eq!((first.added, first.updated), (2, 0));
    let depth = copy.get(copy.find("depth").unwrap()).unwrap();
    assert_eq!(depth.annotations.comment, "outer");
    assert_eq!(
        copy.text_value(copy.find("material").unwrap()).unwrap(),
        "a<b & c"
    );
    let second = import(&mut parameters, &mut allocate, request()).unwrap();
    assert_eq!((second.added, second.updated), (0, 2));
}

#[test]
fn a_file_can_have_only_the_key_parameters() {
    let mut parameters = mixed_parameters();
    parameters
        .edit_annotations(1, |notes| notes.is_key = true)
        .unwrap();
    let xml = export_file(&parameters, true).unwrap();
    assert!(xml.contains("material") && !xml.contains("depth"), "{xml}");
}
