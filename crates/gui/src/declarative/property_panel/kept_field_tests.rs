// SPDX-License-Identifier: GPL-2.0-only
use super::*;

const VIEW: [f32; 2] = [100.0, 300.0];

#[test]
fn the_panel_scrolls_only_as_far_as_the_field_needs() {
    assert_eq!(hidden_part([120.0, 140.0], VIEW), 0.0);
    assert_eq!(hidden_part([290.0, 310.0], VIEW), 10.0);
    assert_eq!(hidden_part([80.0, 100.0], VIEW), -20.0);
    // The field is higher than the view: its start comes to the top.
    assert_eq!(hidden_part([110.0, 900.0], VIEW), 10.0);
}

#[test]
fn a_scroll_of_the_user_can_hide_the_field() {
    let place = |scroll, is_visible| FieldPlace { scroll, is_visible };
    assert!(is_pushed_out(Some(place(5.0, true)), place(5.0, false)));
    assert!(!is_pushed_out(Some(place(5.0, true)), place(9.0, false)));
    assert!(!is_pushed_out(Some(place(5.0, false)), place(5.0, false)));
    assert!(!is_pushed_out(None, place(5.0, false)));
}
