// SPDX-License-Identifier: GPL-2.0-only
//! What the fields of the window show and ask for, against the scenarios of dimension-edit.

use super::document_draft::DocumentDraft;
use super::draft::{DimensionDraft, NO_CLASS};
use super::types::GuiDimensionProperties;
use oblikovati_api::types::*;
use oblikovati_api::wire::ParameterSettingsInfo;

fn shown(nominal: f64) -> GuiDimensionProperties {
    GuiDimensionProperties {
        nominal,
        name: "d1".into(),
        unit: "mm".into(),
        millimeters: 1.0,
        settings: ParameterSettingsInfo {
            linear_dimension_precision: 3,
            angular_dimension_precision: 2,
            use_standard_tolerances: true,
            linear_standard_tolerance: "3=1 mm".into(),
            ..ParameterSettingsInfo::default()
        },
        ..GuiDimensionProperties::default()
    }
}

fn texts(draft: &DimensionDraft) -> [&str; 2] {
    [&draft.upper.text, &draft.lower.text]
}

#[test]
fn a_new_type_enables_the_fields_that_it_uses() {
    let shown = shown(30.0);
    let mut draft = DimensionDraft::of(&shown);
    assert_eq!(texts(&draft), ["1.000 mm"; 2], "the standard tolerance");
    assert!(!draft.upper_enabled() && !draft.dirty);
    draft.choose_kind(TOLERANCE_SYMMETRIC, &shown);
    assert!(draft.upper_enabled() && !draft.lower_enabled() && draft.dirty);
    draft.upper.text = "0.5 mm".into();
    draft.typed_upper();
    assert_eq!(draft.lower.text, "0.5 mm");
    let tolerance = draft.change(&shown).unwrap().tolerance;
    assert_eq!((tolerance.upper, tolerance.lower), (0.5, -0.5));
}

#[test]
fn the_signs_and_the_limits_give_distances_from_the_nominal_size() {
    let shown = shown(30.0);
    let mut draft = DimensionDraft::of(&shown);
    draft.choose_kind(TOLERANCE_DEVIATION, &shown);
    draft.upper.text = "0.2".into();
    draft.lower.text = "0.1".into();
    draft.lower.negative = true;
    let tolerance = draft.change(&shown).unwrap().tolerance;
    assert_eq!((tolerance.upper, tolerance.lower), (0.2, -0.1));
    draft.choose_kind(TOLERANCE_LIMITS_STACKED, &shown);
    assert_eq!(texts(&draft), ["30.000 mm"; 2]);
    draft.upper.text = "31,5 mm".into();
    let tolerance = draft.change(&shown).unwrap().tolerance;
    assert_eq!((tolerance.upper, tolerance.lower), (1.5, 0.0));
}

#[test]
fn a_field_without_a_number_or_with_another_unit_gives_no_change() {
    let shown = shown(30.0);
    let mut draft = DimensionDraft::of(&shown);
    draft.choose_kind(TOLERANCE_SYMMETRIC, &shown);
    for text in ["", "abc", "1 deg", "1 mm mm", "NaN"] {
        draft.upper.text = text.into();
        assert_eq!(draft.change(&shown), None, "{text:?}");
    }
}

#[test]
fn a_fit_starts_with_a_hole_and_one_class_replaces_the_other() {
    let shown = shown(30.0);
    let mut draft = DimensionDraft::of(&shown);
    draft.choose_kind(TOLERANCE_LIMITS_FITS_STACKED, &shown);
    assert_eq!(
        (draft.hole.as_str(), draft.shaft.as_str()),
        ("H7", NO_CLASS)
    );
    assert_eq!(texts(&draft), ["0.021 mm", "0.000 mm"]);
    draft.choose_shaft("g6", &shown);
    assert_eq!(
        (draft.hole.as_str(), draft.shaft.as_str()),
        (NO_CLASS, "g6")
    );
    assert!(draft.upper.negative && draft.lower.negative);
    assert_eq!(texts(&draft), ["0.007 mm", "0.020 mm"]);
    draft.choose_kind(TOLERANCE_LIMITS_FITS_SHOW_SIZE, &shown);
    assert_eq!(texts(&draft), ["29.993 mm", "29.980 mm"]);
}

/// Dimension-settings-08 and -10 with a decimal comma.
#[test]
fn a_decimal_comma_is_in_each_size_and_the_document_gets_the_same_numbers() {
    let mut shown = shown(12.0);
    shown.decimal_comma = true;
    shown.tolerance = Tolerance {
        type_: TOLERANCE_DEVIATION,
        upper: 1.0,
        lower: -2.0,
        ..Tolerance::default()
    };
    shown.settings.linear_standard_tolerance = "3=0.5 mm".into();
    let mut draft = DimensionDraft::of(&shown);
    assert_eq!(draft.value_text(&shown), "12,000 mm");
    assert_eq!(texts(&draft), ["1,000 mm", "2,000 mm"]);
    draft.upper.text = "1,25".into();
    assert_eq!(draft.change(&shown).unwrap().tolerance.upper, 1.25);
    let document = DocumentDraft::shown_in(&shown);
    assert_eq!(document.linear.rows[0].tolerance, "0,5 mm");
    assert_eq!(document.change().linear_standard_tolerance, "0.123=0.5 mm");
}

/// The middle of the zone needs more decimals than the document has.
#[test]
fn the_value_follows_the_applied_evaluated_size() {
    let mut shown = shown(30.0);
    shown.tolerance = Tolerance {
        type_: TOLERANCE_DEVIATION,
        upper: 0.5,
        lower: -0.0425,
        ..Tolerance::default()
    };
    assert_eq!(DimensionDraft::of(&shown).value_text(&shown), "30.000 mm");
    shown.evaluated = MODEL_VALUE_MEDIAN;
    assert_eq!(DimensionDraft::of(&shown).value_text(&shown), "30.22875 mm");
}

#[test]
fn an_applied_precision_without_a_standard_keeps_the_shown_tolerance() {
    let mut shown = shown(30.0);
    let mut draft = DimensionDraft::of(&shown);
    shown.precision = 2;
    draft.applied(&shown);
    assert_eq!(texts(&draft), ["1.000 mm"; 2]);
    // The zero has the decimals of the document, not those of the dimension.
    assert_eq!(texts(&DimensionDraft::of(&shown)), ["0.000 mm"; 2]);
}

#[test]
fn the_tables_of_the_document_add_and_delete_rows() {
    let mut draft = DocumentDraft::of(&shown(30.0).settings);
    draft.linear.add(2, "mm");
    draft.linear.rows[1].tolerance = "0.5".into();
    draft.angular.add(1, "deg");
    let change = draft.change();
    assert_eq!(change.linear_standard_tolerance, "0.123=1 mm;0.12=0.5 mm");
    assert_eq!(change.angular_standard_tolerance, "0.1=0 deg");
    draft.linear.selected = Some(0);
    draft.linear.delete_selected();
    draft.linear.delete_selected();
    assert_eq!(draft.change().linear_standard_tolerance, "0.12=0.5 mm");
}
