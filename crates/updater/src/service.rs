// SPDX-License-Identifier: GPL-2.0-only
//! High-level `UpdateService` coordinator for CLI and declarative desktop shell callers.

use crate::{
    apply::{ApplyOutcome, ApplyRequest, apply_staged_update, rollback_from_backup},
    download::{DownloadOutcome, download_verified_artifact},
    error::UpdaterError,
    macos_bundle::{extract_macos_bundle, macos_sibling_bundle},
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
use std::{
    cmp::Ordering,
    path::{Path, PathBuf},
};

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
        let status = initial_status(&config, origin);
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

    /// Restore a previously captured [`UpdateStatus`] across short-lived service calls.
    pub fn restore_status(&mut self, status: UpdateStatus) {
        self.status = status;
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
        let (version, artifact) = self.require_downloadable_artifact()?;
        self.status.phase = UpdatePhase::Downloading;
        let dest = self.staged_download_dest(&artifact, &version);
        let mut outcome = download_verified_artifact(&artifact, &dest, self.fs, self.http)?;
        if self.status.origin == InstallOrigin::MacOsAppBundle {
            outcome.staged_path =
                self.prepare_macos_staged_bundle(&outcome.staged_path, &artifact)?;
        }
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
        let req = self.build_apply_request()?;
        self.status.phase = UpdatePhase::Applying;
        let outcome = apply_staged_update(
            &req,
            self.fs,
            self.cmd,
            self.sig_verifier,
            &self.config.native_sig_policy,
        )?;
        self.record_apply_outcome(&outcome);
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

    fn require_downloadable_artifact(&self) -> Result<(String, UpdateArtifact), UpdaterError> {
        let avail = self.status.available.as_ref().ok_or_else(|| {
            UpdaterError::PolicyViolation("no update metadata available to download".into())
        })?;
        let art = avail.artifact.clone().ok_or_else(|| {
            UpdaterError::PolicyViolation(
                "no downloadable artifact available for this platform".into(),
            )
        })?;
        Ok((avail.product_version.clone(), art))
    }

    fn staged_download_dest(&self, artifact: &UpdateArtifact, version: &str) -> PathBuf {
        let ext = artifact_file_extension(&artifact.install_kind);
        self.config.staging_dir.join(format!(
            "oblikovati-{}-{version}-{}-{}.{ext}",
            self.status.channel.as_str(),
            artifact.platform,
            artifact.arch
        ))
    }

    fn prepare_macos_staged_bundle(
        &self,
        downloaded: &Path,
        artifact: &UpdateArtifact,
    ) -> Result<PathBuf, UpdaterError> {
        let staged_app = macos_sibling_bundle(&self.config.active_path, "Staged")?;
        if self.fs.exists(&staged_app) {
            self.fs.remove_path(&staged_app)?;
        }
        extract_macos_bundle(
            downloaded,
            &artifact.install_kind,
            &staged_app,
            self.fs,
            self.cmd,
        )?;
        Ok(staged_app)
    }

    fn build_apply_request(&self) -> Result<ApplyRequest, UpdaterError> {
        let staged_path =
            self.status.staged_path.clone().ok_or_else(|| {
                UpdaterError::UpgradeFailed("no staged update ready to apply".into())
            })?;
        let target_version = self
            .status
            .available
            .as_ref()
            .map(|a| a.product_version.clone())
            .ok_or_else(|| UpdaterError::UpgradeFailed("no available update metadata".into()))?;
        Ok(ApplyRequest {
            origin: self.status.origin,
            channel: self.status.channel,
            active_path: self.config.active_path.clone(),
            staged_path,
            backup_path: self.config.backup_path.clone(),
            previous_msi_path: None,
            target_version,
            cli_verify_path: self.config.cli_verify_path.clone(),
        })
    }

    fn record_apply_outcome(&mut self, outcome: &ApplyOutcome) {
        if matches!(
            outcome,
            ApplyOutcome::Upgraded { .. } | ApplyOutcome::DeferredRestart { .. }
        ) {
            self.status.phase = UpdatePhase::UpToDate;
        }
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
        let Some(effective_version) = manifest_version_for_host(
            &manifest,
            &self.config.target_platform,
            &self.config.target_arch,
            self.status.origin,
        ) else {
            return Ok(self.mark_up_to_date());
        };
        if compare_versions(&effective_version, &self.config.current_version)? != Ordering::Greater
        {
            return Ok(self.mark_up_to_date());
        }
        let available = self.build_available_update(manifest, effective_version);
        self.status.phase = UpdatePhase::UpdateAvailable;
        self.status.available = Some(available.clone());
        Ok(Some(available))
    }

    fn mark_up_to_date(&mut self) -> Option<AvailableUpdate> {
        self.status.phase = UpdatePhase::UpToDate;
        self.status.available = None;
        None
    }

    fn build_available_update(
        &self,
        manifest: UpdateManifest,
        product_version: String,
    ) -> AvailableUpdate {
        let artifact = select_artifact_for_origin(
            &manifest,
            &self.config.target_platform,
            &self.config.target_arch,
            self.status.origin,
        );
        AvailableUpdate {
            product_version,
            channel: manifest.channel,
            published_at_unix: manifest.published_at_unix,
            release_notes_sha256: manifest.release_notes_sha256,
            artifact,
            package_manager_action: self
                .status
                .origin
                .package_manager_action(self.status.channel),
        }
    }
}

fn initial_status(config: &UpdateServiceConfig, origin: InstallOrigin) -> UpdateStatus {
    UpdateStatus {
        current_version: config.current_version.clone(),
        channel: config.channel,
        origin,
        phase: UpdatePhase::Idle,
        available: None,
        staged_path: None,
        last_checked_unix: None,
        last_error: None,
    }
}

fn artifact_file_extension(install_kind: &str) -> &str {
    match install_kind {
        "appimage" => "AppImage",
        "msi" => "msi",
        "zip" => "zip",
        "tar.gz" | "tgz" => "tar.gz",
        "dmg" => "dmg",
        "pkg" => "pkg",
        _ => "bin",
    }
}

/// Resolve the effective published product version for `(platform, arch, origin)` in `manifest`.
///
/// ```
/// use oblikovati_updater::{InstallOrigin, PinnedDep, UpdateArtifact, UpdateChannel, UpdateManifest, manifest_version_for_host};
/// let dep = PinnedDep { repository: "r".into(), version: "1.0".into(), revision: "a".repeat(40) };
/// let manifest = UpdateManifest {
///     format: 1,
///     channel: UpdateChannel::Nightly,
///     product_version: "0.0017000.2.0-nightly.26121018".into(),
///     published_at_unix: 1,
///     application_commit: "a".repeat(40),
///     minimum_from_version: None,
///     api: dep.clone(),
///     kernel: dep,
///     release_notes_sha256: "b".repeat(64),
///     artifacts: vec![UpdateArtifact {
///         platform: "windows".into(),
///         arch: "x86_64".into(),
///         install_kind: "msi".into(),
///         url: "https://downloads.oblikovati.org/a.msi".into(),
///         size_bytes: 10,
///         sha256: "c".repeat(64),
///         product_version: Some("0.0017000.1.0-nightly.26121012".into()),
///     }],
/// };
/// assert_eq!(
///     manifest_version_for_host(&manifest, "windows", "x86_64", InstallOrigin::WindowsMsiPerUser).as_deref(),
///     Some("0.0017000.1.0-nightly.26121012"),
/// );
/// assert_eq!(manifest_version_for_host(&manifest, "macos", "aarch64", InstallOrigin::MacOsAppBundle), None);
/// ```
pub fn manifest_version_for_host(
    manifest: &UpdateManifest,
    platform: &str,
    arch: &str,
    origin: InstallOrigin,
) -> Option<String> {
    if let Some(art) = select_artifact_for_origin(manifest, platform, arch, origin) {
        return Some(
            art.product_version
                .unwrap_or_else(|| manifest.product_version.clone()),
        );
    }
    if let Some(platform_art) = manifest.artifacts.iter().find(|a| a.platform == platform) {
        return Some(
            platform_art
                .product_version
                .clone()
                .unwrap_or_else(|| manifest.product_version.clone()),
        );
    }
    let has_per_platform_versions = manifest
        .artifacts
        .iter()
        .any(|a| a.product_version.is_some());
    (!has_per_platform_versions).then(|| manifest.product_version.clone())
}

/// Select the best artifact for `(platform, arch, origin)` excluding CLI-only archives.
pub fn select_artifact_for_origin(
    manifest: &UpdateManifest,
    platform: &str,
    arch: &str,
    origin: InstallOrigin,
) -> Option<UpdateArtifact> {
    let matching: Vec<&UpdateArtifact> = manifest
        .artifacts
        .iter()
        .filter(|a| {
            a.platform == platform
                && arch_matches(platform, arch, &a.arch)
                && a.install_kind != "cli"
        })
        .collect();
    for kind in preferred_install_kinds(origin) {
        if let Some(found) = matching.iter().find(|a| a.install_kind == *kind) {
            return Some((*found).clone());
        }
    }
    fallback_artifact(&matching, origin)
}

fn preferred_install_kinds(origin: InstallOrigin) -> &'static [&'static str] {
    match origin {
        InstallOrigin::LinuxAppImage => &["appimage"],
        InstallOrigin::LinuxStandalone => &["standalone", "tar.gz", "tgz"],
        InstallOrigin::LinuxDeb => &["deb"],
        InstallOrigin::LinuxRpm => &["rpm"],
        InstallOrigin::LinuxPacmanAur => &["standalone", "tar.gz", "tgz", "appimage"],
        InstallOrigin::WindowsMsiPerUser | InstallOrigin::WindowsMsiPerMachine => &["msi"],
        InstallOrigin::WindowsPortable => &["zip", "standalone"],
        InstallOrigin::MacOsAppBundle | InstallOrigin::MacOsHomebrewCask => {
            &["zip", "dmg", "tar.gz", "tgz"]
        }
    }
}

fn arch_matches(platform: &str, host_arch: &str, artifact_arch: &str) -> bool {
    artifact_arch == host_arch || (platform == "macos" && artifact_arch == "universal")
}

fn fallback_artifact(
    candidates: &[&UpdateArtifact],
    origin: InstallOrigin,
) -> Option<UpdateArtifact> {
    if matches!(
        origin,
        InstallOrigin::MacOsAppBundle | InstallOrigin::MacOsHomebrewCask
    ) {
        return candidates
            .iter()
            .find(|a| a.install_kind != "pkg")
            .or_else(|| candidates.first())
            .copied()
            .cloned();
    }
    candidates.first().copied().cloned()
}
