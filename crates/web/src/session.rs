// SPDX-License-Identifier: GPL-2.0-only
//! Browser session coordinator bridging JSON wire calls, viewport camera/navigation,
//! and framebuffer capture onto `WorkspaceHost` and `oblikovati-viewport`.

use oblikovati_api::client::Caller;
use oblikovati_command_core::{FocusState, KeyEvent, KeyRouteDecision};
use oblikovati_viewport::{
    ViewportCamera, ViewportCapture, ViewportNavigation, ViewportScene, build_scene_from_part,
    render_scene_rgba,
};
use oblikovati_workspace::{Workspace, WorkspaceHost};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

/// Device pixel ratio and logical canvas dimensions for HiDPI browser rendering.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct WebDisplayScale {
    pub logical_width: u32,
    pub logical_height: u32,
    pub device_pixel_ratio: f32,
}

impl Default for WebDisplayScale {
    fn default() -> Self {
        Self {
            logical_width: 1280,
            logical_height: 720,
            device_pixel_ratio: 1.0,
        }
    }
}

impl WebDisplayScale {
    pub fn physical_size(self) -> (u32, u32) {
        let dpr = self.device_pixel_ratio.clamp(0.5, 4.0);
        (
            ((self.logical_width as f32) * dpr).round().max(1.0) as u32,
            ((self.logical_height as f32) * dpr).round().max(1.0) as u32,
        )
    }
}

/// Stateful browser CAD session owning one `WorkspaceHost` and viewport camera.
pub struct WebSession {
    host: WorkspaceHost,
    camera: ViewportCamera,
    scale: WebDisplayScale,
}

impl Default for WebSession {
    fn default() -> Self {
        Self::new()
    }
}

impl WebSession {
    pub fn new() -> Self {
        Self {
            host: WorkspaceHost::new(Workspace::new()),
            camera: ViewportCamera::home(),
            scale: WebDisplayScale::default(),
        }
    }

    pub fn host(&self) -> &WorkspaceHost {
        &self.host
    }

    pub fn camera(&self) -> ViewportCamera {
        self.camera
    }

    pub fn set_display_scale(&mut self, scale: WebDisplayScale) {
        self.scale = scale;
    }

    pub fn display_scale(&self) -> WebDisplayScale {
        self.scale
    }

    /// Execute any canonical JSON wire call against the underlying `WorkspaceHost`.
    pub fn call_json(&self, method: &str, args: &Value) -> Result<Value, String> {
        let req = serde_json::to_vec(args).map_err(|e| e.to_string())?;
        let rep = self.host.call(method, &req).map_err(|e| e.0)?;
        serde_json::from_slice(&rep).map_err(|e| e.to_string())
    }

    /// Forward a raw browser key event directly into `Workspace`'s `KeyboardRouter`.
    pub fn route_key(&self, event: KeyEvent, focus: &FocusState) -> KeyRouteDecision {
        self.host.workspace().catalog.keyboard().route(event, focus)
    }

    pub fn orbit(&mut self, delta_yaw: f64, delta_pitch: f64) {
        ViewportNavigation::orbit(&mut self.camera, delta_yaw, delta_pitch);
    }

    pub fn pan(&mut self, dx_cm: f64, dy_cm: f64) {
        ViewportNavigation::pan(&mut self.camera, dx_cm, dy_cm);
    }

    pub fn zoom(&mut self, factor: f64) {
        ViewportNavigation::zoom(&mut self.camera, factor);
    }

    /// Build the current `ViewportScene` from the active evaluated part snapshot.
    pub fn current_scene(&self) -> ViewportScene {
        let ws = self.host.workspace();
        ws.active_id()
            .and_then(|id| ws.evaluated_part(id))
            .map(|part| build_scene_from_part(&part))
            .unwrap_or_default()
    }

    /// Render the active scene at the configured physical canvas dimensions.
    pub fn render_frame(&self) -> ViewportCapture {
        let (w, h) = self.scale.physical_size();
        render_scene_rgba(&self.current_scene(), &self.camera, w, h)
    }

    /// Seed a sample parametric bracket part for instant browser demos.
    pub fn load_sample_bracket(&mut self) -> Result<Value, String> {
        self.call_json(
            "documents.new",
            &json!({ "kind": "part", "name": "SampleBracket" }),
        )?;
        self.call_json(
            "features.add",
            &json!({ "kind": "extrude", "distance_cm": 2.0 }),
        )?;
        self.call_json(
            "features.add",
            &json!({ "kind": "fillet", "radius_cm": 0.15 }),
        )?;
        self.call_json("part.evaluate", &json!({}))
    }
}
