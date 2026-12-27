// SPDX-License-Identifier: GPL-2.0-only

use crate::raw_package::PackageCodecError;
use base64::{
    Engine, alphabet,
    engine::general_purpose::GeneralPurposeConfig,
    engine::{DecodePaddingMode, GeneralPurpose},
};
use std::borrow::Cow;

/// Decode padded standard base64 text using Go-compatible rules.
pub fn decode_base64(owner: &str, encoded: &str) -> Result<Vec<u8>, PackageCodecError> {
    decode_go_base64(
        owner,
        encoded,
        &alphabet::STANDARD,
        DecodePaddingMode::RequireCanonical,
        "padded standard",
    )
}

/// Decode unpadded URL-safe base64 text using Go-compatible rules.
pub fn decode_raw_url_base64(owner: &str, encoded: &str) -> Result<Vec<u8>, PackageCodecError> {
    decode_go_base64(
        owner,
        encoded,
        &alphabet::URL_SAFE,
        DecodePaddingMode::RequireNone,
        "unpadded URL-safe",
    )
}

fn strip_crlf(encoded: &str) -> Cow<'_, str> {
    if encoded.contains('\n') || encoded.contains('\r') {
        Cow::Owned(encoded.replace(['\r', '\n'], ""))
    } else {
        Cow::Borrowed(encoded)
    }
}

fn decode_go_base64(
    owner: &str,
    encoded: &str,
    alphabet: &alphabet::Alphabet,
    padding: DecodePaddingMode,
    expected: &str,
) -> Result<Vec<u8>, PackageCodecError> {
    // Go's decoders ignore CR/LF and permit nonzero unused trailing bits.
    let compact = strip_crlf(encoded);
    let config = GeneralPurposeConfig::new()
        .with_decode_allow_trailing_bits(true)
        .with_decode_padding_mode(padding);
    GeneralPurpose::new(alphabet, config)
        .decode(compact.as_bytes())
        .map_err(|err| {
            PackageCodecError(format!(
                "{owner} value {encoded:?}: expected {expected} base64: {err}"
            ))
        })
}
