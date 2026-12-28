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
    UpdateStatusInfo {
        current_version: status.current_version.clone(),
        channel: channel_to_wire(status.channel),
        origin: origin_to_wire(status.origin),
        phase: phase_to_wire(status.phase),
        available,
        staged_path: staged_path_string(status),
        last_checked_unix: status.last_checked_unix.map(Box::new),
        last_error: status.last_error.clone().unwrap_or_default(),
    }
}

fn staged_path_string(status: &UpdateStatus) -> String {
    status
        .staged_path
        .as_ref()
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_default()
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

/// Result of dispatching one live `application.*Update*` wire request.
pub(crate) struct UpdaterWireOutcome {
    pub reply: Vec<u8>,
    pub snapshot: Option<oblikovati_gui::SoftwareUpdateSnapshot>,
    pub should_exit: bool,
}

/// Dispatch live `application.*Update*` wire calls directly through [`super::RuntimeUpdater`].
pub(crate) fn dispatch_runtime_updater(
    updater: &mut super::RuntimeUpdater,
    engine: &mut oblikovati_gui::GuiFrameEngine,
    exit_requested: &mut bool,
    has_unsaved: bool,
    method: &str,
    request: &[u8],
) -> Option<Result<Vec<u8>, oblikovati_api::Error>> {
    let outcome = dispatch_updater_method(updater, has_unsaved, method, request)?;
    Some(outcome.map(|out| {
        if let Some(snap) = out.snapshot {
            engine.set_update_snapshot(snap);
        }
        *exit_requested |= out.should_exit;
        out.reply
    }))
}

/// Dispatch live `application.*Update*` wire calls without requiring a `GuiFrameEngine` borrow.
pub(crate) fn dispatch_updater_method(
    updater: &mut super::RuntimeUpdater,
    has_unsaved: bool,
    method: &str,
    request: &[u8],
) -> Option<Result<UpdaterWireOutcome, oblikovati_api::Error>> {
    let outcome = run_updater_method(updater, has_unsaved, method, request)?;
    Some(outcome.and_then(|(snapshot, should_exit)| {
        let reply =
            oblikovati_workspace::encode_wire_reply(&oblikovati_api::wire::UpdateStatusResult {
                status: updater.wire_status(),
            })?;
        Ok(UpdaterWireOutcome {
            reply,
            snapshot,
            should_exit,
        })
    }))
}

type UpdaterMethodResult =
    Result<(Option<oblikovati_gui::SoftwareUpdateSnapshot>, bool), oblikovati_api::Error>;

fn run_updater_method(
    updater: &mut super::RuntimeUpdater,
    has_unsaved: bool,
    method: &str,
    request: &[u8],
) -> Option<UpdaterMethodResult> {
    use oblikovati_api::wire as w;
    Some(match method {
        w::METHOD_APPLICATION_UPDATE_STATUS => Ok((None, false)),
        w::METHOD_APPLICATION_CHECK_UPDATES => {
            Ok((Some(updater.check_for_updates(has_unsaved).0), false))
        }
        w::METHOD_APPLICATION_DOWNLOAD_UPDATE => {
            Ok((Some(updater.download_update(has_unsaved).0), false))
        }
        w::METHOD_APPLICATION_APPLY_UPDATE => apply_updater_wire(updater, has_unsaved, request),
        w::METHOD_APPLICATION_SET_UPDATE_CHANNEL => set_channel_wire(updater, has_unsaved, request),
        _ => return None,
    })
}

fn apply_updater_wire(
    updater: &mut super::RuntimeUpdater,
    has_unsaved: bool,
    request: &[u8],
) -> Result<(Option<oblikovati_gui::SoftwareUpdateSnapshot>, bool), oblikovati_api::Error> {
    use oblikovati_api::wire::{ApplyUpdateArgs, METHOD_APPLICATION_APPLY_UPDATE};
    let args: ApplyUpdateArgs =
        oblikovati_workspace::decode_wire_arguments(METHOD_APPLICATION_APPLY_UPDATE, request)?;
    if args.privileged_pkg {
        let (snap, _) = updater.upgrade_via_package_manager(has_unsaved);
        return Ok((Some(snap), false));
    }
    let (snap, _, should_exit) = updater.apply_staged(has_unsaved);
    Ok((Some(snap), should_exit))
}

fn set_channel_wire(
    updater: &mut super::RuntimeUpdater,
    has_unsaved: bool,
    request: &[u8],
) -> Result<(Option<oblikovati_gui::SoftwareUpdateSnapshot>, bool), oblikovati_api::Error> {
    let args: oblikovati_api::wire::SetUpdateChannelArgs =
        oblikovati_workspace::decode_wire_arguments(
            oblikovati_api::wire::METHOD_APPLICATION_SET_UPDATE_CHANNEL,
            request,
        )?;
    let channel = wire_to_channel(&args.channel).map_err(oblikovati_api::Error)?;
    let snap = updater.set_channel(channel, has_unsaved);
    Ok((Some(snap), false))
}

fn encode_ok_wire_reply() -> Result<Vec<u8>, oblikovati_api::Error> {
    oblikovati_workspace::encode_wire_reply(&oblikovati_api::wire::OKResult { ok: true })
}

type CaptureFn<'a> = dyn FnMut() -> Result<oblikovati_viewport::ViewportCapture, String> + 'a;

/// Bridges [`DesktopRuntime`] display + updater fields into [`super::display_host::DisplayHost`].
pub(super) struct RuntimeDisplayAdapter<'a> {
    capture: &'a mut CaptureFn<'a>,
    document_area: Option<[u32; 4]>,
    pending_events: &'a mut Vec<oblikovati_viewport::ViewportEvent>,
    normal_debug: &'a mut bool,
    mesh_colors: &'a mut (bool, bool),
    updater: &'a mut super::RuntimeUpdater,
    engine: &'a mut oblikovati_gui::GuiFrameEngine,
    exit_requested: &'a mut bool,
    has_unsaved: bool,
}

struct DisplayHostParts<'a, F: oblikovati_workspace::DocumentFiles>(
    &'a mut oblikovati_workspace::Workspace<F>,
    &'a mut super::DesktopGuidSource,
    &'a str,
    RuntimeDisplayAdapter<'a>,
);

impl<F: oblikovati_workspace::DocumentFiles> super::DesktopRuntime<F> {
    pub(super) fn dispatch_wire_command_execute(
        &mut self,
        request: &[u8],
        capture: &mut CaptureFn<'_>,
    ) -> Result<Vec<u8>, oblikovati_api::Error> {
        use oblikovati_api::wire::{ExecuteCommandArgs, METHOD_COMMANDS_EXECUTE};
        let args: ExecuteCommandArgs =
            oblikovati_workspace::decode_wire_arguments(METHOD_COMMANDS_EXECUTE, request)?;
        let in_catalog = self.has_exact_catalog_command(&args.id);
        if self
            .try_builtin_workspace_command(&args.id)
            .map_err(oblikovati_api::Error)?
        {
            if in_catalog {
                let _ = self.call_display_host(METHOD_COMMANDS_EXECUTE, request, capture);
            }
            return encode_ok_wire_reply();
        }
        self.finish_wire_command_execute(&args.id, in_catalog, request, capture)
    }

    fn finish_wire_command_execute(
        &mut self,
        command_id: &str,
        in_catalog: bool,
        request: &[u8],
        capture: &mut CaptureFn<'_>,
    ) -> Result<Vec<u8>, oblikovati_api::Error> {
        if in_catalog {
            return self.execute_catalog_wire_command(command_id, request, capture);
        }
        self.start_command(command_id)
            .map_err(oblikovati_api::Error)?;
        encode_ok_wire_reply()
    }

    fn execute_catalog_wire_command(
        &mut self,
        command_id: &str,
        request: &[u8],
        capture: &mut CaptureFn<'_>,
    ) -> Result<Vec<u8>, oblikovati_api::Error> {
        if self.workspace.is_addin_command(command_id) {
            let method = oblikovati_api::wire::METHOD_COMMANDS_EXECUTE;
            return self.call_display_host(method, request, capture);
        }
        self.validate_catalog_command(command_id)?;
        self.start_command(command_id)
            .map_err(oblikovati_api::Error)?;
        self.workspace.record_catalog_command_executed(command_id);
        encode_ok_wire_reply()
    }

    fn validate_catalog_command(&self, command_id: &str) -> Result<(), oblikovati_api::Error> {
        let check = oblikovati_api::wire::ExecuteCommandArgs {
            id: command_id.to_owned(),
        };
        self.workspace
            .catalog()
            .execute(&check)
            .map(|_| ())
            .map_err(|c| oblikovati_api::Error(format!("commands.execute: {c}")))
    }

    fn has_exact_catalog_command(&self, command_id: &str) -> bool {
        self.workspace
            .catalog()
            .descriptors()
            .iter()
            .any(|d| d.id == command_id)
    }

    pub(super) fn call_display_host(
        &mut self,
        method: &str,
        request: &[u8],
        capture: &mut CaptureFn<'_>,
    ) -> Result<Vec<u8>, oblikovati_api::Error> {
        let has_unsaved = self.has_unsaved_documents();
        let DisplayHostParts(workspace, guids, version, mut surface) =
            self.display_host_parts(has_unsaved, capture);
        let host = super::DisplayHost::new(workspace, guids, &mut surface, version);
        oblikovati_api::client::Caller::call(&host, method, request)
    }

    pub(super) fn enrich_workspace_layout_reply(
        &self,
        method: &str,
        reply: Vec<u8>,
    ) -> Result<Vec<u8>, oblikovati_api::Error> {
        if method != oblikovati_api::wire::METHOD_UI_GET_WORKSPACE_LAYOUT {
            return Ok(reply);
        }
        let (Some(area), Some(extent)) =
            (self.frame.navigation.document_area, self.frame.pick.extent)
        else {
            return Ok(reply);
        };
        apply_live_dock_widths(method, reply, area, extent)
    }

    fn display_host_parts<'a>(
        &'a mut self,
        has_unsaved: bool,
        capture: &'a mut CaptureFn<'a>,
    ) -> DisplayHostParts<'a, F> {
        let surface = RuntimeDisplayAdapter {
            capture,
            document_area: self.frame.navigation.document_area,
            pending_events: &mut self.frame.pending_events,
            normal_debug: &mut self.frame.normal_debug,
            mesh_colors: &mut self.frame.mesh_colors,
            updater: &mut self.updater,
            engine: &mut self.shell,
            exit_requested: &mut self.frame.exit_requested,
            has_unsaved,
        };
        DisplayHostParts(&mut self.workspace, &mut self.guids, &self.version, surface)
    }
}

fn apply_live_dock_widths(
    method: &str,
    reply: Vec<u8>,
    [left, _, right, _]: [u32; 4],
    [width, _]: [u32; 2],
) -> Result<Vec<u8>, oblikovati_api::Error> {
    let mut layout: oblikovati_api::wire::WorkspaceLayoutSpec = serde_json::from_slice(&reply)
        .map_err(|cause| oblikovati_api::Error(format!("{method}: {cause}")))?;
    if layout.left_width_px == 0 {
        layout.left_width_px = i64::from(left);
    }
    if layout.right_width_px == 0 {
        layout.right_width_px = i64::from(width.saturating_sub(right));
    }
    serde_json::to_vec(&layout).map_err(|cause| oblikovati_api::Error(format!("{method}: {cause}")))
}

impl super::display_host::DisplaySurface for RuntimeDisplayAdapter<'_> {
    fn capture_framebuffer(&mut self) -> Result<oblikovati_viewport::ViewportCapture, String> {
        (self.capture)()
    }

    fn viewport_area(&self) -> Option<[u32; 4]> {
        self.document_area
    }

    fn push_event(&mut self, event: oblikovati_viewport::ViewportEvent) {
        let queue = &mut *self.pending_events;
        queue.push(event);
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
            self.engine,
            self.exit_requested,
            self.has_unsaved,
            method,
            request,
        )
    }
}
