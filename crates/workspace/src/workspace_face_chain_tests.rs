// SPDX-License-Identifier: GPL-2.0-only
//! The items of a face selection; `oblikovati-part` tests the chains on real bodies (#4432).

use super::*;

#[test]
fn the_item_of_a_face_has_its_key() {
    let key = face_key("face:01abff").expect("valid key");
    assert_eq!(key, [0x01, 0xab, 0xff]);
    assert_eq!(face_item(key).unwrap(), "face:01abff");
}

#[test]
fn an_item_without_a_key_is_refused_by_its_text() {
    for item in ["face:zz", "face:1", "face:"] {
        let reason = face_key(item).unwrap_err().to_string();
        assert!(reason.contains(item), "{reason}");
    }
}
