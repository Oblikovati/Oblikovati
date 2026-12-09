// SPDX-License-Identifier: GPL-2.0-only
//! Typed errors for `oblikovati-updater`.

use std::fmt;

/// Structured error returned by all `oblikovati-updater` operations.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum UpdaterError {
    InvalidManifest(String),
    SignatureFailed(String),
    PolicyViolation(String),
    Network(String),
    Integrity(String),
    NativeSignature(String),
    Io(String),
    UpgradeFailed(String),
    RollbackFailed(String),
}

impl fmt::Display for UpdaterError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidManifest(msg) => write!(f, "invalid update manifest: {msg}"),
            Self::SignatureFailed(msg) => write!(f, "signature verification failed: {msg}"),
            Self::PolicyViolation(msg) => write!(f, "update policy violation: {msg}"),
            Self::Network(msg) => write!(f, "network error: {msg}"),
            Self::Integrity(msg) => write!(f, "artifact integrity error: {msg}"),
            Self::NativeSignature(msg) => write!(f, "native OS signature error: {msg}"),
            Self::Io(msg) => write!(f, "filesystem error: {msg}"),
            Self::UpgradeFailed(msg) => write!(f, "upgrade failed: {msg}"),
            Self::RollbackFailed(msg) => write!(f, "rollback failed: {msg}"),
        }
    }
}

impl std::error::Error for UpdaterError {}
