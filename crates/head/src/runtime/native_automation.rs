// SPDX-License-Identifier: GPL-2.0-only
//! Loopback TCP wire automation and M51 software-update bridge attached to the canonical
//! `NativeHeadWindow` + `GuiFrameEngine` desktop loop (`#4326`, `#4315`).

use super::{
    RuntimeUpdater, updater_wire,
    wire_server::{AutomationTcpServer, WireRequest, WireResponse},
};
use crate::{HeadWindow, ScriptDocumentOwner, window_caller::WindowCaller};
use oblikovati_api::client::Caller;
use oblikovati_gui::{DeclarativeGuiEvent, SoftwareUpdateSnapshot};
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
    studio_view: super::surfacing_wire::RuntimeStudioViewState,
    auto_update_check: bool,
    startup_update_checked: bool,
}

impl NativeAutomation {
    /// Construct a new session with an optional `--automation-listen` socket woken via `wake`.
    pub(crate) fn new(listen: Option<&str>, wake: ViewportWake) -> Result<Self, String> {
        let server = bind_optional_server(listen, wake)?;
        let version = build_version_string();
        let updater = RuntimeUpdater::for_runtime(&version);
        let catalog = oblikovati_workspace::Workspace::new(
            oblikovati_workspace::MemoryDocumentFiles::default(),
        )
        .catalog()
        .clone();
        let auto_update_check = std::env::var("OBLIKOVATI_DISABLE_AUTO_UPDATE")
            .map(|v| v != "1")
            .unwrap_or(true);
        Ok(Self {
            server,
            updater,
            catalog,
            studio_view: super::surfacing_wire::RuntimeStudioViewState::default(),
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
        match event {
            DeclarativeGuiEvent::OpenSoftwareUpdate => UpdaterEventEffect {
                snapshot: Some(self.updater.snapshot(has_unsaved)),
                open_modal: true,
                ..Default::default()
            },
            DeclarativeGuiEvent::CheckForUpdates => {
                let (snap, _) = self.updater.check_for_updates(has_unsaved);
                effect_with_snapshot(snap, false)
            }
            DeclarativeGuiEvent::DownloadUpdate => {
                let (snap, _) = self.updater.download_update(has_unsaved);
                effect_with_snapshot(snap, false)
            }
            DeclarativeGuiEvent::UpgradeViaPackageManager => {
                let (snap, _) = self.updater.upgrade_via_package_manager(has_unsaved);
                effect_with_snapshot(snap, false)
            }
            DeclarativeGuiEvent::ApplyUpdateAndRestart => {
                let (snap, _, exit) = self.updater.apply_staged(has_unsaved);
                effect_with_snapshot(snap, exit && !has_unsaved)
            }
            _ => UpdaterEventEffect::default(),
        }
    }

    /// Drain all queued TCP wire automation calls against `owner` and `window`.
    pub(crate) fn drain_rpc<D: ScriptDocumentOwner>(
        &mut self,
        window: &mut dyn HeadWindow,
        owner: &mut D,
        sync_capture: SyncCaptureFn<'_, D>,
    ) -> Result<DrainRpcOutcome, String> {
        let Some(server) = self.server.as_ref() else {
            return Ok(DrainRpcOutcome::default());
        };
        let mut out = DrainRpcOutcome::default();
        for pending in server.drain_pending() {
            let has_unsaved = has_dirty_documents(owner);
            let reply = self.dispatch_one(
                window,
                owner,
                sync_capture,
                has_unsaved,
                &pending.request,
                &mut out,
            );
            let _ = crate::frames::sync_after_wire_rpc(window, owner);
            pending.respond(reply);
            out.changed = true;
        }
        Ok(out)
    }

    fn dispatch_one<D: ScriptDocumentOwner>(
        &mut self,
        window: &mut dyn HeadWindow,
        owner: &mut D,
        sync_capture: SyncCaptureFn<'_, D>,
        has_unsaved: bool,
        req: &WireRequest,
        out: &mut DrainRpcOutcome,
    ) -> WireResponse {
        let payload = match serde_json::to_vec(&req.params) {
            Ok(bytes) => bytes,
            Err(err) => return WireResponse::err(req.id, format!("wire encode params: {err}")),
        };
        if let Some(reply) = self.try_dispatch_updater(req, &payload, has_unsaved, out) {
            return reply;
        }
        if let Some(reply) = try_dispatch_sync_capture(req, &payload, window, owner, sync_capture) {
            return reply;
        }
        if req.method == oblikovati_api::wire::METHOD_UI_SEARCH {
            return dispatch_merged_ui_search(&self.catalog, req, &payload, window, owner);
        }
        if let Some(reply) = self.try_dispatch_builtin_command(req, &payload, has_unsaved, window) {
            return reply;
        }
        if let Some(reply) = try_dispatch_wrapped_sketch_create(req, &payload, owner) {
            return reply;
        }
        if let Some(reply) =
            super::sketch_drag_wire::try_dispatch_certified_sketch_drag(req, &payload, owner)
        {
            return reply;
        }
        if let Some(reply) = self.studio_view.try_dispatch(req, &payload) {
            return reply;
        }
        if let Some(reply) =
            super::surfacing_wire::try_dispatch_runtime_surfacing(req, &payload, owner)
        {
            return reply;
        }
        dispatch_window_caller(req, &payload, window, owner)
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
            Ok(outcome) => {
                if let Some(snapshot) = outcome.snapshot {
                    out.latest_update_snapshot = Some(snapshot);
                }
                out.request_exit |= outcome.should_exit;
                decode_wire_reply(req.id, &outcome.reply)
            }
            Err(err) => WireResponse::err(req.id, err.to_string()),
        })
    }

    fn try_dispatch_builtin_command(
        &mut self,
        req: &WireRequest,
        payload: &[u8],
        has_unsaved: bool,
        window: &mut dyn HeadWindow,
    ) -> Option<WireResponse> {
        use oblikovati_api::wire::{ExecuteCommandArgs, METHOD_COMMANDS_EXECUTE, OKResult};
        if req.method != METHOD_COMMANDS_EXECUTE {
            return None;
        }
        let args: ExecuteCommandArgs =
            oblikovati_automation::decode_wire_arguments(METHOD_COMMANDS_EXECUTE, payload).ok()?;
        if args.id != "Help.CheckForUpdates" {
            return None;
        }
        window.set_software_update_snapshot(self.updater.snapshot(has_unsaved));
        window.open_software_update_modal();
        let val = serde_json::to_value(OKResult { ok: true }).ok()?;
        Some(WireResponse::ok(req.id, val))
    }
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
    use oblikovati_api::wire::{METHOD_UI_SEARCH, SearchCommandsArgs, SearchCommandsResult};
    let args: SearchCommandsArgs =
        match oblikovati_automation::decode_wire_arguments(METHOD_UI_SEARCH, payload) {
            Ok(args) => args,
            Err(err) => return WireResponse::err(req.id, err.to_string()),
        };
    let mut hits = catalog.search(&args).commands.unwrap_or_default();
    let slots = owner.document_camera_slots();
    if let Ok(bytes) = WindowCaller::new(owner, window, slots).call(METHOD_UI_SEARCH, payload)
        && let Ok(native) = serde_json::from_slice::<SearchCommandsResult>(&bytes)
    {
        for cmd in native.commands.unwrap_or_default() {
            if !hits.iter().any(|existing| existing.id == cmd.id) {
                hits.push(cmd);
            }
        }
    }
    match serde_json::to_value(SearchCommandsResult {
        commands: Some(hits),
    }) {
        Ok(val) => WireResponse::ok(req.id, val),
        Err(err) => WireResponse::err(req.id, format!("wire encode ui.search: {err}")),
    }
}

fn dispatch_window_caller<D: ScriptDocumentOwner>(
    req: &WireRequest,
    payload: &[u8],
    window: &mut dyn HeadWindow,
    owner: &mut D,
) -> WireResponse {
    let slots = owner.document_camera_slots();
    let caller = WindowCaller::new(owner, window, slots);
    match caller.call(&req.method, payload) {
        Ok(bytes) => decode_wire_reply(req.id, &bytes),
        Err(err) => WireResponse::err(req.id, err.to_string()),
    }
}

fn try_dispatch_sync_capture<D: ScriptDocumentOwner>(
    req: &WireRequest,
    payload: &[u8],
    window: &mut dyn HeadWindow,
    owner: &mut D,
    sync_capture: SyncCaptureFn<'_, D>,
) -> Option<WireResponse> {
    let (raw_path, is_window) = match parse_capture_request(&req.method, payload)? {
        Ok(parsed) => parsed,
        Err(err) => return Some(WireResponse::err(req.id, err)),
    };
    let path = match resolve_capture_path(&raw_path, is_window) {
        Ok(p) => p,
        Err(err) => return Some(WireResponse::err(req.id, err)),
    };
    let extent = match sync_capture(window, owner, &path) {
        Ok(ext) => ext,
        Err(err) => return Some(WireResponse::err(req.id, err)),
    };
    Some(encode_capture_response(req.id, &path, extent, is_window))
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

fn encode_capture_response(
    id: u64,
    path: &Path,
    extent: [u32; 2],
    is_window: bool,
) -> WireResponse {
    use oblikovati_api::wire::{CaptureViewportResult, CaptureWindowResult};
    let path_str = path.to_string_lossy().into_owned();
    let (width, height) = (i64::from(extent[0]), i64::from(extent[1]));
    let encoded = if is_window {
        serde_json::to_value(CaptureWindowResult {
            path: path_str,
            width,
            height,
        })
    } else {
        serde_json::to_value(CaptureViewportResult {
            path: path_str,
            width,
            height,
        })
    };
    match encoded {
        Ok(val) => WireResponse::ok(id, val),
        Err(err) => WireResponse::err(id, format!("wire encode capture: {err}")),
    }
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

fn try_dispatch_wrapped_sketch_create<D: ScriptDocumentOwner>(
    req: &WireRequest,
    payload: &[u8],
    owner: &mut D,
) -> Option<WireResponse> {
    if req.method != oblikovati_api::wire::METHOD_SKETCH_CREATE {
        return None;
    }
    let args: oblikovati_api::wire::CreateSketchArgs = serde_json::from_slice(payload).ok()?;
    let rest = args
        .plane
        .trim()
        .strip_prefix("wrapped:")
        .or_else(|| args.plane.trim().strip_prefix("face:"))?;
    let (hex_part, seam_angle) = match rest.split_once('@') {
        Some((h, a)) => match a.trim().parse::<f64>() {
            Ok(v) if v.is_finite() => (h.trim(), v),
            _ => {
                return Some(WireResponse::err(
                    req.id,
                    format!("sketch.create seam angle {a:?}: expected finite radians"),
                ));
            }
        },
        None => (rest.trim(), 0.0),
    };
    let key = match decode_hex_face_key(hex_part) {
        Ok(k) => k,
        Err(err) => return Some(WireResponse::err(req.id, err)),
    };
    match owner.create_wrapped_cylinder_sketch(key, seam_angle) {
        Ok(Some((sketch_index, plane))) => {
            let reply = oblikovati_api::wire::CreateSketchResult {
                sketch_index,
                plane,
            };
            Some(match serde_json::to_value(reply) {
                Ok(val) => WireResponse::ok(req.id, val),
                Err(err) => WireResponse::err(req.id, format!("wire encode sketch: {err}")),
            })
        }
        Ok(None) => None,
        Err(err) => Some(WireResponse::err(req.id, err)),
    }
}

fn decode_hex_face_key(hex: &str) -> Result<Vec<u8>, String> {
    if hex.is_empty() || !hex.len().is_multiple_of(2) {
        return Err(format!("hex face key {hex:?}: expected non-empty even hex"));
    }
    (0..hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).map_err(|e| format!("hex face key: {e}")))
        .collect()
}
