// SPDX-License-Identifier: GPL-2.0-only
//! Rules that the Parameters editor and the API methods share.

use oblikovati_api::{
    types::{MODEL_VALUE_UPPER, TOLERANCE_DEVIATION, Tolerance, USER_PARAM},
    wire::ParameterSetArgs,
};
use oblikovati_foundation::UnitsOfMeasure;
use oblikovati_parameters::{ParameterSheet, ParameterWireService};

const DEPTH: u64 = 1;
const LABEL: u64 = 2;
const ENABLED: u64 = 3;

fn sheet() -> ParameterSheet {
    let mut sheet = ParameterSheet::new(UnitsOfMeasure::default());
    sheet
        .insert_expression(DEPTH, "depth", USER_PARAM, "10 mm")
        .unwrap();
    sheet.insert_text(LABEL, "label", "left").unwrap();
    sheet.insert_boolean(ENABLED, "enabled", true).unwrap();
    sheet
}

fn set(sheet: &mut ParameterSheet, name: &str, expression: &str) -> Result<String, String> {
    let request = ParameterSetArgs {
        name: name.into(),
        expression: expression.into(),
        ..ParameterSetArgs::default()
    };
    ParameterWireService::set(sheet, request)
        .map(|info| info.expression)
        .map_err(|cause| cause.0)
}

#[test]
fn a_source_keeps_the_type_of_the_parameter() {
    let mut sheet = sheet();
    sheet.set_source(DEPTH, "2 * 10 mm").unwrap();
    sheet.set_source(LABEL, "2 * 6 mm").unwrap();
    assert_eq!(sheet.model_value_text(DEPTH).unwrap(), "20.000000 mm");
    assert_eq!(sheet.text_value(LABEL).unwrap(), "2 * 6 mm");
}

#[test]
fn the_api_sets_text_and_boolean_parameters() {
    let mut sheet = sheet();
    set(&mut sheet, "label", "right").unwrap();
    set(&mut sheet, "enabled", "false").unwrap();
    assert_eq!(sheet.text_value(LABEL).unwrap(), "right");
    assert!(!sheet.boolean_value(ENABLED).unwrap());
    assert!(set(&mut sheet, "enabled", "maybe").is_err());
    assert!(set(&mut sheet, "depth", "").is_err());
}

#[test]
fn a_value_list_accepts_only_its_choices() {
    let mut sheet = sheet();
    let choices = vec!["10 mm".into(), "20 mm".into()];
    sheet.set_expression_list(DEPTH, choices, false).unwrap();
    sheet.set_source(DEPTH, "20 mm").unwrap();
    assert!(sheet.set_source(DEPTH, "30 mm").is_err());
    assert_eq!(sheet.model_value_text(DEPTH).unwrap(), "20.000000 mm");
}

#[test]
fn a_tolerance_edit_changes_the_model_value_and_its_text() {
    let mut sheet = sheet();
    assert_eq!(sheet.tolerance_text(DEPTH).unwrap(), "");
    let band = Tolerance {
        type_: TOLERANCE_DEVIATION,
        upper: 0.5,
        lower: -0.25,
        ..Tolerance::default()
    };
    sheet
        .edit_tolerance(DEPTH, band, MODEL_VALUE_UPPER, Some(4))
        .unwrap();
    assert_eq!(sheet.tolerance_text(DEPTH).unwrap(), "5 mm / -2.5 mm");
    assert_eq!(sheet.model_value_text(DEPTH).unwrap(), "15.000000 mm");
    assert_eq!(sheet.detail(DEPTH).unwrap().precision, 4);
    assert_eq!(sheet.model_value_text(LABEL).unwrap(), "");
    let default = Tolerance::default();
    sheet
        .edit_tolerance(DEPTH, default, MODEL_VALUE_UPPER, None)
        .unwrap();
    assert_eq!(sheet.tolerance_text(DEPTH).unwrap(), "");
}

#[test]
fn notes_change_one_at_a_time() {
    let mut sheet = sheet();
    let comment = |sheet: &mut ParameterSheet| {
        sheet.edit_annotations(DEPTH, |notes| notes.comment = "pocket".into())
    };
    comment(&mut sheet).unwrap();
    sheet
        .edit_annotations(DEPTH, |notes| notes.is_key = true)
        .unwrap();
    let detail = sheet.detail(DEPTH).unwrap();
    assert!(detail.is_key && detail.comment == "pocket");
    assert!(sheet.edit_annotations(99, |_| ()).is_err());
}

#[test]
fn a_table_shows_six_decimals_and_no_negative_zero() {
    let mut sheet = sheet();
    assert_eq!(
        sheet.nominal_value_text(DEPTH).unwrap().as_deref(),
        Some("10.000000 mm")
    );
    assert_eq!(sheet.nominal_value_text(LABEL).unwrap(), None);
    sheet.set_source(DEPTH, "-1 mm / 1000000000").unwrap();
    assert_eq!(sheet.model_value_text(DEPTH).unwrap(), "0.000000 mm");
    sheet.set_source(DEPTH, "3 ul").unwrap();
    assert_eq!(sheet.model_value_text(DEPTH).unwrap(), "3.000000 mm");
}
