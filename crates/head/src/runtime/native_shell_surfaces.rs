// SPDX-License-Identifier: GPL-2.0-only
//! Session-scoped dockable-window, workspace-layout, status-bar, and live window-frame wire
//! persistence for `NativeAutomation` (`#4307`, `#4298` #12/#13/#16).

use super::wire_server::{WireRequest, WireResponse};
use crate::{HeadWindow, ScriptDocumentOwner};
use oblikovati_api::{types::WINDOW_NORMAL, wire::*};
use oblikovati_automation::decode_wire_arguments;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

const LAYOUT_STATE_FILE: &str = "shell-layout.json";

#[derive(Clone, Serialize, Deserialize)]
struct PersistedShellLayout {
    dockable_windows: Vec<DockableWindowSpec>,
    workspace_layout: WorkspaceLayoutSpec,
}

/// Session-persistent shell surfaces surviving per-request `WindowCaller` construction and restarts.
pub(crate) struct NativeShellSurfaces {
    dockable_windows: Vec<DockableWindowSpec>,
    workspace_layout: WorkspaceLayoutSpec,
    status_text: String,
    persist_path: Option<PathBuf>,
}

impl NativeShellSurfaces {
    /// Load persisted dockable windows and workspace layout from `OBK_CONFIG_DIR` when configured.
    pub(crate) fn load_from_env() -> Self {
        Self::with_persist_path(resolve_persist_path())
    }

    pub(crate) fn with_persist_path(persist_path: Option<PathBuf>) -> Self {
        let loaded = persist_path.as_ref().and_then(load_persisted);
        let (dockable_windows, workspace_layout) = match loaded {
            Some(saved) => (saved.dockable_windows, saved.workspace_layout),
            None => (Vec::new(), default_workspace_layout()),
        };
        Self {
            dockable_windows,
            workspace_layout,
            status_text: "Ready".into(),
            persist_path,
        }
    }

    /// Intercept stateful shell/docking/frame wire requests before stateless `WindowCaller` fallback.
    pub(crate) fn try_dispatch<D: ScriptDocumentOwner>(
        &mut self,
        req: &WireRequest,
        payload: &[u8],
        window: &mut dyn HeadWindow,
        owner: &mut D,
    ) -> Option<WireResponse> {
        let outcome = self.try_dispatch_state(&req.method, payload).or_else(|| {
            (req.method == METHOD_WINDOWS_LIST_FRAMES)
                .then(|| list_live_window_frames(window, owner))
        })?;
        Some(into_wire_response(req.id, outcome))
    }

    fn try_dispatch_state(
        &mut self,
        method: &str,
        payload: &[u8],
    ) -> Option<Result<serde_json::Value, String>> {
        Some(match method {
            METHOD_DOCKABLE_WINDOWS_SET => self.set_dockable_window(payload),
            METHOD_DOCKABLE_WINDOWS_SET_VISIBLE => self.set_dockable_visible(payload),
            METHOD_DOCKABLE_WINDOWS_DELETE => self.delete_dockable_window(payload),
            METHOD_DOCKABLE_WINDOWS_LIST => self.list_dockable_windows(),
            METHOD_UI_GET_WORKSPACE_LAYOUT => encode_json(&self.workspace_layout),
            METHOD_UI_SET_WORKSPACE_LAYOUT => self.set_workspace_layout(payload),
            METHOD_STATUS_GET_TEXT => self.get_status_text(),
            METHOD_STATUS_SET_TEXT => self.set_status_text(payload),
            _ => return None,
        })
    }

    fn set_dockable_window(&mut self, payload: &[u8]) -> Result<serde_json::Value, String> {
        let args: SetDockableWindowArgs =
            decode_wire_arguments(METHOD_DOCKABLE_WINDOWS_SET, payload).map_err(|e| e.0)?;
        validate_dockable_spec(&args.window)?;
        match self
            .dockable_windows
            .iter_mut()
            .find(|w| w.id == args.window.id)
        {
            Some(existing) => *existing = args.window,
            None => self.dockable_windows.push(args.window),
        }
        self.save_to_disk();
        encode_json(&OKResult { ok: true })
    }

    fn set_dockable_visible(&mut self, payload: &[u8]) -> Result<serde_json::Value, String> {
        let args: SetDockableWindowVisibleArgs =
            decode_wire_arguments(METHOD_DOCKABLE_WINDOWS_SET_VISIBLE, payload).map_err(|e| e.0)?;
        let item = self
            .dockable_windows
            .iter_mut()
            .find(|w| w.id == args.id)
            .ok_or_else(|| {
                format!(
                    "dockableWindows.setVisible: id {:?}: expected a registered dockable window id",
                    args.id
                )
            })?;
        item.visible = args.visible;
        self.save_to_disk();
        encode_json(&OKResult { ok: true })
    }

    fn delete_dockable_window(&mut self, payload: &[u8]) -> Result<serde_json::Value, String> {
        let args: DeleteDockableWindowArgs =
            decode_wire_arguments(METHOD_DOCKABLE_WINDOWS_DELETE, payload).map_err(|e| e.0)?;
        let before = self.dockable_windows.len();
        self.dockable_windows.retain(|w| w.id != args.id);
        if self.dockable_windows.len() == before {
            return Err(format!(
                "dockableWindows.delete: id {:?}: expected a registered dockable window id",
                args.id
            ));
        }
        self.save_to_disk();
        encode_json(&OKResult { ok: true })
    }

    fn list_dockable_windows(&self) -> Result<serde_json::Value, String> {
        encode_json(&ListDockableWindowsResult {
            windows: Some(self.dockable_windows.clone()),
        })
    }

    fn set_workspace_layout(&mut self, payload: &[u8]) -> Result<serde_json::Value, String> {
        let args: SetWorkspaceLayoutArgs =
            decode_wire_arguments(METHOD_UI_SET_WORKSPACE_LAYOUT, payload).map_err(|e| e.0)?;
        self.workspace_layout = args.layout;
        self.save_to_disk();
        encode_json(&OKResult { ok: true })
    }

    fn get_status_text(&self) -> Result<serde_json::Value, String> {
        encode_json(&StatusTextResult {
            text: self.status_text.clone(),
        })
    }

    fn set_status_text(&mut self, payload: &[u8]) -> Result<serde_json::Value, String> {
        let args: SetStatusTextArgs =
            decode_wire_arguments(METHOD_STATUS_SET_TEXT, payload).map_err(|e| e.0)?;
        self.status_text = args.text;
        encode_json(&OKResult { ok: true })
    }

    fn save_to_disk(&self) {
        let Some(path) = self.persist_path.as_ref() else {
            return;
        };
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let state = PersistedShellLayout {
            dockable_windows: self.dockable_windows.clone(),
            workspace_layout: self.workspace_layout.clone(),
        };
        if let Ok(bytes) = serde_json::to_vec_pretty(&state) {
            let _ = std::fs::write(path, bytes);
        }
    }
}

fn default_workspace_layout() -> WorkspaceLayoutSpec {
    WorkspaceLayoutSpec {
        left_width_px: 280,
        ..Default::default()
    }
}

fn resolve_persist_path() -> Option<PathBuf> {
    let dir = std::env::var_os("OBK_CONFIG_DIR")?;
    if dir.is_empty() {
        return None;
    }
    Some(PathBuf::from(dir).join(LAYOUT_STATE_FILE))
}

fn load_persisted(path: &PathBuf) -> Option<PersistedShellLayout> {
    let bytes = std::fs::read(path).ok()?;
    serde_json::from_slice(&bytes).ok()
}

fn validate_dockable_spec(spec: &DockableWindowSpec) -> Result<(), String> {
    if spec.id.trim().is_empty() || spec.title.trim().is_empty() {
        return Err(format!(
            "dockableWindows.set: id={:?}, title={:?}: expected non-empty id and title",
            spec.id, spec.title
        ));
    }
    Ok(())
}

fn list_live_window_frames<D: ScriptDocumentOwner>(
    window: &mut dyn HeadWindow,
    owner: &mut D,
) -> Result<serde_json::Value, String> {
    let [w, h] = read_live_extent(window);
    let frame = ViewFrameInfo {
        caption: active_window_caption(owner),
        state: WINDOW_NORMAL,
        width: i64::from(w),
        height: i64::from(h),
    };
    encode_json(&ListViewFramesResult {
        frames: Some(vec![frame]),
    })
}

fn read_live_extent(window: &mut dyn HeadWindow) -> [u32; 2] {
    window
        .window_capture_extent()
        .ok()
        .flatten()
        .filter(|e| e[0] > 0 && e[1] > 0)
        .unwrap_or([1280, 800])
}

fn active_window_caption<D: ScriptDocumentOwner>(owner: &mut D) -> String {
    let active_title = owner.gui_command_state().ok().and_then(|state| {
        state
            .documents
            .into_iter()
            .find(|d| d.active)
            .map(|d| d.name)
    });
    match active_title {
        Some(title) if !title.is_empty() => format!("Oblikovati - {title}"),
        _ => "Oblikovati".into(),
    }
}

fn encode_json<T: Serialize>(value: &T) -> Result<serde_json::Value, String> {
    serde_json::to_value(value).map_err(|e| format!("wire encode reply: {e}"))
}

fn into_wire_response(id: u64, res: Result<serde_json::Value, String>) -> WireResponse {
    match res {
        Ok(val) => WireResponse::ok(id, val),
        Err(err) => WireResponse::err(id, err),
    }
}
