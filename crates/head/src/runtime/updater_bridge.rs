// SPDX-License-Identifier: GPL-2.0-only
//! Real `oblikovati-updater` runtime bridge driving `Software Update` actions from `DesktopRuntime`.

use oblikovati_cli::{
    resolve_feed_urls, resolve_native_sig_policy, resolve_pinned_keys,
    updater::{
        ApplyOutcome, Clock, CommandExecutor, FileSystem, HttpTransport, NativeSignatureVerifier,
        OriginProbe, OsCommandExecutor, OsFileSystem, OsSignatureVerifier, SystemClock,
        SystemHttpTransport, UpdateChannel, UpdatePhase, UpdateService, UpdateServiceConfig,
        UpdateStatus,
    },
};
use oblikovati_gui::SoftwareUpdateSnapshot;
use std::{
    path::{Path, PathBuf},
    sync::{
        Arc,
        mpsc::{self, Receiver, TryRecvError},
    },
};

/// Message returned when a user tries to restart/upgrade with dirty open documents.
pub(crate) const UNSAVED_DOCS_REFUSAL: &str =
    "Cannot restart to upgrade: save all modified documents first.";

/// Owns updater configuration, injectable OS ports, and latest `UpdateStatus` for `DesktopRuntime`.
pub struct RuntimeUpdater {
    config: UpdateServiceConfig,
    status: UpdateStatus,
    fs: Arc<dyn FileSystem>,
    http: Arc<dyn HttpTransport>,
    clock: Arc<dyn Clock>,
    cmd: Arc<dyn CommandExecutor>,
    sig_verifier: Option<Arc<dyn NativeSignatureVerifier>>,
    pending_check: Option<Receiver<(UpdateStatus, String)>>,
}

impl RuntimeUpdater {
    /// Construct the production updater bridge using compiled-in feed URLs and OS ports.
    pub fn for_runtime(version: &str) -> Self {
        let config = default_runtime_config(version);
        Self::with_ports(
            config,
            Box::new(OsFileSystem),
            Box::new(SystemHttpTransport),
            Box::new(SystemClock),
            Box::new(OsCommandExecutor),
            None,
        )
    }

    /// Construct an updater bridge with injected ports (for hermetic tests and custom feeds).
    pub fn with_ports(
        config: UpdateServiceConfig,
        fs: Box<dyn FileSystem>,
        http: Box<dyn HttpTransport>,
        clock: Box<dyn Clock>,
        cmd: Box<dyn CommandExecutor>,
        sig_verifier: Option<Box<dyn NativeSignatureVerifier>>,
    ) -> Self {
        let ports = SharedPorts::from_boxed(fs, http, clock, cmd, sig_verifier);
        Self::from_shared_ports(config, ports)
    }

    fn from_shared_ports(config: UpdateServiceConfig, ports: SharedPorts) -> Self {
        let status = ports.initial_status(&config);
        Self {
            config,
            status,
            fs: ports.fs,
            http: ports.http,
            clock: ports.clock,
            cmd: ports.cmd,
            sig_verifier: ports.sig_verifier,
            pending_check: None,
        }
    }

    /// Launch a non-blocking update check on a background thread (zero startup delay).
    pub fn spawn_background_check(&mut self) {
        if self.pending_check.is_some() {
            return;
        }
        let (tx, rx) = mpsc::channel();
        let (cfg, initial) = (self.config.clone(), self.status.clone());
        let ports = self.shared_ports();
        let _ = std::thread::Builder::new()
            .name("obk-update-check".into())
            .spawn(move || ports.run_check_job(cfg, initial, tx));
        self.pending_check = Some(rx);
    }

    fn shared_ports(&self) -> SharedPorts {
        SharedPorts {
            fs: Arc::clone(&self.fs),
            http: Arc::clone(&self.http),
            clock: Arc::clone(&self.clock),
            cmd: Arc::clone(&self.cmd),
            sig_verifier: self.sig_verifier.clone(),
        }
    }

    /// Non-blockingly harvest a completed background update check result, if ready.
    pub fn poll_background_check(
        &mut self,
        has_unsaved_docs: bool,
    ) -> Option<(SoftwareUpdateSnapshot, String)> {
        let rx = self.pending_check.as_ref()?;
        match rx.try_recv() {
            Ok((status, detail)) => {
                self.pending_check = None;
                self.status = status;
                let snap = project_snapshot(&self.status, has_unsaved_docs, Some(detail.clone()));
                Some((snap, detail))
            }
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => {
                self.pending_check = None;
                None
            }
        }
    }

    /// Project current updater status into the declarative `SoftwareUpdateSnapshot`.
    pub fn snapshot(&self, has_unsaved_docs: bool) -> SoftwareUpdateSnapshot {
        project_snapshot(&self.status, has_unsaved_docs, None)
    }

    /// Return the current updater status as an `oblikovati_api` [`UpdateStatusInfo`].
    pub fn wire_status(&self) -> oblikovati_api::types::UpdateStatusInfo {
        super::updater_wire::status_to_wire(&self.status)
    }

    /// Switch release channel, updating feed URLs and signature policy cleanly.
    pub fn set_channel(
        &mut self,
        channel: UpdateChannel,
        has_unsaved_docs: bool,
    ) -> SoftwareUpdateSnapshot {
        let (manifest_url, signature_url) = resolve_feed_urls(channel, None, None);
        self.config.channel = channel;
        self.config.manifest_url = manifest_url;
        self.config.signature_url = signature_url;
        self.config.native_sig_policy = resolve_native_sig_policy(channel);
        self.status.channel = channel;
        project_snapshot(&self.status, has_unsaved_docs, None)
    }

    /// Execute a real signed manifest check via `UpdateService`.
    pub fn check_for_updates(
        &mut self,
        has_unsaved_docs: bool,
    ) -> (SoftwareUpdateSnapshot, String) {
        let detail = format_check_outcome(self.with_service(|svc| svc.check_for_updates()));
        let snap = project_snapshot(&self.status, has_unsaved_docs, Some(detail.clone()));
        (snap, detail)
    }

    /// Download and SHA-256-verify the matched platform artifact via `UpdateService`.
    pub fn download_update(&mut self, has_unsaved_docs: bool) -> (SoftwareUpdateSnapshot, String) {
        let outcome = self.with_service(|svc| svc.download_available());
        let detail = match outcome {
            Ok(dl) => format!("Verified update staged ({} bytes)", dl.bytes_written),
            Err(err) => format!("Update download failed: {err}"),
        };
        let snap = project_snapshot(&self.status, has_unsaved_docs, Some(detail.clone()));
        (snap, detail)
    }

    /// Apply a staged update ONLY when all open documents are clean; returns `(snapshot, msg, should_exit)`.
    pub fn apply_staged(
        &mut self,
        has_unsaved_docs: bool,
    ) -> (SoftwareUpdateSnapshot, String, bool) {
        if has_unsaved_docs {
            let snap = project_snapshot(&self.status, true, Some(UNSAVED_DOCS_REFUSAL.to_owned()));
            return (snap, UNSAVED_DOCS_REFUSAL.to_owned(), false);
        }
        let outcome = self.with_service(|svc| svc.apply_staged());
        interpret_apply_outcome(&self.status, outcome)
    }

    /// Invoke the system package manager via `pkexec` when the install origin supports it.
    pub fn upgrade_via_package_manager(
        &mut self,
        has_unsaved_docs: bool,
    ) -> (SoftwareUpdateSnapshot, String) {
        if has_unsaved_docs {
            let snap = project_snapshot(&self.status, true, Some(UNSAVED_DOCS_REFUSAL.to_owned()));
            return (snap, UNSAVED_DOCS_REFUSAL.to_owned());
        }
        let detail = self.run_pkexec_upgrade();
        let snap = project_snapshot(&self.status, false, Some(detail.clone()));
        (snap, detail)
    }

    fn run_pkexec_upgrade(&self) -> String {
        let Some(action) = self
            .status
            .origin
            .package_manager_action(self.status.channel)
        else {
            return "Current installation is not managed by a system package manager".into();
        };
        let Some(priv_cmd) = action.privileged_command else {
            return format!("Run `{}` in a terminal to upgrade", action.command);
        };
        execute_pkexec_tokens(&priv_cmd, self.cmd.as_ref())
    }

    fn with_service<R>(&mut self, f: impl FnOnce(&mut UpdateService<'_>) -> R) -> R {
        let default_sig = OsSignatureVerifier::new(self.cmd.as_ref());
        let verifier: &dyn NativeSignatureVerifier =
            self.sig_verifier.as_deref().unwrap_or(&default_sig);
        let mut svc = UpdateService::new(
            self.config.clone(),
            self.fs.as_ref(),
            self.http.as_ref(),
            self.clock.as_ref(),
            self.cmd.as_ref(),
            verifier,
        );
        svc.restore_status(self.status.clone());
        let result = f(&mut svc);
        self.status = svc.status().clone();
        result
    }
}

fn execute_pkexec_tokens(priv_cmd: &str, cmd: &dyn CommandExecutor) -> String {
    let tokens: Vec<&str> = priv_cmd.split_whitespace().collect();
    let Some((prog, args)) = tokens.split_first() else {
        return "Privileged upgrade command is empty".into();
    };
    match cmd.run(prog, args) {
        Ok(out) if out.status == 0 => format!("Package manager upgrade completed: {priv_cmd}"),
        Ok(out) => format!("{prog} failed (exit {}): {}", out.status, out.stderr.trim()),
        Err(err) => format!("Failed to launch {prog}: {err}"),
    }
}

fn interpret_apply_outcome(
    status: &UpdateStatus,
    outcome: Result<ApplyOutcome, oblikovati_cli::updater::UpdaterError>,
) -> (SoftwareUpdateSnapshot, String, bool) {
    let (detail, should_exit) = apply_outcome_detail(outcome);
    let snap = project_snapshot(status, false, Some(detail.clone()));
    (snap, detail, should_exit)
}

fn apply_outcome_detail(
    outcome: Result<ApplyOutcome, oblikovati_cli::updater::UpdaterError>,
) -> (String, bool) {
    match outcome {
        Ok(ok) => apply_ok_detail(ok),
        Err(err) => (format!("Upgrade failed: {err}"), false),
    }
}

fn apply_ok_detail(outcome: ApplyOutcome) -> (String, bool) {
    match outcome {
        ApplyOutcome::Upgraded { version: v, .. } => {
            (format!("Upgraded to {v}; restarting..."), true)
        }
        ApplyOutcome::DeferredRestart { version: v, .. } => {
            (format!("Scheduled upgrade to {v}; restarting..."), true)
        }
        ApplyOutcome::RolledBack { reason: r } => {
            (format!("Upgrade rolled back automatically: {r}"), false)
        }
        ApplyOutcome::ManagedByPackageManager(a) => (
            format!("Managed by package manager: run `{}`", a.command),
            false,
        ),
    }
}

fn resolve_runtime_version(version: &str) -> String {
    if let Ok(override_ver) = std::env::var("OBLIKOVATI_UPDATE_CURRENT_VERSION")
        && !override_ver.is_empty()
    {
        return override_ver;
    }
    if oblikovati_cli::updater::compare_versions(version, version).is_ok() {
        return version.to_owned();
    }
    "0.0000000.0.0".to_owned()
}

fn format_check_outcome(
    outcome: Result<
        Option<oblikovati_cli::updater::AvailableUpdate>,
        oblikovati_cli::updater::UpdaterError,
    >,
) -> String {
    match outcome {
        Ok(Some(avail)) => format!("Update {} available", avail.product_version),
        Ok(None) => "Up to date".into(),
        Err(err) => format!("Update check failed: {err}"),
    }
}

/// Resolve `(active_path, backup_path, cli_verify_path)` for Linux, Windows, and macOS `.app` bundles.
pub fn resolve_runtime_paths(exe: &Path) -> (PathBuf, PathBuf, PathBuf) {
    let is_exe = exe
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("exe"));
    let cli = if is_exe {
        "oblikovati-cli.exe"
    } else {
        "oblikovati-cli"
    };
    let cli_path = exe
        .parent()
        .map_or_else(|| PathBuf::from(cli), |d| d.join(cli));
    if let Some(bundle) = macos_enclosing_app_bundle(exe) {
        return (bundle.to_path_buf(), macos_backup_bundle(bundle), cli_path);
    }
    (exe.to_path_buf(), exe.with_extension("bak"), cli_path)
}

fn macos_enclosing_app_bundle(exe: &Path) -> Option<&Path> {
    let macos_dir = exe.parent()?;
    if macos_dir.file_name().and_then(|n| n.to_str()) != Some("MacOS") {
        return None;
    }
    let contents = macos_dir.parent()?;
    if contents.file_name().and_then(|n| n.to_str()) != Some("Contents") {
        return None;
    }
    let bundle = contents.parent()?;
    bundle
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("app"))
        .then_some(bundle)
}

fn macos_backup_bundle(bundle: &Path) -> PathBuf {
    let stem = bundle
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("Oblikovati");
    let parent = bundle.parent().unwrap_or_else(|| Path::new("/"));
    parent.join(format!("{stem}.Backup.app"))
}

struct SharedPorts {
    fs: Arc<dyn FileSystem>,
    http: Arc<dyn HttpTransport>,
    clock: Arc<dyn Clock>,
    cmd: Arc<dyn CommandExecutor>,
    sig_verifier: Option<Arc<dyn NativeSignatureVerifier>>,
}

impl SharedPorts {
    fn from_boxed(
        fs: Box<dyn FileSystem>,
        http: Box<dyn HttpTransport>,
        clock: Box<dyn Clock>,
        cmd: Box<dyn CommandExecutor>,
        sig_verifier: Option<Box<dyn NativeSignatureVerifier>>,
    ) -> Self {
        Self {
            fs: Arc::from(fs),
            http: Arc::from(http),
            clock: Arc::from(clock),
            cmd: Arc::from(cmd),
            sig_verifier: sig_verifier.map(Arc::from),
        }
    }

    fn initial_status(&self, config: &UpdateServiceConfig) -> UpdateStatus {
        let default_sig = OsSignatureVerifier::new(self.cmd.as_ref());
        let verifier = self.sig_verifier.as_deref().unwrap_or(&default_sig);
        let svc = UpdateService::new(
            config.clone(),
            self.fs.as_ref(),
            self.http.as_ref(),
            self.clock.as_ref(),
            self.cmd.as_ref(),
            verifier,
        );
        svc.status().clone()
    }

    fn run_check_job(
        self,
        cfg: UpdateServiceConfig,
        initial: UpdateStatus,
        tx: mpsc::Sender<(UpdateStatus, String)>,
    ) {
        let default_sig = OsSignatureVerifier::new(self.cmd.as_ref());
        let verifier = self.sig_verifier.as_deref().unwrap_or(&default_sig);
        let mut svc = UpdateService::new(
            cfg,
            self.fs.as_ref(),
            self.http.as_ref(),
            self.clock.as_ref(),
            self.cmd.as_ref(),
            verifier,
        );
        svc.restore_status(initial);
        let detail = format_check_outcome(svc.check_for_updates());
        let _ = tx.send((svc.status().clone(), detail));
    }
}

fn default_runtime_config(version: &str) -> UpdateServiceConfig {
    let (current_version, channel, manifest_url, signature_url) = runtime_feed(version);
    let (exe, active_path, backup_path, cli_verify_path) = current_runtime_paths();
    UpdateServiceConfig {
        current_version,
        channel,
        manifest_url,
        signature_url,
        min_published_at_unix: 0,
        pinned_keys: resolve_pinned_keys(None, None),
        native_sig_policy: resolve_native_sig_policy(channel),
        probe: OriginProbe::current(exe, channel),
        target_platform: std::env::consts::OS.to_owned(),
        target_arch: std::env::consts::ARCH.to_owned(),
        staging_dir: resolve_staging_dir(),
        active_path,
        backup_path,
        cli_verify_path,
    }
}

fn runtime_feed(version: &str) -> (String, UpdateChannel, String, String) {
    let current = resolve_runtime_version(version);
    let channel = match current.contains("-nightly.") {
        true => UpdateChannel::Nightly,
        false => UpdateChannel::Stable,
    };
    let (manifest_url, signature_url) = resolve_feed_urls(channel, None, None);
    (current, channel, manifest_url, signature_url)
}

fn current_runtime_paths() -> (PathBuf, PathBuf, PathBuf, PathBuf) {
    let exe = std::env::current_exe().unwrap_or_else(|_| PathBuf::from("oblikovati"));
    let (active, backup, cli) = resolve_runtime_paths(&exe);
    (exe, active, backup, cli)
}

fn resolve_staging_dir() -> PathBuf {
    std::env::var_os("OBLIKOVATI_UPDATE_STAGING_DIR")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| std::env::temp_dir().join("oblikovati-updates"))
}

fn project_snapshot(
    status: &UpdateStatus,
    has_unsaved_documents: bool,
    detail_override: Option<String>,
) -> SoftwareUpdateSnapshot {
    let action = status.origin.package_manager_action(status.channel);
    SoftwareUpdateSnapshot {
        current_version: status.current_version.clone(),
        channel: status.channel.as_str().to_owned(),
        origin_badge: status.origin.badge_label().to_owned(),
        package_manager_command: action.as_ref().map(|a| a.command.clone()),
        privileged_package_command: action.and_then(|a| a.privileged_command),
        available_version: status.available.as_ref().map(|a| a.product_version.clone()),
        release_notes_summary: String::new(),
        download_progress: phase_download_progress(status.phase),
        ready_to_apply: status.phase == UpdatePhase::ReadyToApply,
        has_unsaved_documents,
        status_detail: detail_override.unwrap_or_else(|| default_phase_detail(status)),
    }
}

const fn phase_download_progress(phase: UpdatePhase) -> Option<f32> {
    match phase {
        UpdatePhase::Downloading => Some(0.5),
        UpdatePhase::ReadyToApply => Some(1.0),
        _ => None,
    }
}

fn default_phase_detail(status: &UpdateStatus) -> String {
    if let Some(err) = &status.last_error {
        return err.clone();
    }
    match status.phase {
        UpdatePhase::Idle | UpdatePhase::UpToDate => "Up to date".into(),
        UpdatePhase::Checking => "Checking for updates...".into(),
        UpdatePhase::UpdateAvailable => "Update available".into(),
        UpdatePhase::Downloading => "Downloading verified update...".into(),
        UpdatePhase::ReadyToApply => "Verified update ready to install".into(),
        UpdatePhase::Applying => "Applying update...".into(),
        UpdatePhase::Failed => "Update check failed".into(),
    }
}
