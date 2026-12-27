// SPDX-License-Identifier: GPL-2.0-only
//! Digests as text. A digest of `sha2` 0.11 has no hexadecimal format of its own.

use sha2::{Digest as _, Sha256};

/// Two lowercase hexadecimal digits for each byte.
///
/// Example: `lower_hex(&[0, 255])` is `"00ff"`.
pub(crate) fn lower_hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// The SHA-256 digest of `bytes` as 64 lowercase hexadecimal digits.
///
/// Example: `sha256_hex(b"abc")` starts with `"ba7816bf"`.
pub(crate) fn sha256_hex(bytes: impl AsRef<[u8]>) -> String {
    lower_hex(&Sha256::digest(bytes))
}

#[cfg(test)]
mod tests {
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
}
