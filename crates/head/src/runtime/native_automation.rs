// SPDX-License-Identifier: GPL-2.0-only
//! Loopback TCP wire automation and M51 software-update bridge attached to the canonical
//! `NativeHeadWindow` + `GuiFrameEngine` desktop loop (`#4326`, `#4315`).

use super::{
    RuntimeUpdater,
    native_shell_surfaces::NativeShellSurfaces,
    updater_wire,
    wire_server::{AutomationTcpServer, WireRequest, WireResponse},
};
use crate::{HeadWindow, ScriptDocumentOwner, window_caller::WindowCaller};
use oblikovati_api::client::Caller;
use oblikovati_gui::{
    DeclarativeGuiEvent, GuiShellAction, SketchPanelKind, SoftwareUpdateSnapshot,
};
use oblikovati_viewport::ViewportWake;
use serde_json::Value;
use std::{
    io::Write,
    path::{Path, PathBuf},
};

/// Callback type capturing a fresh synchronous window PNG after flushing owner state.
pub(crate) type SyncCaptureFn<'a, D> =
    &'a mut dyn FnMut(&mut dyn HeadWindow, &mut D, &Path) -> Result<[u32; 2], String>;

/// Result of applying one [`DeclarativeGuiEvent`] against [`NativeAutomation`].
#[derive(Default)]
pub(crate) struct UpdaterEventEffect {
    pub snapshot: Option<SoftwareUpdateSnapshot>,
    pub open_modal: bool,
    pub request_exit: bool,
}

/// Summary of draining queued TCP automation requests during one native UI frame.
#[derive(Default)]
pub(crate) struct DrainRpcOutcome {
    pub changed: bool,
    pub latest_update_snapshot: Option<SoftwareUpdateSnapshot>,
    pub request_exit: bool,
}

/// Session-scoped updater + optional `--automation-listen` TCP wire bridge for `NativeHeadWindow`.
pub(crate) struct NativeAutomation {
    server: Option<AutomationTcpServer>,
    updater: RuntimeUpdater,
    catalog: oblikovati_command_core::CommandCatalog,
    shell_surfaces: NativeShellSurfaces,
    auto_update_check: bool,
    startup_update_checked: bool,
}

impl NativeAutomation {
    /// Construct a new session with an optional `--automation-listen` socket woken via `wake`.
    pub(crate) fn new(listen: Option<&str>, wake: ViewportWake) -> Result<Self, String> {
        let server = bind_optional_server(listen, wake)?;
        let updater = RuntimeUpdater::for_runtime(&build_version_string());
        let catalog = default_command_catalog();
        let auto_update_check = std::env::var("OBLIKOVATI_DISABLE_AUTO_UPDATE")
            .map(|v| v != "1")
            .unwrap_or(true);
        Ok(Self {
            server,
            updater,
            catalog,
            shell_surfaces: NativeShellSurfaces::load_from_env(),
            auto_update_check,
            startup_update_checked: false,
        })
    }

    /// Replace the updater backend in unit tests for hermetic verification.
    #[cfg(test)]
    pub(crate) fn set_updater_for_test(&mut self, updater: RuntimeUpdater) {
        self.updater = updater;
    }

    /// Return the bound automation TCP address when `--automation-listen` is active.
    #[cfg(test)]
    pub(crate) fn local_addr(&self) -> Option<std::net::SocketAddr> {
        self.server.as_ref().map(AutomationTcpServer::local_addr)
    }

    /// Return the current immutable software-update UI view-model.
    pub(crate) fn snapshot(&self, has_unsaved: bool) -> SoftwareUpdateSnapshot {
        self.updater.snapshot(has_unsaved)
    }

    /// Spawn a non-blocking one-shot background manifest check if auto-update is enabled.
    pub(crate) fn start_background_update_check(&mut self) -> bool {
        if !self.auto_update_check || self.startup_update_checked {
            return false;
        }
        self.startup_update_checked = true;
        self.updater.spawn_background_check();
        true
    }

    /// Poll for completion of the background startup update check without blocking.
    pub(crate) fn poll_background_update(
        &mut self,
        has_unsaved: bool,
    ) -> Option<(SoftwareUpdateSnapshot, String)> {
        self.updater.poll_background_check(has_unsaved)
    }

    /// Handle one software-update [`DeclarativeGuiEvent`] emitted by `GuiFrameEngine`.
    pub(crate) fn handle_declarative_event(
        &mut self,
        event: &DeclarativeGuiEvent,
        has_unsaved: bool,
    ) -> UpdaterEventEffect {
        if matches!(event, DeclarativeGuiEvent::OpenSoftwareUpdate) {
            return UpdaterEventEffect {
                snapshot: Some(self.updater.snapshot(has_unsaved)),
                open_modal: true,
                request_exit: false,
            };
        }
        self.handle_updater_mutation_event(event, has_unsaved)
    }

    fn handle_updater_mutation_event(
        &mut self,
        ev: &DeclarativeGuiEvent,
        dirty: bool,
    ) -> UpdaterEventEffect {
        match ev {
            DeclarativeGuiEvent::CheckForUpdates => self.check_or_download_effect(dirty, false),
            DeclarativeGuiEvent::DownloadUpdate => self.check_or_download_effect(dirty, true),
            DeclarativeGuiEvent::UpgradeViaPackageManager => {
                effect_with_snapshot(self.updater.upgrade_via_package_manager(dirty).0, false)
            }
            DeclarativeGuiEvent::ApplyUpdateAndRestart => {
                let (snap, _, exit) = self.updater.apply_staged(dirty);
                effect_with_snapshot(snap, exit && !dirty)
            }
            _ => UpdaterEventEffect::default(),
        }
    }

    fn check_or_download_effect(&mut self, dirty: bool, download: bool) -> UpdaterEventEffect {
        let snap = if download {
            self.updater.download_update(dirty).0
        } else {
            self.updater.check_for_updates(dirty).0
        };
        effect_with_snapshot(snap, false)
    }

    /// Drain all queued TCP wire automation calls against `owner` and `window`.
    pub(crate) fn drain_rpc<D: ScriptDocumentOwner>(
        &mut self,
        window: &mut dyn HeadWindow,
        owner: &mut D,
        sync_capture: SyncCaptureFn<'_, D>,
    ) -> Result<DrainRpcOutcome, String> {
        let Some(pending_list) = self.server.as_ref().map(AutomationTcpServer::drain_pending)
        else {
            return Ok(DrainRpcOutcome::default());
        };
        let mut out = DrainRpcOutcome::default();
        for pending in pending_list {
            let reply = self.dispatch_one(window, owner, sync_capture, &pending.request, &mut out);
            let _ = crate::frames::settle_after_wire_rpc(window, owner);
            pending.respond(reply);
            out.changed = true;
        }
        Ok(out)
    }

    fn dispatch_one<D: ScriptDocumentOwner>(
        &mut self,
        win: &mut dyn HeadWindow,
        owner: &mut D,
        sync_cap: SyncCaptureFn<'_, D>,
        req: &WireRequest,
        out: &mut DrainRpcOutcome,
    ) -> WireResponse {
        let Ok(payload) = serde_json::to_vec(&req.params) else {
            return WireResponse::err(req.id, "wire encode params failed");
        };
        let dirty = has_dirty_documents(owner);
        if let Some(reply) = self.try_dispatch_updater(req, &payload, dirty, out) {
            return reply;
        }
        if let Some(reply) = try_dispatch_sync_capture(req, &payload, win, owner, sync_cap) {
            return reply;
        }
        self.dispatch_ui_or_owner(req, &payload, dirty, win, owner)
    }

    fn dispatch_ui_or_owner<D: ScriptDocumentOwner>(
        &mut self,
        req: &WireRequest,
        payload: &[u8],
        dirty: bool,
        win: &mut dyn HeadWindow,
        owner: &mut D,
    ) -> WireResponse {
        if req.method == oblikovati_api::wire::METHOD_UI_SEARCH {
            return dispatch_merged_ui_search(&self.catalog, req, payload, win, owner);
        }
        if let Some(reply) = self.try_dispatch_builtin_command(req, payload, dirty, win) {
            return reply;
        }
        self.shell_surfaces
            .try_dispatch(req, payload, win, owner)
            .unwrap_or_else(|| dispatch_window_caller(req, payload, win, owner))
    }

    fn try_dispatch_updater(
        &mut self,
        req: &WireRequest,
        payload: &[u8],
        has_unsaved: bool,
        out: &mut DrainRpcOutcome,
    ) -> Option<WireResponse> {
        let res = updater_wire::dispatch_updater_method(
            &mut self.updater,
            has_unsaved,
            &req.method,
            payload,
        )?;
        Some(match res {
            Ok(outcome) => apply_updater_outcome(req.id, outcome, out),
            Err(err) => WireResponse::err(req.id, err.to_string()),
        })
    }

    fn try_dispatch_builtin_command(
        &mut self,
        req: &WireRequest,
        payload: &[u8],
        dirty: bool,
        window: &mut dyn HeadWindow,
    ) -> Option<WireResponse> {
        let id = decode_execute_command_id(&req.method, payload)?;
        if !self.open_builtin_window_surface(&id, dirty, window) {
            return None;
        }
        ok_wire_response(req.id)
    }

    fn open_builtin_window_surface(
        &self,
        command_id: &str,
        has_unsaved: bool,
        window: &mut dyn HeadWindow,
    ) -> bool {
        if command_id == "Help.CheckForUpdates" {
            window.set_software_update_snapshot(self.updater.snapshot(has_unsaved));
            window.open_software_update_modal();
            return true;
        }
        let Some(kind) = oblikovati_gui::ShellPanelKind::from_command_id(command_id) else {
            return false;
        };
        window.open_shell_panel(kind);
        true
    }
}

fn decode_execute_command_id(method: &str, payload: &[u8]) -> Option<String> {
    use oblikovati_api::wire::{ExecuteCommandArgs, METHOD_COMMANDS_EXECUTE};
    if method != METHOD_COMMANDS_EXECUTE {
        return None;
    }
    oblikovati_automation::decode_wire_arguments::<ExecuteCommandArgs>(method, payload)
        .ok()
        .map(|a| a.id)
}

fn ok_wire_response(id: u64) -> Option<WireResponse> {
    let val = serde_json::to_value(oblikovati_api::wire::OKResult { ok: true }).ok()?;
    Some(WireResponse::ok(id, val))
}

fn default_command_catalog() -> oblikovati_command_core::CommandCatalog {
    oblikovati_workspace::Workspace::new(oblikovati_workspace::MemoryDocumentFiles::default())
        .catalog()
        .clone()
}

fn apply_updater_outcome(
    req_id: u64,
    outcome: updater_wire::UpdaterWireOutcome,
    out: &mut DrainRpcOutcome,
) -> WireResponse {
    if let Some(snapshot) = outcome.snapshot {
        out.latest_update_snapshot = Some(snapshot);
    }
    out.request_exit |= outcome.should_exit;
    decode_wire_reply(req_id, &outcome.reply)
}

fn effect_with_snapshot(snap: SoftwareUpdateSnapshot, request_exit: bool) -> UpdaterEventEffect {
    UpdaterEventEffect {
        snapshot: Some(snap),
        open_modal: false,
        request_exit,
    }
}

fn bind_optional_server(
    listen: Option<&str>,
    wake: ViewportWake,
) -> Result<Option<AutomationTcpServer>, String> {
    let Some(addr) = listen else {
        return Ok(None);
    };
    let server = AutomationTcpServer::bind_with_wake(addr, Some(wake))?;
    let mut stdout = std::io::stdout().lock();
    let _ = writeln!(stdout, "OBK_AUTOMATION_ADDR={}", server.local_addr());
    let _ = stdout.flush();
    Ok(Some(server))
}

fn has_dirty_documents<D: ScriptDocumentOwner>(owner: &mut D) -> bool {
    owner
        .gui_command_state()
        .is_ok_and(|state| state.documents.iter().any(|doc| doc.dirty))
}

fn dispatch_merged_ui_search<D: ScriptDocumentOwner>(
    catalog: &oblikovati_command_core::CommandCatalog,
    req: &WireRequest,
    payload: &[u8],
    window: &mut dyn HeadWindow,
    owner: &mut D,
) -> WireResponse {
    use oblikovati_api::wire::{METHOD_UI_SEARCH, SearchCommandsArgs};
    let Ok(args) = oblikovati_automation::decode_wire_arguments::<SearchCommandsArgs>(
        METHOD_UI_SEARCH,
        payload,
    ) else {
        return WireResponse::err(req.id, "invalid ui.search args");
    };
    let mut hits = catalog.search(&args).commands.unwrap_or_default();
    merge_native_ui_search_hits(&mut hits, payload, window, owner);
    encode_search_reply(req.id, hits)
}

fn encode_search_reply(id: u64, hits: Vec<oblikovati_api::wire::CommandInfo>) -> WireResponse {
    let reply = oblikovati_api::wire::SearchCommandsResult {
        commands: Some(hits),
    };
    serde_json::to_value(reply).map_or_else(
        |e| WireResponse::err(id, e.to_string()),
        |v| WireResponse::ok(id, v),
    )
}

fn merge_native_ui_search_hits<D: ScriptDocumentOwner>(
    hits: &mut Vec<oblikovati_api::wire::CommandInfo>,
    payload: &[u8],
    window: &mut dyn HeadWindow,
    owner: &mut D,
) {
    use oblikovati_api::wire::{METHOD_UI_SEARCH, SearchCommandsResult};
    let slots = owner.document_camera_slots();
    let Ok(bytes) = WindowCaller::new(owner, window, slots).call(METHOD_UI_SEARCH, payload) else {
        return;
    };
    let Ok(native) = serde_json::from_slice::<SearchCommandsResult>(&bytes) else {
        return;
    };
    for cmd in native.commands.unwrap_or_default() {
        if !hits.iter().any(|existing| existing.id == cmd.id) {
            hits.push(cmd);
        }
    }
}

fn dispatch_window_caller<D: ScriptDocumentOwner>(
    req: &WireRequest,
    payload: &[u8],
    window: &mut dyn HeadWindow,
    owner: &mut D,
) -> WireResponse {
    crate::camera_automation::stage_document_cameras(window, owner);
    let slots = owner.document_camera_slots();
    let result = WindowCaller::new(owner, window, slots).call(&req.method, payload);
    match result {
        Ok(bytes) => decode_wire_reply(req.id, &bytes),
        Err(err) => try_open_unmapped_sketch_panel(req, payload, window)
            .unwrap_or_else(|| WireResponse::err(req.id, err.to_string())),
    }
}

fn try_open_unmapped_sketch_panel(
    req: &WireRequest,
    payload: &[u8],
    window: &mut dyn HeadWindow,
) -> Option<WireResponse> {
    use oblikovati_api::wire::{ExecuteCommandArgs, METHOD_COMMANDS_EXECUTE, OKResult};
    if req.method != METHOD_COMMANDS_EXECUTE {
        return None;
    }
    let args: ExecuteCommandArgs =
        oblikovati_automation::decode_wire_arguments(METHOD_COMMANDS_EXECUTE, payload).ok()?;
    if GuiShellAction::from_command_id(&args.id).is_some() {
        return None;
    }
    let kind = SketchPanelKind::from_command_id(&args.id)?;
    window.open_sketch_panel(kind);
    let val = serde_json::to_value(OKResult { ok: true }).ok()?;
    Some(WireResponse::ok(req.id, val))
}

fn try_dispatch_sync_capture<D: ScriptDocumentOwner>(
    req: &WireRequest,
    payload: &[u8],
    window: &mut dyn HeadWindow,
    owner: &mut D,
    sync_capture: SyncCaptureFn<'_, D>,
) -> Option<WireResponse> {
    let parsed = parse_capture_request(&req.method, payload)?;
    let (path, is_window) =
        match parsed.and_then(|(raw, win)| Ok((resolve_capture_path(&raw, win)?, win))) {
            Ok(ok) => ok,
            Err(err) => return Some(WireResponse::err(req.id, err)),
        };
    match sync_capture(window, owner, &path) {
        Ok(extent) => Some(encode_capture_response(req.id, &path, extent, is_window)),
        Err(err) => Some(WireResponse::err(req.id, err)),
    }
}

fn parse_capture_request(method: &str, payload: &[u8]) -> Option<Result<(String, bool), String>> {
    use oblikovati_api::wire::{
        CaptureViewportArgs, CaptureWindowArgs, METHOD_VIEWPORT_CAPTURE,
        METHOD_VIEWPORT_CAPTURE_WINDOW,
    };
    match method {
        METHOD_VIEWPORT_CAPTURE => Some(
            oblikovati_automation::decode_wire_arguments::<CaptureViewportArgs>(method, payload)
                .map(|args| (args.path, false))
                .map_err(|err| err.to_string()),
        ),
        METHOD_VIEWPORT_CAPTURE_WINDOW => Some(
            oblikovati_automation::decode_wire_arguments::<CaptureWindowArgs>(method, payload)
                .map(|args| (args.path, true))
                .map_err(|err| err.to_string()),
        ),
        _ => None,
    }
}

fn encode_capture_response(id: u64, path: &Path, ext: [u32; 2], is_win: bool) -> WireResponse {
    let p = path.to_string_lossy().into_owned();
    let (width, height) = (i64::from(ext[0]), i64::from(ext[1]));
    let res = if is_win {
        serde_json::to_value(oblikovati_api::wire::CaptureWindowResult {
            path: p,
            width,
            height,
        })
    } else {
        serde_json::to_value(oblikovati_api::wire::CaptureViewportResult {
            path: p,
            width,
            height,
        })
    };
    res.map_or_else(
        |err| WireResponse::err(id, format!("wire encode capture: {err}")),
        |val| WireResponse::ok(id, val),
    )
}

fn resolve_capture_path(value: &str, is_window: bool) -> Result<PathBuf, String> {
    if value.is_empty() {
        let kind = if is_window { "window" } else { "viewport" };
        return Ok(std::env::temp_dir().join(format!("oblikovati-{kind}.png")));
    }
    if value.ends_with(".png") {
        return Ok(PathBuf::from(value));
    }
    Err(format!(
        "viewport capture path {value:?}: expected a .png path"
    ))
}

fn decode_wire_reply(id: u64, reply_bytes: &[u8]) -> WireResponse {
    match serde_json::from_slice::<Value>(reply_bytes) {
        Ok(val) => WireResponse::ok(id, val),
        Err(err) => WireResponse::err(id, format!("wire decode reply: {err}")),
    }
}

fn build_version_string() -> String {
    oblikovati_cli::BuildIdentity::parse(oblikovati_cli::BUILD_MANIFEST)
        .map(|id| id.version)
        .unwrap_or_else(|_| "0.1.0".into())
}
