// SPDX-License-Identifier: GPL-2.0-only
//! Tests of the number that a slider writes.
use super::*;

#[test]
fn a_moved_slider_keeps_the_unit_of_its_field() {
    assert_eq!(with_number("0.5 mm", 1.23456, 10.0), "1.23 mm");
    assert_eq!(with_number("0.01", 0.012_345_6, 0.1), "0.0123");
    assert_eq!(with_number("100 mm", 250.4, 1000.0), "250 mm");
}

#[test]
fn a_slider_reads_the_number_before_the_unit() {
    assert_eq!(leading_number("82.5 mm"), Some(82.5));
    assert_eq!(leading_number("d0 / 2"), None);
    assert_eq!(leading_number(""), None);
}

#[test]
fn only_a_number_field_has_a_slider() {
    let mut field = PanelControlSpec::TextInput {
        id: "tolerance".into(),
        label: "Tolerance".into(),
        value: "0.01".into(),
        required: false,
    };
    assert!(number_text(&mut field).is_some());
    let text = changed_value(&field, "0.02".into());
    assert_eq!(text, PanelValue::Text("0.02".into()));
    let mut check = PanelControlSpec::Toggle {
        id: "on".into(),
        label: "On".into(),
        checked: true,
    };
    assert!(number_text(&mut check).is_none());
}
