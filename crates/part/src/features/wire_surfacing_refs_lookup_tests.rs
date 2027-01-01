// SPDX-License-Identifier: GPL-2.0-only
use super::place_of_key;

#[test]
fn a_key_is_found_by_its_text_in_each_case() {
    let keys = [vec![0x0a, 0x01], vec![0x0a, 0xbc]];
    for (text, place) in [
        ("0abc", Some(1)),
        ("0ABC", Some(1)),
        ("0abd", None),
        ("x", None),
    ] {
        assert_eq!(place_of_key(&keys, text), place, "{text}");
    }
}
