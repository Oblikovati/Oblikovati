// SPDX-License-Identifier: GPL-2.0-only
//! Conversion between `oblikovati_updater` state and `oblikovati_api` v0.170.0 wire DTOs (`#4315`).

use oblikovati_api::types::{
    AvailableUpdateInfo, INSTALL_ORIGIN_LINUX_APP_IMAGE, INSTALL_ORIGIN_LINUX_DEB,
    INSTALL_ORIGIN_LINUX_PACMAN_AUR, INSTALL_ORIGIN_LINUX_RPM, INSTALL_ORIGIN_LINUX_STANDALONE,
    INSTALL_ORIGIN_MAC_OS_APP_BUNDLE, INSTALL_ORIGIN_MAC_OS_HOMEBREW_CASK,
    INSTALL_ORIGIN_WINDOWS_MSI_PER_MACHINE, INSTALL_ORIGIN_WINDOWS_MSI_PER_USER,
    INSTALL_ORIGIN_WINDOWS_PORTABLE, InstallOriginKind, UPDATE_CHANNEL_NIGHTLY,
    UPDATE_CHANNEL_STABLE, UPDATE_PHASE_APPLYING, UPDATE_PHASE_CHECKING, UPDATE_PHASE_DOWNLOADING,
    UPDATE_PHASE_FAILED, UPDATE_PHASE_IDLE, UPDATE_PHASE_READY_TO_APPLY, UPDATE_PHASE_UP_TO_DATE,
    UPDATE_PHASE_UPDATE_AVAILABLE, UpdateChannel as WireChannel, UpdatePhase as WirePhase,
    UpdateStatusInfo,
};
use oblikovati_cli::updater::{
    AvailableUpdate, InstallOrigin, UpdateChannel, UpdatePhase, UpdateStatus,
};

/// Convert an internal [`UpdateStatus`] into the public [`UpdateStatusInfo`] wire DTO.
pub(crate) fn status_to_wire(status: &UpdateStatus) -> UpdateStatusInfo {
    let pm_cmd = package_manager_cmd(status);
    let available = status
        .available
        .as_ref()
        .map(|a| Box::new(available_to_wire(a, pm_cmd)));
    let staged_path = status
        .staged_path
        .as_ref()
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_default();
    UpdateStatusInfo {
        current_version: status.current_version.clone(),
        channel: channel_to_wire(status.channel),
        origin: origin_to_wire(status.origin),
        phase: phase_to_wire(status.phase),
        available,
        staged_path,
        last_checked_unix: status.last_checked_unix.map(Box::new),
        last_error: status.last_error.clone().unwrap_or_default(),
    }
}

fn package_manager_cmd(status: &UpdateStatus) -> String {
    status
        .origin
        .package_manager_action(status.channel)
        .map(|a| a.command)
        .unwrap_or_default()
}

/// Parse an `oblikovati_api` [`WireChannel`] into an internal [`UpdateChannel`].
pub(crate) fn wire_to_channel(channel: &WireChannel) -> Result<UpdateChannel, String> {
    match channel.0.as_ref() {
        "stable" => Ok(UpdateChannel::Stable),
        "nightly" => Ok(UpdateChannel::Nightly),
        other => Err(format!(
            "update channel {other:?}: expected \"stable\" or \"nightly\""
        )),
    }
}

fn available_to_wire(avail: &AvailableUpdate, pm_cmd: String) -> AvailableUpdateInfo {
    AvailableUpdateInfo {
        product_version: avail.product_version.clone(),
        channel: channel_to_wire(avail.channel),
        published_at_unix: avail.published_at_unix,
        release_notes_sha256: avail.release_notes_sha256.clone(),
        package_manager_command: pm_cmd,
    }
}

fn channel_to_wire(channel: UpdateChannel) -> WireChannel {
    match channel {
        UpdateChannel::Stable => UPDATE_CHANNEL_STABLE,
        UpdateChannel::Nightly => UPDATE_CHANNEL_NIGHTLY,
    }
}

fn origin_to_wire(origin: InstallOrigin) -> InstallOriginKind {
    match origin {
        InstallOrigin::LinuxDeb => INSTALL_ORIGIN_LINUX_DEB,
        InstallOrigin::LinuxRpm => INSTALL_ORIGIN_LINUX_RPM,
        InstallOrigin::LinuxPacmanAur => INSTALL_ORIGIN_LINUX_PACMAN_AUR,
        InstallOrigin::LinuxAppImage => INSTALL_ORIGIN_LINUX_APP_IMAGE,
        InstallOrigin::LinuxStandalone => INSTALL_ORIGIN_LINUX_STANDALONE,
        InstallOrigin::WindowsMsiPerUser => INSTALL_ORIGIN_WINDOWS_MSI_PER_USER,
        InstallOrigin::WindowsMsiPerMachine => INSTALL_ORIGIN_WINDOWS_MSI_PER_MACHINE,
        InstallOrigin::WindowsPortable => INSTALL_ORIGIN_WINDOWS_PORTABLE,
        InstallOrigin::MacOsAppBundle => INSTALL_ORIGIN_MAC_OS_APP_BUNDLE,
        InstallOrigin::MacOsHomebrewCask => INSTALL_ORIGIN_MAC_OS_HOMEBREW_CASK,
    }
}

fn phase_to_wire(phase: UpdatePhase) -> WirePhase {
    match phase {
        UpdatePhase::Idle => UPDATE_PHASE_IDLE,
        UpdatePhase::Checking => UPDATE_PHASE_CHECKING,
        UpdatePhase::UpToDate => UPDATE_PHASE_UP_TO_DATE,
        UpdatePhase::UpdateAvailable => UPDATE_PHASE_UPDATE_AVAILABLE,
        UpdatePhase::Downloading => UPDATE_PHASE_DOWNLOADING,
        UpdatePhase::ReadyToApply => UPDATE_PHASE_READY_TO_APPLY,
        UpdatePhase::Applying => UPDATE_PHASE_APPLYING,
        UpdatePhase::Failed => UPDATE_PHASE_FAILED,
    }
}

/// Dispatch live `application.*Update*` wire calls directly through [`super::RuntimeUpdater`].
pub(crate) fn dispatch_runtime_updater(
    updater: &mut super::RuntimeUpdater,
    shell: &mut oblikovati_gui::DeclarativeDesktopShell,
    exit_requested: &mut bool,
    has_unsaved: bool,
    method: &str,
    request: &[u8],
) -> Option<Result<Vec<u8>, oblikovati_api::Error>> {
    let result = dispatch_method(updater, shell, exit_requested, has_unsaved, method, request)?;
    Some(result.and_then(|()| {
        oblikovati_workspace::encode_wire_reply(&oblikovati_api::wire::UpdateStatusResult {
            status: updater.wire_status(),
        })
    }))
}

fn dispatch_method(
    updater: &mut super::RuntimeUpdater,
    shell: &mut oblikovati_gui::DeclarativeDesktopShell,
    exit_requested: &mut bool,
    has_unsaved: bool,
    method: &str,
    request: &[u8],
) -> Option<Result<(), oblikovati_api::Error>> {
    use oblikovati_api::wire::*;
    match method {
        METHOD_APPLICATION_UPDATE_STATUS => Some(Ok(())),
        METHOD_APPLICATION_CHECK_UPDATES => Some(run_check_wire(updater, shell, has_unsaved)),
        METHOD_APPLICATION_DOWNLOAD_UPDATE => Some(run_download_wire(updater, shell, has_unsaved)),
        METHOD_APPLICATION_APPLY_UPDATE => Some(apply_updater_wire(
            updater,
            shell,
            exit_requested,
            has_unsaved,
            request,
        )),
        METHOD_APPLICATION_SET_UPDATE_CHANNEL => {
            Some(set_channel_wire(updater, shell, has_unsaved, request))
        }
        _ => None,
    }
}

fn run_check_wire(
    updater: &mut super::RuntimeUpdater,
    shell: &mut oblikovati_gui::DeclarativeDesktopShell,
    has_unsaved: bool,
) -> Result<(), oblikovati_api::Error> {
    let (snap, _) = updater.check_for_updates(has_unsaved);
    shell.set_update_snapshot(snap);
    Ok(())
}

fn run_download_wire(
    updater: &mut super::RuntimeUpdater,
    shell: &mut oblikovati_gui::DeclarativeDesktopShell,
    has_unsaved: bool,
) -> Result<(), oblikovati_api::Error> {
    let (snap, _) = updater.download_update(has_unsaved);
    shell.set_update_snapshot(snap);
    Ok(())
}

fn apply_updater_wire(
    updater: &mut super::RuntimeUpdater,
    shell: &mut oblikovati_gui::DeclarativeDesktopShell,
    exit_requested: &mut bool,
    has_unsaved: bool,
    request: &[u8],
) -> Result<(), oblikovati_api::Error> {
    use oblikovati_api::wire::{ApplyUpdateArgs, METHOD_APPLICATION_APPLY_UPDATE};
    let args: ApplyUpdateArgs =
        oblikovati_workspace::decode_wire_arguments(METHOD_APPLICATION_APPLY_UPDATE, request)?;
    if args.privileged_pkg {
        let (snap, _) = updater.upgrade_via_package_manager(has_unsaved);
        shell.set_update_snapshot(snap);
        return Ok(());
    }
    let (snap, _, should_exit) = updater.apply_staged(has_unsaved);
    shell.set_update_snapshot(snap);
    *exit_requested |= should_exit;
    Ok(())
}

fn set_channel_wire(
    updater: &mut super::RuntimeUpdater,
    shell: &mut oblikovati_gui::DeclarativeDesktopShell,
    has_unsaved: bool,
    request: &[u8],
) -> Result<(), oblikovati_api::Error> {
    let args: oblikovati_api::wire::SetUpdateChannelArgs =
        oblikovati_workspace::decode_wire_arguments(
            oblikovati_api::wire::METHOD_APPLICATION_SET_UPDATE_CHANNEL,
            request,
        )?;
    let channel = wire_to_channel(&args.channel).map_err(oblikovati_api::Error)?;
    let snap = updater.set_channel(channel, has_unsaved);
    shell.set_update_snapshot(snap);
    Ok(())
}

/// Bridges [`DesktopRuntime`] display + updater fields into [`super::display_host::DisplayHost`].
pub(crate) struct RuntimeDisplayAdapter<'a> {
    capture: &'a mut dyn FnMut() -> Result<oblikovati_viewport::ViewportCapture, String>,
    pending_events: &'a mut Vec<oblikovati_viewport::ViewportEvent>,
    normal_debug: &'a mut bool,
    mesh_colors: &'a mut (bool, bool),
    updater: &'a mut super::RuntimeUpdater,
    shell: &'a mut oblikovati_gui::DeclarativeDesktopShell,
    exit_requested: &'a mut bool,
    has_unsaved: bool,
}

impl<'a> RuntimeDisplayAdapter<'a> {
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn new(
        capture: &'a mut dyn FnMut() -> Result<oblikovati_viewport::ViewportCapture, String>,
        pending_events: &'a mut Vec<oblikovati_viewport::ViewportEvent>,
        normal_debug: &'a mut bool,
        mesh_colors: &'a mut (bool, bool),
        updater: &'a mut super::RuntimeUpdater,
        shell: &'a mut oblikovati_gui::DeclarativeDesktopShell,
        exit_requested: &'a mut bool,
        has_unsaved: bool,
    ) -> Self {
        Self {
            capture,
            pending_events,
            normal_debug,
            mesh_colors,
            updater,
            shell,
            exit_requested,
            has_unsaved,
        }
    }
}

impl super::display_host::DisplaySurface for RuntimeDisplayAdapter<'_> {
    fn capture_framebuffer(&mut self) -> Result<oblikovati_viewport::ViewportCapture, String> {
        (self.capture)()
    }

    fn push_event(&mut self, event: oblikovati_viewport::ViewportEvent) {
        self.pending_events.push(event);
    }

    fn set_normal_debug(&mut self, on: bool) {
        *self.normal_debug = on;
    }

    fn set_mesh_colors(&mut self, on: bool, per_triangle: bool) {
        *self.mesh_colors = (on, per_triangle);
    }

    fn handle_updater_wire(
        &mut self,
        method: &str,
        request: &[u8],
    ) -> Option<Result<Vec<u8>, oblikovati_api::Error>> {
        dispatch_runtime_updater(
            self.updater,
            self.shell,
            self.exit_requested,
            self.has_unsaved,
            method,
            request,
        )
    }
}
