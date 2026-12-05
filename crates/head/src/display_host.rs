// SPDX-License-Identifier: GPL-2.0-only
//! Thin `DesktopHost` composition root pairing `WorkspaceHost`, `GuiFrameEngine`,
//! `ViewportScene` / `ViewportCamera`, `DisplayHost` (`viewport.capture`), and `AccessKit` (T10 #4273).

use crate::accessibility::build_accessibility_tree;
use accesskit::TreeUpdate;
use oblikovati_api::{
    Error as ApiError, client::Caller, types::Environment, wire::SubmitCommandLineArgs,
};
use oblikovati_command_core::{
    CommandSlice, FocusState, InteractiveTool, PropertyPanelSpec, Surface, ToolInput,
    ToolStepOutcome,
};
use oblikovati_foundation::{DocumentKind, DomainError};
use oblikovati_gui::{
    BrowserFeatureRow, DockableWindowId, GuiFrameEngine, GuiFrameSnapshot, GuiIntent,
};
use oblikovati_part::{FeatureHealth, PartFeatureKind, edit_feature_tool, part_feature_slice};
use oblikovati_viewport::{
    ViewportCamera, ViewportEvent, ViewportNavigation, ViewportScene, build_scene_from_part,
    render_scene_rgba,
};
use oblikovati_workspace::{OpenDocument, Workspace, WorkspaceHost, decode_wire_arguments};
use serde_json::{Value, json};
use std::cell::RefCell;

/// Thin desktop composition loop owning ZERO modeling kernels and ZERO legacy `DesktopOwner` fields.
pub struct DesktopHost {
    host: WorkspaceHost,
    gui: RefCell<GuiFrameEngine>,
    camera: RefCell<ViewportCamera>,
    scene: RefCell<ViewportScene>,
    active_tool: RefCell<Option<Box<dyn InteractiveTool>>>,
    last_frame: RefCell<Option<GuiFrameSnapshot>>,
}

impl Default for DesktopHost {
    fn default() -> Self {
        Self::new(Workspace::new())
    }
}

impl DesktopHost {
    pub fn new(workspace: Workspace) -> Self {
        Self {
            host: WorkspaceHost::new(workspace),
            gui: RefCell::new(GuiFrameEngine::new()),
            camera: RefCell::new(ViewportCamera::home()),
            scene: RefCell::new(ViewportScene::default()),
            active_tool: RefCell::new(None),
            last_frame: RefCell::new(None),
        }
    }

    pub fn workspace_host(&self) -> &WorkspaceHost {
        &self.host
    }

    pub fn gui(&self) -> std::cell::Ref<'_, GuiFrameEngine> {
        self.gui.borrow()
    }

    pub fn gui_mut(&self) -> std::cell::RefMut<'_, GuiFrameEngine> {
        self.gui.borrow_mut()
    }

    pub fn camera(&self) -> ViewportCamera {
        *self.camera.borrow()
    }

    pub fn scene(&self) -> std::cell::Ref<'_, ViewportScene> {
        self.scene.borrow()
    }

    /// Execute one desktop composition frame: sync Model Browser, refresh viewport scene from
    /// immutable `EvaluatedPart` snapshot, and render declarative `GuiFrameSnapshot`.
    pub fn step_frame(&self, closing_window: Option<DockableWindowId>) -> GuiFrameSnapshot {
        self.sync_browser_and_scene();
        let env = self.active_environment();
        let panel_spec: Option<PropertyPanelSpec> =
            self.active_tool.borrow().as_ref().map(|t| t.panel_spec());
        let ws = self.host.workspace();
        let frame = self.gui.borrow_mut().build_frame(
            &ws.catalog,
            &ws.cmdline,
            env,
            panel_spec.as_ref(),
            closing_window,
        );
        *self.last_frame.borrow_mut() = Some(frame.clone());
        frame
    }

    /// Route one raw platform `ViewportEvent` through `KeyboardRouter`, `GuiFrameEngine`,
    /// and viewport camera navigation.
    pub fn dispatch_viewport_event(
        &self,
        event: ViewportEvent,
    ) -> Result<Option<GuiIntent>, DomainError> {
        match event {
            ViewportEvent::Key(ke) => {
                let focus = FocusState {
                    modal_text_widget_focused: self.gui.borrow().search.open,
                    tool_dimension_box_focused: self
                        .active_tool
                        .borrow()
                        .as_ref()
                        .is_some_and(|t| t.is_dimension_input_focused()),
                    keytips_active: false,
                    active_environment: self.active_environment(),
                    active_tool: self
                        .active_tool
                        .borrow()
                        .as_ref()
                        .map(|t| t.command_id().to_owned()),
                };
                let intent = {
                    let ws = self.host.workspace();
                    let decision = ws.catalog.keyboard().route(ke, &focus);
                    self.gui
                        .borrow_mut()
                        .handle_key_decision(decision, &ws.cmdline, &ws.catalog)
                };
                if let Some(ref i) = intent {
                    self.execute_intent(i.clone())?;
                }
                Ok(intent)
            }
            ViewportEvent::Wheel(w) => {
                let factor = if w.delta_y > 0.0 { 0.9 } else { 1.1 };
                ViewportNavigation::zoom(&mut self.camera.borrow_mut(), factor);
                Ok(None)
            }
            ViewportEvent::Pointer(_)
            | ViewportEvent::Resize { .. }
            | ViewportEvent::CloseRequested => Ok(None),
        }
    }

    /// Execute a `GuiIntent` (from Ribbon, Search Bar, Command Window, or Model Browser) on `Workspace`.
    pub fn execute_intent(&self, intent: GuiIntent) -> Result<(), DomainError> {
        match intent {
            GuiIntent::ExecuteCommand(command_id) => {
                let _ = self
                    .host
                    .dispatch_json("commands.execute", &json!({ "id": command_id }))?;
                if let Some(tool) = start_part_tool_for_command(&command_id) {
                    *self.active_tool.borrow_mut() = Some(tool);
                }
                Ok(())
            }
            GuiIntent::SubmitCommandLine(line) => {
                let mut ws_guard = self.host.workspace_mut();
                let ws = &mut *ws_guard;
                let res = ws
                    .cmdline
                    .submit(&SubmitCommandLineArgs { line }, &ws.catalog);
                if !res.error.is_empty() {
                    return Err(DomainError::invariant("CommandLine", res.error));
                }
                Ok(())
            }
            GuiIntent::EditFeature(feature_id) => {
                let tool = {
                    let ws = self.host.workspace();
                    let doc_id = ws.active_id().ok_or_else(|| {
                        DomainError::invariant("DesktopHost::EditFeature", "no active document")
                    })?;
                    let Some(OpenDocument::Part(session)) = ws.document(doc_id) else {
                        return Err(DomainError::invariant(
                            "DesktopHost::EditFeature",
                            "active document is not a Part",
                        ));
                    };
                    edit_feature_tool(&session.document, feature_id)?
                };
                *self.active_tool.borrow_mut() = Some(tool);
                self.gui
                    .borrow_mut()
                    .dock
                    .open_and_focus(DockableWindowId::PropertyPanel);
                Ok(())
            }
            GuiIntent::ToggleSuppressFeature { id, suppressed } => {
                let _ = self.host.dispatch_json(
                    "features.setSuppressed",
                    &json!({ "id": id.raw(), "suppressed": suppressed }),
                )?;
                Ok(())
            }
            GuiIntent::DeleteFeature(id) => {
                let _ = self
                    .host
                    .dispatch_json("features.delete", &json!({ "id": id.raw() }))?;
                Ok(())
            }
            GuiIntent::PanelFieldEdit { field, value } => {
                if let Some(tool) = self.active_tool.borrow_mut().as_mut() {
                    let _ = tool.apply_input(ToolInput::PanelFieldEdit { field, value })?;
                }
                Ok(())
            }
            GuiIntent::ToolConfirm | GuiIntent::ToolApplyAndNew => {
                let outcome = self
                    .active_tool
                    .borrow_mut()
                    .as_mut()
                    .map(|t| t.apply_input(ToolInput::Confirm))
                    .transpose()?;
                if matches!(outcome, Some(ToolStepOutcome::Commit { .. })) {
                    *self.active_tool.borrow_mut() = None;
                }
                Ok(())
            }
            GuiIntent::ToolCancel => {
                if let Some(tool) = self.active_tool.borrow_mut().as_mut() {
                    let _ = tool.apply_input(ToolInput::Cancel)?;
                }
                *self.active_tool.borrow_mut() = None;
                Ok(())
            }
            GuiIntent::RestoreViewportFocus => {
                self.gui.borrow_mut().command_window.focused = false;
                Ok(())
            }
        }
    }

    /// Encode the rendered RGBA framebuffer as PNG bytes (`DisplayHost` / `viewport.capture`).
    pub fn capture_viewport_png(&self, width: u32, height: u32) -> Result<Vec<u8>, String> {
        self.sync_browser_and_scene();
        let capture = render_scene_rgba(&self.scene.borrow(), &self.camera.borrow(), width, height);
        let mut png_bytes = Vec::new();
        let mut encoder = png::Encoder::new(&mut png_bytes, capture.width, capture.height);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().map_err(|e| e.to_string())?;
        writer
            .write_image_data(&capture.rgba)
            .map_err(|e| e.to_string())?;
        drop(writer);
        Ok(png_bytes)
    }

    /// Build the current AccessKit accessibility tree snapshot.
    pub fn accessibility_tree(&self) -> TreeUpdate {
        let frame = self
            .last_frame
            .borrow()
            .clone()
            .unwrap_or_else(|| self.step_frame(None));
        build_accessibility_tree(&self.gui.borrow(), &frame)
    }

    fn active_environment(&self) -> Environment {
        let ws = self.host.workspace();
        match ws
            .active_id()
            .and_then(|id| ws.document(id))
            .map(OpenDocument::kind)
        {
            Some(DocumentKind::Part) => Environment(1),
            Some(DocumentKind::Assembly) => Environment(3),
            Some(DocumentKind::Drawing) => Environment(4),
            _ => Environment(0),
        }
    }

    fn sync_browser_and_scene(&self) {
        let ws = self.host.workspace();
        let Some(active_id) = ws.active_id() else {
            return;
        };
        if let Some(OpenDocument::Part(session)) = ws.document(active_id) {
            let eval = ws.evaluated_part(active_id);
            let rows: Vec<BrowserFeatureRow> = session
                .document
                .features()
                .ordered()
                .into_iter()
                .map(|r| {
                    let healthy = eval
                        .as_ref()
                        .and_then(|e| e.health.get(&r.id))
                        .is_none_or(|h| !matches!(h, FeatureHealth::Failed(_)));
                    BrowserFeatureRow {
                        id: r.id,
                        name: r.name.clone(),
                        kind_label: format!("{:?}", r.kind()),
                        suppressed: r.suppressed,
                        healthy,
                    }
                })
                .collect();
            self.gui.borrow_mut().browser.set_rows(rows);
            if let Some(part_eval) = eval {
                *self.scene.borrow_mut() = build_scene_from_part(&part_eval);
            }
        }
    }
}

impl Caller for DesktopHost {
    fn call(&self, method: &str, request: &[u8]) -> Result<Vec<u8>, ApiError> {
        if method == "viewport.capture" {
            let params: Value = if request.is_empty() {
                json!({})
            } else {
                decode_wire_arguments(method, request)?
            };
            let w = params.get("width").and_then(Value::as_u64).unwrap_or(320) as u32;
            let h = params.get("height").and_then(Value::as_u64).unwrap_or(240) as u32;
            let bytes = self.capture_viewport_png(w, h).map_err(ApiError)?;
            return serde_json::to_vec(&json!({
                "width": w,
                "height": h,
                "png_bytes": bytes.len(),
            }))
            .map_err(|e| ApiError(e.to_string()));
        }
        self.host.call(method, request)
    }
}

fn start_part_tool_for_command(command_id: &str) -> Option<Box<dyn InteractiveTool>> {
    for &kind in PartFeatureKind::ALL {
        let slice = part_feature_slice(kind);
        if slice.command_descriptor().id == command_id
            && let Surface::Provided(tool) = slice.start_tool()
        {
            return Some(tool);
        }
    }
    None
}
