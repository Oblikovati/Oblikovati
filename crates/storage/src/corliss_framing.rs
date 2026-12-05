// SPDX-License-Identifier: GPL-2.0-only
//! Corliss OLE2 Compound File Binary Format stream framing without CAD recipe schemas.

use std::{error::Error, fmt};

/// OLE2 Compound File Binary Format signature used by Autodesk Inventor documents.
pub const OLE_COMPOUND_FILE_MAGIC: &[u8; 8] = b"\xD0\xCF\x11\xE0\xA1\xB1\x1A\xE1";

/// Storage-layer error for binary stream framing and unsupported platform probes.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum StorageError {
    InvalidOleHeader { len: usize },
    CorlissDecode(String),
    Unsupported(&'static str),
}

impl fmt::Display for StorageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidOleHeader { len } => write!(
                f,
                "OLE compound file ({len} bytes): expected 8-byte OLE2 magic header"
            ),
            Self::CorlissDecode(detail) => write!(f, "Corliss stream framing: {detail}"),
            Self::Unsupported(detail) => write!(f, "storage unsupported: {detail}"),
        }
    }
}

impl Error for StorageError {}

/// High-level summary of a probed Corliss OLE2 compound file without interpreting CAD recipes.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CorlissStreamSummary {
    pub kind_label: String,
    pub byte_len: usize,
}

/// Return `true` when `bytes` starts with the OLE2 Compound File magic header.
pub fn is_ole_compound_file(bytes: &[u8]) -> bool {
    bytes.starts_with(OLE_COMPOUND_FILE_MAGIC)
}

/// Probe and frame an OLE2 compound file through Corliss on native targets.
#[cfg(not(target_arch = "wasm32"))]
pub fn probe_corliss_streams(bytes: &[u8]) -> Result<CorlissStreamSummary, StorageError> {
    if !is_ole_compound_file(bytes) {
        return Err(StorageError::InvalidOleHeader { len: bytes.len() });
    }
    let doc = corliss::Document::from_bytes(bytes)
        .map_err(|err| StorageError::CorlissDecode(err.to_string()))?;
    let kind_label = format!("{:?}", doc.kind());
    Ok(CorlissStreamSummary {
        kind_label,
        byte_len: bytes.len(),
    })
}

/// Named decline on `wasm32` until upstream `corliss` adopts `web-time` (ADR-0043).
#[cfg(target_arch = "wasm32")]
pub fn probe_corliss_streams(_bytes: &[u8]) -> Result<CorlissStreamSummary, StorageError> {
    Err(StorageError::Unsupported(
        "Corliss OLE compound framing is unsupported on wasm32 until upstream corliss adopts web-time",
    ))
}
