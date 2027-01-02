// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use ParameterValueType::{Boolean, Numeric, Text};
use oblikovati_foundation::UnitsOfMeasure;

const WIDTH: u64 = 1;
const DEPTH: u64 = 2;
const NOTE: u64 = 3;

/// `depth` reads `width`, and `note` is a text.
fn sheet() -> ParameterCollection<u64> {
    let mut sheet = ParameterCollection::new(UnitsOfMeasure::default());
    let add = |sheet: &mut ParameterCollection<u64>, id, name, source| {
        sheet
            .insert_expression(id, name, USER_PARAM, source)
            .unwrap();
    };
    add(&mut sheet, WIDTH, "width", "20 mm");
    add(&mut sheet, DEPTH, "depth", "width / 2");
    sheet.insert_text(NOTE, "note", "20").unwrap();
    sheet
}

fn source(sheet: &ParameterCollection<u64>, id: u64) -> &str {
    &sheet.get(id).unwrap().source
}

#[test]
fn a_constant_keeps_its_number_and_gets_the_unit() {
    let mut sheet = sheet();
    sheet.remove(DEPTH).unwrap();
    sheet
        .edit_annotations(WIDTH, |notes| notes.is_key = true)
        .unwrap();
    sheet
        .change_value_type(WIDTH, Numeric(Dimension::Angle))
        .unwrap();
    assert_eq!(source(&sheet, WIDTH), "20 deg");
    assert_eq!(sheet.value_type(WIDTH), Some(Numeric(Dimension::Angle)));
    assert!(sheet.get(WIDTH).unwrap().annotations.is_key);
}

#[test]
fn a_text_becomes_a_number_and_a_number_becomes_a_text() {
    let mut sheet = sheet();
    sheet
        .change_value_type(NOTE, Numeric(Dimension::Length))
        .unwrap();
    assert_eq!(source(&sheet, NOTE), "20 mm");
    sheet.change_value_type(NOTE, Text).unwrap();
    assert_eq!(sheet.text_value(NOTE).unwrap(), "20 mm");
}

#[test]
fn only_true_and_false_become_a_true_or_false_value() {
    let mut sheet = sheet();
    let refusal = sheet.change_value_type(NOTE, Boolean).unwrap_err();
    let expected = "note: \"20\" is not a true or false value; expected true or false";
    assert_eq!(refusal, expected);
    sheet.set_text(NOTE, "True").unwrap();
    sheet.change_value_type(NOTE, Boolean).unwrap();
    assert!(sheet.boolean_value(NOTE).unwrap());
    let refusal = sheet
        .change_value_type(NOTE, Numeric(Dimension::Length))
        .unwrap_err();
    assert!(refusal.starts_with("note"), "{refusal}");
}

#[test]
fn a_change_that_an_equation_cannot_use_is_refused() {
    let refusal = sheet().change_value_type(WIDTH, Text).unwrap_err();
    assert!(refusal.starts_with("depth = width / 2"), "{refusal}");
    let refusal = sheet()
        .change_value_type(DEPTH, Numeric(Dimension::Angle))
        .unwrap_err();
    assert_eq!(
        refusal,
        "depth = width / 2: the equation has the unit type length; expected angle"
    );
}

#[test]
fn a_text_forgets_the_parameters_of_its_old_equation() {
    let mut sheet = sheet();
    sheet.change_value_type(DEPTH, Text).unwrap();
    assert_eq!(sheet.text_value(DEPTH).unwrap(), "width / 2");
    assert!(sheet.readers(WIDTH).unwrap().is_empty());
}

#[test]
fn a_model_parameter_and_a_list_keep_their_type() {
    let mut sheet = sheet();
    sheet
        .insert_expression(4, "d0", MODEL_PARAM, "5 mm")
        .unwrap();
    let refusal = sheet.change_value_type(4, Text).unwrap_err();
    assert!(refusal.contains("only a user parameter"), "{refusal}");
    sheet
        .set_expression_list(DEPTH, vec!["5 mm".into(), "8 mm".into()], true)
        .unwrap();
    let refusal = sheet.change_value_type(DEPTH, Text).unwrap_err();
    assert!(refusal.contains("list of values"), "{refusal}");
}
