// SPDX-License-Identifier: GPL-2.0-only
use super::*;

#[test]
fn a_line_with_another_word_is_a_command() {
    for line in ["", "r", "rotate", "30 twist", "inf", "nan"] {
        assert_eq!(TypedNumbers::read(line), None, "{line:?}");
    }
}

#[test]
fn a_relative_number_starts_at_the_present_one() {
    let typed = TypedNumbers::read(" 30, -2.5 ").unwrap();
    assert_eq!(typed.over([1.0, 2.0]), Ok([30.0, -2.5]));
    assert_eq!(
        TypedNumbers::read("r15").unwrap().over([1.0, 2.0]),
        Ok([16.0, 2.0])
    );
    assert!(typed.over([1.0]).is_err());
}
