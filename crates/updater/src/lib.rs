// SPDX-License-Identifier: GPL-2.0-only
#![cfg_attr(test, allow(unused_crate_dependencies))]
//! Bounded-Context facade for `oblikovati-updater` (`ADR-0049`, `#4314`).
//!
//! Provides runtime `InstallOrigin` detection, dual-layer cryptographic
//! verification (Ed25519 manifest + native OS code signatures), resumable
//! staged downloads, and atomic swap/rollback across Linux, Windows, and macOS.
//!
//! ```
//! use oblikovati_updater::{InstallOrigin, UpdateChannel};
//! assert!(InstallOrigin::LinuxDeb.is_package_managed());
//! assert!(!InstallOrigin::WindowsMsiPerUser.is_package_managed());
//! assert_eq!(UpdateChannel::Stable.linux_package_name(), "oblikovati");
//! ```

mod apply;
mod digest_text;
mod download;
mod error;
mod http_transport;
#[cfg(test)]
mod http_transport_tests;
mod macos_bundle;
mod manifest;
mod native_sig;
#[cfg(windows)]
mod native_sig_win32;
mod origin;
mod ports;
mod service;
mod windows_msi;

pub use apply::{ApplyOutcome, ApplyRequest, apply_staged_update, rollback_from_backup};
pub use download::{DownloadOutcome, download_verified_artifact, staged_part_path};
pub use error::UpdaterError;
pub use manifest::{
    ManifestPolicy, PinnedDep, PinnedKeys, UPDATE_MANIFEST_FORMAT, UpdateArtifact, UpdateManifest,
    compare_versions, is_allowed_update_url, verify_signed_manifest,
};
pub use native_sig::{NativeSignaturePolicy, NativeSignatureVerifier, OsSignatureVerifier};
pub use origin::{
    InstallOrigin, OriginProbe, PackageManagerAction, UpdateChannel, detect_install_origin,
};
pub use ports::{
    Clock, CommandExecutor, CommandOutput, FileSystem, HttpTransport, OsCommandExecutor,
    OsFileSystem, RangeChunk, SystemClock, SystemHttpTransport,
};
pub use service::{
    AvailableUpdate, UpdatePhase, UpdateService, UpdateServiceConfig, UpdateStatus,
    manifest_version_for_host, select_artifact_for_origin,
};
