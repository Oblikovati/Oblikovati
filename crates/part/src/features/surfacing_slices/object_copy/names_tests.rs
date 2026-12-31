// SPDX-License-Identifier: GPL-2.0-only
use super::*;

#[test]
fn each_copy_has_the_next_free_number() {
    let mut names = CopyNames(["c1", "c1#3"].map(String::from).into());
    assert_eq!(names.next("c1"), "c1#2");
    assert_eq!(names.next("c1"), "c1#4");
    assert_eq!(names.next("c1#2"), "c1#5");
    assert_eq!(names.next("hood#left"), "hood#left#2");
    assert_eq!(names.first_or_next("c2"), "c2");
    assert_eq!(names.first_or_next("c2"), "c2#2");
}
