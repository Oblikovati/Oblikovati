// SPDX-License-Identifier: GPL-2.0-only
//! Typed non-zero entity IDs, validated topology keys, and provenance records.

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
define_typed_id!(SketchId, "SketchId");
define_typed_id!(SketchEntityId, "SketchEntityId");
define_typed_id!(OccurrenceId, "OccurrenceId");
define_typed_id!(ParameterId, "ParameterId");

macro_rules! define_topology_key {
    ($name:ident, $label:literal) => {
        /// Validated non-empty persistent topology key decoded once at API/storage boundaries.
        #[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
        pub struct $name(Vec<u8>);

        impl $name {
            /// Construct a validated non-empty key from raw bytes.
            pub fn new(bytes: Vec<u8>) -> Result<Self, DomainError> {
                if bytes.is_empty() {
                    return Err(DomainError::EmptyKey { kind: $label });
                }
                Ok(Self(bytes))
            }

            /// Decode a lowercase or uppercase hexadecimal key once at a boundary.
            pub fn decode_hex(hex: &str) -> Result<Self, DomainError> {
                let bytes = decode_hex_bytes($label, hex)?;
                Self::new(bytes)
            }

            /// Encode this key as canonical lowercase hexadecimal text.
            pub fn encode_hex(&self) -> String {
                encode_hex_bytes(&self.0)
            }

            /// Borrow the raw validated key bytes.
            pub fn as_bytes(&self) -> &[u8] {
                &self.0
            }
        }
    };
}

define_topology_key!(BodyKey, "BodyKey");
define_topology_key!(FaceKey, "FaceKey");
define_topology_key!(EdgeKey, "EdgeKey");
define_topology_key!(VertexKey, "VertexKey");
define_topology_key!(ReferenceKey, "ReferenceKey");

/// Provenance record linking an evaluated topology entity back to its producing recipe.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub struct ProvenanceRecord {
    pub document: DocumentId,
    pub feature: FeatureId,
    pub role: String,
    pub reference: ReferenceKey,
}

impl ProvenanceRecord {
    /// Construct a validated provenance record with non-empty role tag.
    pub fn new(
        document: DocumentId,
        feature: FeatureId,
        role: impl Into<String>,
        reference: ReferenceKey,
    ) -> Result<Self, DomainError> {
        let role = role.into();
        if role.trim().is_empty() {
            return Err(DomainError::Validation {
                subject: "ProvenanceRecord.role".into(),
                expected: "a non-empty semantic role tag".into(),
            });
        }
        Ok(Self {
            document,
            feature,
            role,
            reference,
        })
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
