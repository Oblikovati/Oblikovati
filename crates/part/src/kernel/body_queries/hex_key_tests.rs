// SPDX-License-Identifier: GPL-2.0-only
//! A reference key as hexadecimal digits.
use super::{decode_hex_key, hex_key, hex_keys};

#[test]
fn each_byte_has_two_lowercase_digits() {
    let bytes: Vec<u8> = (0..=u8::MAX).collect();
    let expected: String = bytes.iter().map(|byte| format!("{byte:02x}")).collect();
    assert_eq!(hex_key(&bytes), expected);
    assert_eq!(decode_hex_key(&expected).unwrap(), bytes);
    assert_eq!(hex_key(&[]), "");
}

/// The equal start can end at each place, and a key can be shorter than the one before it.
#[test]
fn keys_with_an_equal_start_have_the_same_text_as_single_keys() {
    let start: Vec<u8> = (100..150).collect();
    let mut keys: Vec<Vec<u8>> = (0..=start.len()).map(|at| start[..at].to_vec()).collect();
    keys.extend((0..start.len()).map(|at| {
        let mut key = start.clone();
        key[at] = 0;
        key
    }));
    keys.extend([start.clone(), start, Vec::new()]);
    let single: Vec<String> = keys.iter().map(|key| hex_key(key)).collect();
    assert_eq!(hex_keys(&keys), single);
    assert!(hex_keys(&[]).is_empty());
}
