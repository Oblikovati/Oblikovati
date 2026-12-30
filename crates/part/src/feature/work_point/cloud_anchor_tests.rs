// SPDX-License-Identifier: GPL-2.0-only
use super::*;

#[test]
fn a_scan_point_keeps_a_name_with_a_colon_in_its_text() {
    assert_eq!(
        cloud_of_item(&cloud_item("a:b, c", 12)),
        Some(("a:b, c", 12))
    );
    assert_eq!(cloud_of_item("cloud:x:Cloud1"), None);
    assert_eq!(cloud_of_item("1,2,3"), None);
}
