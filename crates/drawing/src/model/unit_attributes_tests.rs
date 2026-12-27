// SPDX-License-Identifier: GPL-2.0-only
//! A value of the model has the notation that the text has (#4434).

use super::*;

fn length(mm: f64) -> impl Fn(&str) -> Result<f64, UnitError> {
    move |unit| oblikovati_foundation::convert_value(mm, "mm", unit)
}

fn own() -> DrawingLeaderUnitAttributes {
    DrawingLeaderUnitAttributes {
        use_standards_notation: false,
        ..Default::default()
    }
}

#[test]
fn the_notation_of_the_standard_leaves_the_value_to_the_caller() {
    let standard = DrawingLeaderUnitAttributes::default();
    assert_eq!(standard.length_text(length(25.4), 2), Ok(None));
}

#[test]
fn the_primary_value_has_its_unit_its_marker_and_its_zeros() {
    let mut units = own();
    assert_eq!(units.length_text(length(150.0), 2), Ok(Some("150".into())));
    units.primary_trailing_zeros = true;
    units.primary_unit_string = true;
    units.primary_linear_units = "in".into();
    units.primary_decimal_marker = COMMA.into();
    let text = units.length_text(length(12.7), 3);
    assert_eq!(text, Ok(Some("0,500 in".into())));
    units.primary_leading_zeros = false;
    let text = units.length_text(length(-12.7), 3);
    assert_eq!(text, Ok(Some("-,500 in".into())));
}

#[test]
fn a_number_of_ten_keeps_its_zero() {
    let mut units = own();
    units.primary_leading_zeros = false;
    assert_eq!(units.length_text(length(10.0), 0), Ok(Some("10".into())));
    let text = units.length_text(length(10.5), 1);
    assert_eq!(
        text,
        Ok(Some("10.5".into())),
        "the zero of ten is not a leading zero"
    );
}

#[test]
fn the_alternate_value_stands_beside_the_primary_value() {
    let mut units = own();
    units.alternate_units_enabled = true;
    let text = units.length_text(length(25.4), 1);
    assert_eq!(text, Ok(Some("25.4 [1]".into())));
    units.alternate_display_style = DISPLAY_STYLES[1].into();
    units.alternate_unit_string = true;
    let text = units.length_text(length(25.4), 1);
    assert_eq!(text, Ok(Some("25.4 / 1 in".into())));
}
