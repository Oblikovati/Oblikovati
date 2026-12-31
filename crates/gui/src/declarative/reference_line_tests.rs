// SPDX-License-Identifier: GPL-2.0-only
use super::*;

#[test]
fn only_its_own_view_has_a_length() {
    assert_eq!(length_of(&reference_line_view(378.5)), Some(378.5));
    let other = CustomViewId("question_frequency:Always".into());
    assert_eq!(length_of(&other), None);
}
