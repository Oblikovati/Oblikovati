// SPDX-License-Identifier: GPL-2.0-only
use super::*;

#[test]
fn a_new_name_has_the_next_number() {
    let names = ["cplane#2", "cplane#7", "cplane#x", "Work Plane9"];
    assert_eq!(next_name("cplane#", names.into_iter()), "cplane#8");
    assert_eq!(next_name("vec", names.into_iter()), "vec1");
}

#[test]
fn a_reference_tells_its_feature() {
    assert_eq!(feature_number("plane/4"), Some(4));
    assert_eq!(feature_number("origin/plane/xy"), None);
}
