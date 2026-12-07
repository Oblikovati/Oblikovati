// SPDX-License-Identifier: GPL-2.0-only
//! High-level `UpdateService` coordinator for CLI and declarative desktop shell callers.

use crate::{
    apply::{ApplyOutcome, ApplyRequest, apply_staged_update, rollback_from_backup},
    download::{DownloadOutcome, download_verified_artifact},
    error::UpdaterError,
    manifest::{
        ManifestPolicy, PinnedKeys, UpdateArtifact, UpdateManifest, compare_versions,
        verify_signed_manifest,
    },
    native_sig::{NativeSignaturePolicy, NativeSignatureVerifier},
    origin::{
        InstallOrigin, OriginProbe, PackageManagerAction, UpdateChannel, detect_install_origin,
    },
    ports::{Clock, CommandExecutor, FileSystem, HttpTransport},
};
use serde::{Deserialize, Serialize};
use std::{cmp::Ordering, path::PathBuf};

/// Lifecycle phase reported to CLI and declarative `Software Update` UI.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum UpdatePhase {
    Idle,
    Checking,
    UpToDate,
    UpdateAvailable,
    Downloading,
    ReadyToApply,
    Applying,
    Failed,
}

/// Summary of an available verified update.
#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize)]
pub struct AvailableUpdate {
    pub product_version: String,
    pub channel: UpdateChannel,
    pub published_at_unix: u64,
    pub release_notes_sha256: String,
    pub artifact: Option<UpdateArtifact>,
    pub package_manager_action: Option<PackageManagerAction>,
}

/// Snapshot of current updater status.
#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize)]
pub struct UpdateStatus {
    pub current_version: String,
    pub channel: UpdateChannel,
    pub origin: InstallOrigin,
    pub phase: UpdatePhase,
    pub available: Option<AvailableUpdate>,
    pub staged_path: Option<PathBuf>,
    pub last_checked_unix: Option<u64>,
    pub last_error: Option<String>,
}

/// Configuration for `UpdateService`.
#[derive(Clone, Debug)]
pub struct UpdateServiceConfig {
    pub current_version: String,
    pub channel: UpdateChannel,
    pub manifest_url: String,
    pub signature_url: String,
    pub min_published_at_unix: u64,
    pub pinned_keys: PinnedKeys,
    pub native_sig_policy: NativeSignaturePolicy,
    pub probe: OriginProbe,
    pub target_platform: String,
    pub target_arch: String,
    pub staging_dir: PathBuf,
    pub active_path: PathBuf,
    pub backup_path: PathBuf,
    pub cli_verify_path: PathBuf,
}

/// Coordinates origin detection, manifest checks, resumable downloads, and atomic upgrades.
pub struct UpdateService<'a> {
    config: UpdateServiceConfig,
    status: UpdateStatus,
    fs: &'a dyn FileSystem,
    http: &'a dyn HttpTransport,
    clock: &'a dyn Clock,
    cmd: &'a dyn CommandExecutor,
    sig_verifier: &'a dyn NativeSignatureVerifier,
}

impl<'a> UpdateService<'a> {
    /// Construct a new service and detect the active `InstallOrigin`.
    pub fn new(
        config: UpdateServiceConfig,
        fs: &'a dyn FileSystem,
        http: &'a dyn HttpTransport,
        clock: &'a dyn Clock,
        cmd: &'a dyn CommandExecutor,
        sig_verifier: &'a dyn NativeSignatureVerifier,
    ) -> Self {
        let origin = detect_install_origin(&config.probe, fs, cmd);
        let status = UpdateStatus {
            current_version: config.current_version.clone(),
            channel: config.channel,
            origin,
            phase: UpdatePhase::Idle,
            available: None,
            staged_path: None,
            last_checked_unix: None,
            last_error: None,
        };
        Self {
            config,
            status,
            fs,
            http,
            clock,
            cmd,
            sig_verifier,
        }
    }

    /// Return the current updater status snapshot.
    pub fn status(&self) -> &UpdateStatus {
        &self.status
    }

    /// Switch the update channel (`stable` / `nightly`) and clear cached availability.
    pub fn set_channel(&mut self, channel: UpdateChannel) {
        self.config.channel = channel;
        self.config.probe.channel = channel;
        self.status.channel = channel;
        self.status.origin = detect_install_origin(&self.config.probe, self.fs, self.cmd);
        self.status.phase = UpdatePhase::Idle;
        self.status.available = None;
        self.status.staged_path = None;
    }

    /// Fetch and verify `update-manifest.json` + `.sig`, updating `status()`.
    pub fn check_for_updates(&mut self) -> Result<Option<AvailableUpdate>, UpdaterError> {
        self.status.phase = UpdatePhase::Checking;
        self.status.last_error = None;
        let result = self.fetch_and_verify_manifest();
        self.status.last_checked_unix = Some(self.clock.now_unix());
        match result {
            Ok(manifest) => self.record_checked_manifest(manifest),
            Err(err) => {
                self.status.phase = UpdatePhase::Failed;
                self.status.last_error = Some(err.to_string());
                Err(err)
            }
        }
    }

    /// Download and SHA-256-verify the matched platform artifact into `staging_dir`.
    pub fn download_available(&mut self) -> Result<DownloadOutcome, UpdaterError> {
        let artifact = self
            .status
            .available
            .as_ref()
            .and_then(|a| a.artifact.clone())
            .ok_or_else(|| {
                UpdaterError::PolicyViolation(
                    "no downloadable artifact available for this platform".into(),
                )
            })?;
        self.status.phase = UpdatePhase::Downloading;
        let dest = self.config.staging_dir.join(format!(
            "oblikovati-{}-{}-{}.pkg",
            self.status.channel.as_str(),
            artifact.platform,
            artifact.arch
        ));
        let outcome = download_verified_artifact(&artifact, &dest, self.fs, self.http)?;
        self.status.staged_path = Some(outcome.staged_path.clone());
        self.status.phase = UpdatePhase::ReadyToApply;
        Ok(outcome)
    }

    /// Apply the staged update (or emit package-manager instructions if package-managed).
    pub fn apply_staged(&mut self) -> Result<ApplyOutcome, UpdaterError> {
        if let Some(action) = self
            .status
            .origin
            .package_manager_action(self.status.channel)
        {
            return Ok(ApplyOutcome::ManagedByPackageManager(action));
        }
        let staged =
            self.status.staged_path.clone().ok_or_else(|| {
                UpdaterError::UpgradeFailed("no staged update ready to apply".into())
            })?;
        let target_version = self
            .status
            .available
            .as_ref()
            .map(|a| a.product_version.clone())
            .ok_or_else(|| UpdaterError::UpgradeFailed("no available update metadata".into()))?;
        self.status.phase = UpdatePhase::Applying;
        let req = ApplyRequest {
            origin: self.status.origin,
            channel: self.status.channel,
            active_path: self.config.active_path.clone(),
            staged_path: staged,
            backup_path: self.config.backup_path.clone(),
            target_version,
            cli_verify_path: self.config.cli_verify_path.clone(),
        };
        let outcome = apply_staged_update(
            &req,
            self.fs,
            self.cmd,
            self.sig_verifier,
            &self.config.native_sig_policy,
        )?;
        if matches!(outcome, ApplyOutcome::Upgraded { .. }) {
            self.status.phase = UpdatePhase::UpToDate;
        }
        Ok(outcome)
    }

    /// Restore the previous installation from `backup_path`.
    pub fn rollback(&self) -> Result<(), UpdaterError> {
        rollback_from_backup(
            self.status.origin,
            &self.config.active_path,
            &self.config.backup_path,
            self.fs,
            self.cmd,
        )
    }

    fn fetch_and_verify_manifest(&self) -> Result<UpdateManifest, UpdaterError> {
        let bytes = self.http.get_bytes(&self.config.manifest_url)?;
        let sig_bytes = self.http.get_bytes(&self.config.signature_url)?;
        let sig_str = std::str::from_utf8(&sig_bytes)
            .map_err(|e| UpdaterError::SignatureFailed(format!("non-UTF8 signature: {e}")))?;
        let policy = ManifestPolicy {
            expected_channel: self.config.channel,
            current_version: self.config.current_version.clone(),
            min_published_at_unix: self.config.min_published_at_unix,
            keys: self.config.pinned_keys.clone(),
        };
        verify_signed_manifest(&bytes, sig_str, &policy)
    }

    fn record_checked_manifest(
        &mut self,
        manifest: UpdateManifest,
    ) -> Result<Option<AvailableUpdate>, UpdaterError> {
        if compare_versions(&manifest.product_version, &self.config.current_version)?
            != Ordering::Greater
        {
            self.status.phase = UpdatePhase::UpToDate;
            self.status.available = None;
            return Ok(None);
        }
        let artifact = select_artifact(
            &manifest,
            &self.config.target_platform,
            &self.config.target_arch,
        );
        let available = AvailableUpdate {
            product_version: manifest.product_version,
            channel: manifest.channel,
            published_at_unix: manifest.published_at_unix,
            release_notes_sha256: manifest.release_notes_sha256,
            artifact,
            package_manager_action: self
                .status
                .origin
                .package_manager_action(self.status.channel),
        };
        self.status.phase = UpdatePhase::UpdateAvailable;
        self.status.available = Some(available.clone());
        Ok(Some(available))
    }
}

fn select_artifact(
    manifest: &UpdateManifest,
    platform: &str,
    arch: &str,
) -> Option<UpdateArtifact> {
    manifest
        .artifacts
        .iter()
        .find(|a| a.platform == platform && a.arch == arch)
        .cloned()
}
