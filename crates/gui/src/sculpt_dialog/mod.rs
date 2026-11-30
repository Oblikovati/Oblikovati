// SPDX-License-Identifier: GPL-2.0-only
//! Dockable dialog for 3D Model > Surface > Sculpt (#3918).
mod controls;
pub mod types;

use crate::dockable_window::DockableWindow;
use crate::widget_abi;
use crate::{GuiAuthoringContext, GuiCommandState, GuiShellAction};
use imgui::Ui;
use oblikovati_model::feature::{
    FeatureId,
    sculpt::{SculptOperation, SculptSurfaceSelection, SculptSurfaceSide},
};
pub use types::{
    GuiSculptAction, GuiSculptEditSeed, GuiSculptPick, GuiSculptPickKind, GuiSculptPickMode,
    GuiSculptPreview, GuiSculptPreviewState, GuiSculptRequest,
};

pub(super) const PANEL_WINDOW_TITLE: &str = "Sculpt";

pub(crate) struct SculptDialog {
    dock: crate::dockable_lifecycle::DockableState,
    document: Option<u64>,
    pub(super) editing: Option<FeatureId>,
    pub(super) operation: SculptOperation,
    pub(super) surfaces: Vec<SculptSurfaceSelection>,
    pub(super) surface_names: Vec<String>,
    pub(super) target_solid: Option<Vec<u8>>,
    pub(super) target_solid_name: Option<String>,
    pub(super) preview_enabled: bool,
    pub(super) expanded: bool,
    pub(super) pick_mode: GuiSculptPickMode,
    attempted: Option<GuiSculptRequest>,
    pub(super) submitted: Option<GuiSculptRequest>,
    consumed_pick_seq: u64,
    last_browser_body: Option<String>,
}

impl Default for SculptDialog {
    fn default() -> Self {
        Self {
            dock: Default::default(),
            document: None,
            editing: None,
            operation: SculptOperation::Fill,
            surfaces: Vec::new(),
            surface_names: Vec::new(),
            target_solid: None,
            target_solid_name: None,
            preview_enabled: true,
            expanded: false,
            pick_mode: GuiSculptPickMode::Surfaces,
            attempted: None,
            submitted: None,
            consumed_pick_seq: 0,
            last_browser_body: None,
        }
    }
}

impl DockableWindow for SculptDialog {}

impl SculptDialog {
    pub(crate) fn register_dockable(
        &self,
        registry: &mut crate::dockable_lifecycle::DockRegistry,
    ) -> Result<(), String> {
        registry.register::<Self>(PANEL_WINDOW_TITLE, &self.dock)
    }

    pub(crate) fn open(
        &mut self,
        state: &GuiCommandState,
        edit: Option<FeatureId>,
        actions: &mut Vec<GuiShellAction>,
    ) {
        self.document = state.document;
        self.editing = edit;
        self.dock.set_open(self.document.is_some());
        self.attempted = None;
        self.submitted = None;
        self.preview_enabled = true;
        self.expanded = false;
        self.consumed_pick_seq = state.sculpt_pick.as_ref().map_or(0, |pick| pick.sequence);
        self.last_browser_body = state.selected_body_key.clone();
        if let Some(id) = edit
            && let Some(seed) = state
                .browser
                .as_ref()
                .and_then(|browser| browser.sculpt_edits.get(&id))
        {
            self.operation = seed.operation;
            self.surfaces = seed.surfaces.clone();
            self.surface_names = seed.surface_names.clone();
            self.target_solid = seed.target_solid.clone();
            self.target_solid_name = seed.target_solid_name.clone();
            self.pick_mode = GuiSculptPickMode::Surfaces;
            actions.push(GuiShellAction::Sculpt(GuiSculptAction::OpenEdit(id)));
            actions.push(GuiShellAction::Sculpt(GuiSculptAction::SetPickMode(
                self.pick_mode,
            )));
            return;
        }
        self.operation = SculptOperation::Fill;
        self.surfaces.clear();
        self.surface_names.clear();
        self.target_solid = None;
        self.target_solid_name = None;
        self.pick_mode = GuiSculptPickMode::Surfaces;
        actions.push(GuiShellAction::Sculpt(GuiSculptAction::Open));
        actions.push(GuiShellAction::Sculpt(GuiSculptAction::SetPickMode(
            self.pick_mode,
        )));
    }

    pub(crate) fn close(&mut self, actions: &mut Vec<GuiShellAction>) {
        if self.document.take().is_some() {
            self.dock.set_open(false);
            actions.push(GuiShellAction::Sculpt(GuiSculptAction::Clear));
        }
        self.editing = None;
        self.surfaces.clear();
        self.surface_names.clear();
        self.target_solid = None;
        self.target_solid_name = None;
        self.expanded = false;
        self.attempted = None;
        self.submitted = None;
    }

    pub(crate) fn synchronize(
        &mut self,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if self.document.is_none() {
            return;
        }
        if state.authoring != GuiAuthoringContext::Part || state.document != self.document {
            self.close(actions);
            return;
        }
        if let Some(submitted) = self.submitted.as_ref()
            && state.document_generation != Some(submitted.generation)
        {
            self.close(actions);
            return;
        }
        self.consume_picks(state, actions);
        self.request_preview(state, actions);
    }

    pub(super) fn set_pick_mode(
        &mut self,
        mode: GuiSculptPickMode,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if self.pick_mode != mode {
            self.pick_mode = mode;
            actions.push(GuiShellAction::Sculpt(GuiSculptAction::SetPickMode(mode)));
        }
    }

    pub(super) fn request(&self, state: &GuiCommandState) -> Option<GuiSculptRequest> {
        let document = self.document?;
        let generation = state.document_generation?;
        if self.surfaces.is_empty() {
            return None;
        }
        Some(GuiSculptRequest {
            document,
            generation,
            editing: self.editing,
            operation: self.operation,
            surfaces: self.surfaces.clone(),
            target_solid: if self.operation.requires_solid() {
                self.target_solid.clone()
            } else {
                None
            },
            preview_enabled: self.preview_enabled,
        })
    }

    fn consume_picks(&mut self, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
        if state.selected_body_key != self.last_browser_body {
            self.last_browser_body = state.selected_body_key.clone();
            if let Some(hex_key) = state.selected_body_key.as_deref()
                && let Some(browser) = state.browser.as_ref()
                && let Some(raw) = decode_hex_key(hex_key)
            {
                if let Some(body) = browser.surface_bodies.iter().find(|b| b.key == hex_key) {
                    let name = browser
                        .features
                        .iter()
                        .find(|f| f.id == body.feature)
                        .map_or_else(|| body.name.clone(), |f| f.name.clone());
                    self.add_surface(raw, name);
                    self.attempted = None;
                } else if self.operation.requires_solid()
                    && let Some(body) = browser.bodies.iter().find(|b| b.key == hex_key)
                {
                    let name = browser
                        .features
                        .iter()
                        .find(|f| f.id == body.feature)
                        .map_or_else(|| body.name.clone(), |f| f.name.clone());
                    self.target_solid = Some(raw);
                    self.target_solid_name = Some(name);
                    self.attempted = None;
                }
            }
        }
        let Some(pick) = &state.sculpt_pick else {
            return;
        };
        if pick.document != self.document.unwrap_or(0) || pick.sequence <= self.consumed_pick_seq {
            return;
        }
        self.consumed_pick_seq = pick.sequence;
        match &pick.kind {
            GuiSculptPickKind::Surface { key, name } => {
                self.add_surface(key.clone(), name.clone());
                if self.target_solid.is_none() && self.operation.requires_solid() {
                    self.set_pick_mode(GuiSculptPickMode::Solid, actions);
                }
                self.attempted = None;
            }
            GuiSculptPickKind::Solid { key, name } => {
                if self.operation.requires_solid() {
                    self.target_solid = Some(key.clone());
                    self.target_solid_name = Some(name.clone());
                    self.attempted = None;
                }
            }
        }
    }

    fn add_surface(&mut self, key: Vec<u8>, name: String) {
        if self.surfaces.iter().any(|s| s.body == key) {
            return;
        }
        self.surfaces.push(SculptSurfaceSelection {
            body: key,
            side: SculptSurfaceSide::Direction1,
        });
        self.surface_names.push(name);
    }

    pub(crate) fn panel(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        area: crate::application::document_creation::workspaces::WorkspaceArea,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if self.document.is_none() || state.authoring != GuiAuthoringContext::Part {
            return;
        }
        let mut close_requested = false;
        let max_h = (area.bottom - area.top - 24.0).max(200.0);
        let height = 340.0_f32.min(max_h);
        widget_abi::fit_viewport_properties(ui, PANEL_WINDOW_TITLE, area, [300.0, height]);
        let _border = crate::theme::property_window_border(ui);
        let mut open = true;
        Self::dockable_window(ui, PANEL_WINDOW_TITLE, &mut open).build(|| {
            crate::theme::floating_property_shadow(ui);
            let footer_h = 36.0;
            let body_h = (ui.content_region_avail()[1] - footer_h).max(80.0);
            ui.child_window("##sculpt-body")
                .size([0.0, body_h])
                .build(|| {
                    self.draw_operation_row(ui);
                    ui.separator();
                    self.draw_selectors(ui, actions);
                    ui.spacing();
                    self.draw_preview_and_expand_row(ui);
                    if self.expanded {
                        ui.separator();
                        self.draw_side_selection(ui);
                    }
                    if let Some(preview) = &state.sculpt_preview
                        && let GuiSculptPreview::Failed(msg) = &preview.result
                    {
                        ui.spacing();
                        ui.text_wrapped(msg);
                    }
                });
            ui.separator();
            close_requested = self.draw_footer(ui, state, actions);
        });
        if !open || close_requested {
            self.close(actions);
        }
    }

    fn request_preview(&mut self, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
        let request = self.request(state);
        if let Some(req) = request.as_ref()
            && !GuiShellAction::Sculpt(GuiSculptAction::Preview(Box::new(req.clone())))
                .enabled(state)
        {
            return;
        }
        if self.attempted != request {
            self.attempted = request.clone();
            match request {
                Some(req) => actions.push(GuiShellAction::Sculpt(GuiSculptAction::Preview(
                    Box::new(req),
                ))),
                None => actions.push(GuiShellAction::Sculpt(GuiSculptAction::Clear)),
            }
        }
    }
}

fn decode_hex_key(hex: &str) -> Option<Vec<u8>> {
    if !hex.len().is_multiple_of(2) {
        return None;
    }
    let mut bytes = Vec::with_capacity(hex.len() / 2);
    let raw = hex.as_bytes();
    for pair in raw.as_chunks::<2>().0 {
        let text = std::str::from_utf8(pair).ok()?;
        bytes.push(u8::from_str_radix(text, 16).ok()?);
    }
    Some(bytes)
}
