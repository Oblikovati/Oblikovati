// SPDX-License-Identifier: GPL-2.0-only
//! Typed non-zero entity IDs, and the validated key of a face.

use crate::diagnostics::DomainError;
use serde::{Deserialize, Serialize};
use std::{fmt, num::NonZeroU64};

macro_rules! define_typed_id {
    ($name:ident, $label:literal) => {
        /// Typed non-zero identifier preventing accidental cross-domain `u64` mixing.
        #[derive(
            Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize, Deserialize,
        )]
        #[serde(transparent)]
        pub struct $name(NonZeroU64);

        impl $name {
            /// The largest identifier. No counter reaches it, thus it can mark a value that is
            /// never stored. Example: `DocumentId::MAX.raw() == u64::MAX`.
            pub const MAX: Self = Self(NonZeroU64::MAX);

            /// Construct a validated non-zero identifier.
            pub fn new(raw: u64) -> Result<Self, DomainError> {
                NonZeroU64::new(raw)
                    .map(Self)
                    .ok_or(DomainError::InvalidId {
                        kind: $label,
                        value: raw,
                        expected: "a non-zero u64 identifier",
                    })
            }

            /// Return the underlying non-zero `u64` value for wire or storage encoding.
            pub const fn raw(self) -> u64 {
                self.0.get()
            }
        }

        impl TryFrom<u64> for $name {
            type Error = DomainError;

            fn try_from(value: u64) -> Result<Self, Self::Error> {
                Self::new(value)
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                self.0.fmt(f)
            }
        }
    };
}

define_typed_id!(DocumentId, "DocumentId");
define_typed_id!(FeatureId, "FeatureId");
define_typed_id!(ParameterId, "ParameterId");

/// Validated non-empty persistent key of a face, decoded once at an API or storage boundary.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub struct FaceKey(Vec<u8>);

impl FaceKey {
    /// Construct a validated non-empty key from raw bytes.
    ///
    /// ```
    /// assert!(oblikovati_foundation::FaceKey::new(vec![]).is_err());
    /// ```
    pub fn new(bytes: Vec<u8>) -> Result<Self, DomainError> {
        if bytes.is_empty() {
            return Err(DomainError::EmptyKey { kind: "FaceKey" });
        }
        Ok(Self(bytes))
    }

    /// Decode a lowercase or uppercase hexadecimal key once at a boundary.
    ///
    /// ```
    /// let key = oblikovati_foundation::FaceKey::decode_hex("0aFF").unwrap();
    /// assert_eq!(key.encode_hex(), "0aff");
    /// ```
    pub fn decode_hex(hex: &str) -> Result<Self, DomainError> {
        Self::new(decode_hex_bytes("FaceKey", hex)?)
    }

    /// Encode this key as canonical lowercase hexadecimal text.
    ///
    /// ```
    /// let key = oblikovati_foundation::FaceKey::new(vec![1, 2]).unwrap();
    /// assert_eq!(key.encode_hex(), "0102");
    /// ```
    pub fn encode_hex(&self) -> String {
        encode_hex_bytes(&self.0)
    }

    /// Borrow the raw validated key bytes.
    ///
    /// ```
    /// let key = oblikovati_foundation::FaceKey::new(vec![1, 2]).unwrap();
    /// assert_eq!(key.as_bytes(), [1, 2]);
    /// ```
    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }
}

fn decode_hex_bytes(kind: &'static str, hex: &str) -> Result<Vec<u8>, DomainError> {
    if hex.is_empty() || !hex.len().is_multiple_of(2) {
        return Err(DomainError::InvalidHexKey {
            kind,
            input: hex.to_owned(),
            expected: "non-empty even-length hexadecimal text",
        });
    }
    let mut out = Vec::with_capacity(hex.len() / 2);
    for [hi, lo] in hex.as_bytes().as_chunks::<2>().0 {
        let byte = parse_hex_pair(kind, hex, *hi, *lo)?;
        out.push(byte);
    }
    Ok(out)
}

fn parse_hex_pair(kind: &'static str, input: &str, hi: u8, lo: u8) -> Result<u8, DomainError> {
    let (Some(h), Some(l)) = (hex_nibble(hi), hex_nibble(lo)) else {
        return Err(DomainError::InvalidHexKey {
            kind,
            input: input.to_owned(),
            expected: "ASCII hexadecimal digits 0-9, a-f, or A-F",
        });
    };
    Ok((h << 4) | l)
}

const fn hex_nibble(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

fn encode_hex_bytes(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}
