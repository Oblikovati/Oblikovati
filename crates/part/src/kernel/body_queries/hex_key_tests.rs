// SPDX-License-Identifier: GPL-2.0-only
//! A reference key as hexadecimal digits.
use super::{decode_hex_key, hex_key};

#[test]
fn each_byte_has_two_lowercase_digits() {
    let bytes: Vec<u8> = (0..=u8::MAX).collect();
    let expected: String = bytes.iter().map(|byte| format!("{byte:02x}")).collect();
    assert_eq!(hex_key(&bytes), expected);
    assert_eq!(decode_hex_key(&expected).unwrap(), bytes);
    assert_eq!(hex_key(&[]), "");
}
