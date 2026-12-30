// SPDX-License-Identifier: GPL-2.0-only
//! Tests of the steps of a count.
use super::*;

#[test]
fn a_count_changes_by_one_and_stays_at_one_or_more() {
    assert_eq!(stepped("4", 1).as_deref(), Some("5"));
    assert_eq!(stepped(" 2 ", -1).as_deref(), Some("1"));
    assert_eq!(stepped("1", -1), None);
    assert_eq!(stepped("d0", 1), None);
}

#[test]
fn only_a_whole_number_without_a_unit_is_a_count() {
    assert!(is_count(Dimension::Unitless, "4"));
    assert!(!is_count(Dimension::Length, "4"));
    assert!(!is_count(Dimension::Unitless, "0.5"));
    assert!(!is_count(Dimension::Unitless, "faces"));
}
