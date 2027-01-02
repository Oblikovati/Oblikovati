// SPDX-License-Identifier: GPL-2.0-only
use super::is_place;

#[test]
fn only_three_numbers_are_a_place() {
    assert!(is_place("1,0,2.5") && is_place("5.614016322851075,-5.38,0"));
    for item in ["1,2", "1,2,3,4", "face:1,2,3", "body/0", ""] {
        assert!(!is_place(item), "{item:?}");
    }
}
