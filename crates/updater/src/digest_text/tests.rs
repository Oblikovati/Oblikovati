// SPDX-License-Identifier: GPL-2.0-only
use super::*;

/// The values are from FIPS 180-4, thus a new package version cannot change them.
#[test]
fn a_digest_has_the_published_text() {
    assert_eq!(
        sha256_hex("abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    assert_eq!(
        sha256_hex(""),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    assert_eq!(lower_hex(&[0, 15, 255]), "000fff");
}
