// SPDX-License-Identifier: GPL-2.0-only

use std::{error::Error, fmt};

const MAGIC: &[u8; 4] = b"OKRK";
const TRIPLE_HEADER: usize = 16;
const CURRENT_HEADER: usize = 21;

/// Envelope provenance, distinct from interpretation of the opaque payload.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReferenceScheme {
    Legacy,
    Current,
    /// Rust semantic topology payload, distinct from Go lineage.
    Semantic,
    /// Canonical parent-derived topology identity.
    Derived,
}

/// Borrowed identity bytes. Decoding does not prove that a reference can bind.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ReferenceEnvelope<'payload> {
    pub scheme: ReferenceScheme,
    pub context: u64,
    pub kind: u32,
    pub payload: &'payload [u8],
}

/// A malformed or unsupported persisted reference envelope.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ReferenceEnvelopeError {
    ShortHeader { actual: usize, expected: usize },
    UnsupportedScheme(u8),
    PayloadLength { declared: u32, actual: usize },
    PayloadTooLarge(usize),
}

impl<'payload> ReferenceEnvelope<'payload> {
    /// Decode versioned or legacy bytes, selecting by the reserved magic prefix.
    /// A malformed versioned key is never retried as a legacy key.
    ///
    /// ```
    /// use oblikovati_foundation::ReferenceEnvelope;
    /// let legacy = [0_u8; 16];
    /// assert_eq!(ReferenceEnvelope::decode(&legacy)?.context, 0);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn decode(encoded: &'payload [u8]) -> Result<Self, ReferenceEnvelopeError> {
        if !encoded.starts_with(MAGIC) {
            return Self::decode_legacy(encoded);
        }
        require_header(encoded, CURRENT_HEADER)?;
        let scheme = match encoded[4] {
            1 => ReferenceScheme::Current,
            2 => ReferenceScheme::Semantic,
            3 => ReferenceScheme::Derived,
            other => return Err(ReferenceEnvelopeError::UnsupportedScheme(other)),
        };
        decode_triple(&encoded[5..], scheme)
    }

    /// Decode bytes known by the storage owner to use the unversioned format.
    /// This explicit path handles legacy context bytes that start with `OKRK`.
    ///
    /// ```
    /// use oblikovati_foundation::{ReferenceEnvelope, ReferenceScheme};
    /// let legacy = [0_u8; 16];
    /// assert_eq!(ReferenceEnvelope::decode_legacy(&legacy)?.scheme, ReferenceScheme::Legacy);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn decode_legacy(encoded: &'payload [u8]) -> Result<Self, ReferenceEnvelopeError> {
        decode_triple(encoded, ReferenceScheme::Legacy)
    }

    /// Upgrade legacy to scheme 1; preserve scheme 2 and every identity byte.
    /// This upgrades only the envelope, not a kernel's naming semantics.
    ///
    /// ```
    /// use oblikovati_foundation::ReferenceEnvelope;
    /// let legacy = [0_u8; 16];
    /// let current = ReferenceEnvelope::decode_legacy(&legacy)?.encode_current()?;
    /// assert_eq!(&current[..5], b"OKRK\x01");
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn encode_current(&self) -> Result<Vec<u8>, ReferenceEnvelopeError> {
        let mut encoded = start_name(self.scheme, (self.context, self.kind), self.payload.len())?;
        encoded.extend_from_slice(self.payload);
        Ok(encoded)
    }
}

/// The header of a name with room for its payload. A caller that adds the parts of the payload to it
/// needs one buffer for each name; a mesh has millions of names (#4405).
pub(super) fn start_name(
    scheme: ReferenceScheme,
    (context, kind): (u64, u32),
    payload: usize,
) -> Result<Vec<u8>, ReferenceEnvelopeError> {
    let length = encoded_payload_length(payload)?;
    let mut encoded = Vec::with_capacity(CURRENT_HEADER + payload);
    encoded.extend_from_slice(MAGIC);
    encoded.push(match scheme {
        ReferenceScheme::Semantic => 2,
        ReferenceScheme::Derived => 3,
        ReferenceScheme::Legacy | ReferenceScheme::Current => 1,
    });
    encoded.extend_from_slice(&context.to_le_bytes());
    encoded.extend_from_slice(&kind.to_le_bytes());
    encoded.extend_from_slice(&length.to_le_bytes());
    Ok(encoded)
}

fn require_header(encoded: &[u8], expected: usize) -> Result<(), ReferenceEnvelopeError> {
    if encoded.len() < expected {
        return Err(ReferenceEnvelopeError::ShortHeader {
            actual: encoded.len(),
            expected,
        });
    }
    Ok(())
}

fn decode_triple(
    encoded: &[u8],
    scheme: ReferenceScheme,
) -> Result<ReferenceEnvelope<'_>, ReferenceEnvelopeError> {
    require_header(encoded, TRIPLE_HEADER)?;
    let (context, kind, declared) = read_triple_header(encoded);
    let payload = &encoded[TRIPLE_HEADER..];
    if u64::from(declared) != payload.len() as u64 {
        return Err(ReferenceEnvelopeError::PayloadLength {
            declared,
            actual: payload.len(),
        });
    }
    Ok(ReferenceEnvelope {
        scheme,
        context,
        kind,
        payload,
    })
}

fn read_triple_header(encoded: &[u8]) -> (u64, u32, u32) {
    let context = u64::from_le_bytes(encoded[..8].try_into().expect("validated header"));
    let kind = u32::from_le_bytes(encoded[8..12].try_into().expect("validated header"));
    let declared = u32::from_le_bytes(encoded[12..16].try_into().expect("validated header"));
    (context, kind, declared)
}

fn encoded_payload_length(length: usize) -> Result<u32, ReferenceEnvelopeError> {
    if length > isize::MAX as usize - CURRENT_HEADER {
        return Err(ReferenceEnvelopeError::PayloadTooLarge(length));
    }
    u32::try_from(length).map_err(|_| ReferenceEnvelopeError::PayloadTooLarge(length))
}

impl fmt::Display for ReferenceEnvelopeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ShortHeader { actual, expected } => {
                fmt_short_header(formatter, *actual, *expected)
            }
            Self::UnsupportedScheme(scheme) => {
                write!(
                    formatter,
                    "reference scheme {scheme}: expected scheme 1, 2 or 3"
                )
            }
            Self::PayloadLength { declared, actual } => {
                fmt_payload_length(formatter, *declared, *actual)
            }
            Self::PayloadTooLarge(length) => fmt_payload_too_large(formatter, *length),
        }
    }
}

fn fmt_short_header(f: &mut fmt::Formatter<'_>, actual: usize, expected: usize) -> fmt::Result {
    write!(
        f,
        "reference header has {actual} bytes: expected at least {expected}"
    )
}

fn fmt_payload_length(f: &mut fmt::Formatter<'_>, declared: u32, actual: usize) -> fmt::Result {
    write!(
        f,
        "reference payload declares {declared} bytes: expected {actual} trailing bytes"
    )
}

fn fmt_payload_too_large(f: &mut fmt::Formatter<'_>, length: usize) -> fmt::Result {
    write!(
        f,
        "reference payload length {length}: expected u32 length plus a 21-byte header within isize::MAX"
    )
}

impl Error for ReferenceEnvelopeError {}

#[cfg(test)]
#[path = "envelope_tests.rs"]
mod tests;
