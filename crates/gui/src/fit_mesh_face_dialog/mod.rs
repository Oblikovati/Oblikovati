// SPDX-License-Identifier: GPL-2.0-only
//! Dockable Properties panel and empty-mesh tip for Part Surface Fit Mesh Face (#3918).
mod controls;
mod redefine;
mod sliders;
pub mod types;

use crate::dockable_window::DockableWindow;
use crate::feature_properties::draw_properties_header;
use crate::icons::GuiRibbonIcons;
use crate::widget_abi;
use crate::{GuiAuthoringContext, GuiCommandState, GuiShellAction};
use imgui::Ui;
use oblikovati_model::feature::{FeatureId, fit_mesh_face::FitMeshFaceType};
use redefine::RedefineSurfacePanel;
pub use types::{
    GuiFitMeshFaceAction, GuiFitMeshFaceEditSeed, GuiFitMeshFacePick, GuiFitMeshFacePreview,
    GuiFitMeshFacePreviewState, GuiFitMeshFaceRequest,
};

pub(crate) struct FitMeshFaceDialog {
    dock: crate::dockable_lifecycle::DockableState,
    redefine: RedefineSurfacePanel,
    empty_mesh_tip: Option<u64>,
    document: Option<u64>,
    pub(super) editing: Option<FeatureId>,
    pub(super) target_body: Option<Vec<u8>>,
    pub(super) facets: Vec<Vec<u8>>,
    pub(super) selecting_facets: bool,
    // Session-retained controls preserved across Cancel/OK/Reopen/Repeat.
    pub(super) face_type: FitMeshFaceType,
    pub(super) brush_text: String,
    pub(super) tolerance_text: String,
    pub(super) recent_tolerances: Vec<String>,
    preview_hidden: bool,
    presets_shown: bool,
    attempted: Option<GuiFitMeshFaceRequest>,
    pub(super) submitted: Option<GuiFitMeshFaceRequest>,
    pub(super) reopen_after_commit: bool,
    consumed_pick_seq: u64,
}

impl Default for FitMeshFaceDialog {
    fn default() -> Self {
        Self {
            dock: Default::default(),
            redefine: RedefineSurfacePanel::default(),
            empty_mesh_tip: None,
            document: None,
            editing: None,
            target_body: None,
            facets: Vec::new(),
            selecting_facets: true,
            face_type: FitMeshFaceType::Automatic,
            brush_text: "6".to_string(),
            tolerance_text: "0.0010 mm".to_string(),
            recent_tolerances: vec!["0.0010 mm".to_string()],
            preview_hidden: false,
            presets_shown: false,
            attempted: None,
            submitted: None,
            reopen_after_commit: false,
            consumed_pick_seq: 0,
        }
    }
}

impl DockableWindow for FitMeshFaceDialog {}

impl FitMeshFaceDialog {
    pub(crate) fn register_dockable(
        &self,
        registry: &mut crate::dockable_lifecycle::DockRegistry,
    ) -> Result<(), String> {
        registry.register::<Self>("Fit Mesh Face", &self.dock)?;
        self.redefine.register_dockable(registry)
    }

    pub(crate) fn handle_open_action(
        &mut self,
        state: &GuiCommandState,
        action: GuiFitMeshFaceAction,
        actions: &mut Vec<GuiShellAction>,
    ) {
        match action {
            GuiFitMeshFaceAction::Open | GuiFitMeshFaceAction::OpenRepeat => {
                self.open(state, None, actions);
            }
            GuiFitMeshFaceAction::OpenEdit(feature) => {
                self.open(state, Some(feature), actions);
            }
            GuiFitMeshFaceAction::OpenRedefine(feature) => {
                self.close(actions);
                self.redefine.open(state, feature);
            }
            _ => {}
        }
    }

    pub(crate) fn open(
        &mut self,
        state: &GuiCommandState,
        edit: Option<FeatureId>,
        actions: &mut Vec<GuiShellAction>,
    ) {
        self.redefine.close();
        if edit.is_none() && !state.has_mesh_bodies {
            self.close(actions);
            self.empty_mesh_tip = state.document;
            return;
        }
        self.empty_mesh_tip = None;
        self.document = state.document;
        self.editing = edit;
        self.dock.set_open(self.document.is_some());
        self.attempted = None;
        self.submitted = None;
        self.reopen_after_commit = false;
        self.preview_hidden = false;
        self.selecting_facets = true;
        self.consumed_pick_seq = state.fit_mesh_face_pick.as_ref().map_or(0, |p| p.sequence);
        if let Some(id) = edit
            && let Some(seed) = state
                .browser
                .as_ref()
                .and_then(|browser| browser.fit_mesh_face_edits.get(&id))
        {
            self.target_body = Some(seed.target_body.clone());
            self.facets = seed.facets.clone();
            self.face_type = seed.face_type;
            self.brush_text = seed.brush_size.to_string();
            self.tolerance_text = sliders::format_tolerance_from_cm(seed.tolerance_cm);
            actions.push(GuiShellAction::FitMeshFace(GuiFitMeshFaceAction::OpenEdit(
                id,
            )));
            self.sync_owner_settings(actions);
            return;
        }
        self.target_body = None;
        self.facets.clear();
        if self.document.is_some() {
            actions.push(GuiShellAction::FitMeshFace(GuiFitMeshFaceAction::Open));
            self.sync_owner_settings(actions);
        }
    }

    fn sync_owner_settings(&self, actions: &mut Vec<GuiShellAction>) {
        actions.push(GuiShellAction::FitMeshFace(
            GuiFitMeshFaceAction::SetSelectingFacets(self.selecting_facets),
        ));
        if let Some(size) = self.parsed_brush_size() {
            actions.push(GuiShellAction::FitMeshFace(
                GuiFitMeshFaceAction::SetBrushSize(size),
            ));
        }
        if let Some(tol_cm) = self.parsed_tolerance_cm() {
            actions.push(GuiShellAction::FitMeshFace(
                GuiFitMeshFaceAction::SetTolerance(tol_cm),
            ));
        }
    }

    pub(crate) fn close(&mut self, actions: &mut Vec<GuiShellAction>) {
        self.empty_mesh_tip = None;
        self.redefine.close();
        if self.document.take().is_some() {
            self.dock.set_open(false);
            actions.push(GuiShellAction::FitMeshFace(GuiFitMeshFaceAction::Clear));
        }
        self.editing = None;
        self.target_body = None;
        self.facets.clear();
        self.attempted = None;
        self.submitted = None;
        self.reopen_after_commit = false;
    }

    pub(crate) fn synchronize(
        &mut self,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        self.redefine.synchronize(state);
        if self.empty_mesh_tip.is_some()
            && (self.empty_mesh_tip != state.document
                || state.authoring != GuiAuthoringContext::Part)
        {
            self.empty_mesh_tip = None;
        }
        if self.document.is_some()
            && (self.document != state.document || state.authoring != GuiAuthoringContext::Part)
        {
            self.close(actions);
            return;
        }
        if let Some(submitted) = &self.submitted
            && state.document_generation != Some(submitted.generation)
        {
            if self.reopen_after_commit {
                self.reopen_after_commit = false;
                self.open(state, None, actions);
            } else {
                self.close(actions);
            }
        }
    }

    pub(super) fn parsed_brush_size(&self) -> Option<u32> {
        let trimmed = self.brush_text.trim();
        let value: u32 = trimmed.parse().ok()?;
        (value >= 1).then_some(value)
    }

    pub(super) fn parsed_tolerance_cm(&self) -> Option<f64> {
        parse_positive_tolerance_cm(&self.tolerance_text)
    }

    pub(super) fn record_recent_tolerance(&mut self) {
        let trimmed = self.tolerance_text.trim();
        if trimmed.is_empty() || self.parsed_tolerance_cm().is_none() {
            return;
        }
        let formatted = if trimmed.ends_with("mm")
            || trimmed.ends_with("cm")
            || trimmed.ends_with("in")
            || trimmed.ends_with("m")
        {
            trimmed.to_string()
        } else {
            format!("{trimmed} mm")
        };
        self.recent_tolerances.retain(|item| item != &formatted);
        self.recent_tolerances.insert(0, formatted);
        self.recent_tolerances.truncate(8);
    }

    pub(super) fn request(&self, state: &GuiCommandState) -> Option<GuiFitMeshFaceRequest> {
        let document = self.document?;
        let generation = state.document_generation?;
        let target_body = self.target_body.clone()?;
        if self.facets.is_empty() {
            return None;
        }
        Some(GuiFitMeshFaceRequest {
            document,
            generation,
            feature: self.editing,
            target_body,
            facets: self.facets.clone(),
            face_type: self.face_type,
            brush_size: self.parsed_brush_size()?,
            tolerance_cm: self.parsed_tolerance_cm()?,
            preview_hidden: self.preview_hidden,
        })
    }

    fn consume_picks(&mut self, state: &GuiCommandState) {
        let Some(pick) = &state.fit_mesh_face_pick else {
            return;
        };
        if pick.sequence <= self.consumed_pick_seq {
            return;
        }
        self.consumed_pick_seq = pick.sequence;
        if pick.facets.is_empty() {
            return;
        }
        if self.target_body.as_deref() != Some(pick.target_body.as_slice()) {
            self.target_body = Some(pick.target_body.clone());
            self.facets.clear();
        }
        for facet in &pick.facets {
            if !self.facets.contains(facet) {
                self.facets.push(facet.clone());
            }
        }
    }

    pub(crate) fn panel(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        (area, icons): (
            crate::application::document_creation::workspaces::WorkspaceArea,
            &GuiRibbonIcons,
        ),
        actions: &mut Vec<GuiShellAction>,
    ) {
        self.synchronize(state, actions);
        self.redefine.panel(ui, state, area, icons);
        if self.empty_mesh_tip.is_some() {
            self.draw_empty_mesh_tip(ui, area);
            return;
        }
        if self.document.is_none() {
            return;
        }
        self.consume_picks(state);
        let height = 430.0_f32.min((area.bottom - area.top) - 24.0).max(280.0);
        widget_abi::fit_viewport_properties(ui, "Fit Mesh Face", area, [296.0, height]);
        let _border = crate::theme::property_window_border(ui);
        let mut open = true;
        Self::dockable_window(ui, "Fit Mesh Face", &mut open).build(|| {
            crate::theme::floating_property_shadow(ui);
            let title = self
                .editing
                .and_then(|id| {
                    state.browser.as_ref().and_then(|b| {
                        b.features
                            .iter()
                            .find(|f| f.id == id)
                            .map(|f| f.name.as_str())
                    })
                })
                .unwrap_or("Fit Mesh Face");
            let header = draw_properties_header(
                ui,
                icons,
                title,
                "##fit-mesh-face-adv",
                &mut self.presets_shown,
                Some((self.preview_hidden, true)),
                |_| {},
            );
            if header.toggle_preview {
                self.preview_hidden = !self.preview_hidden;
            }
            ui.separator();
            self.draw_mesh_facets_section(ui, actions);
            ui.separator();
            self.draw_face_type_section(ui);
            ui.separator();
            self.draw_brush_size_section(ui, actions);
            ui.separator();
            self.draw_tolerance_section(ui, actions);
            self.draw_status_error(ui, state);
            self.refresh_preview(state, actions);
            ui.separator();
            self.draw_footer(ui, state, actions);
        });
        if !open {
            self.close(actions);
        }
    }

    fn draw_empty_mesh_tip(
        &mut self,
        ui: &Ui,
        area: crate::application::document_creation::workspaces::WorkspaceArea,
    ) {
        let size = [280.0, 112.0];
        let pos = [
            area.left + ((area.right - area.left) - size[0]) * 0.5,
            area.top + ((area.bottom - area.top) - size[1]) * 0.4,
        ];
        widget_abi::fit_dialog(ui, "Fit Mesh Face", pos, size);
        let mut open = true;
        ui.window("Fit Mesh Face")
            .opened(&mut open)
            .collapsible(false)
            .resizable(false)
            .save_settings(false)
            .build(|| {
                ui.text_wrapped("No Mesh bodies in this part");
                ui.spacing();
                if widget_abi::button(ui, "OK##fit-mesh-tip-ok", [72.0, 0.0])
                    || ui.is_key_pressed_no_repeat(imgui::Key::Escape)
                    || ui.is_key_pressed_no_repeat(imgui::Key::Enter)
                {
                    self.empty_mesh_tip = None;
                }
            });
        if !open {
            self.empty_mesh_tip = None;
        }
    }

    fn refresh_preview(&mut self, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
        // When facets are selected but brush size or tolerance is invalid (e.g. 0),
        // retain the existing viewport preview while disabling OK and Apply.
        if !self.facets.is_empty()
            && (self.parsed_brush_size().is_none() || self.parsed_tolerance_cm().is_none())
        {
            return;
        }
        let request = self.request(state).filter(|req| {
            GuiShellAction::FitMeshFace(GuiFitMeshFaceAction::Preview(Box::new(req.clone())))
                .dispatchable(state)
        });
        if self.attempted != request {
            self.attempted = request.clone();
            match request {
                Some(req) => actions.push(GuiShellAction::FitMeshFace(
                    GuiFitMeshFaceAction::Preview(Box::new(req)),
                )),
                None => actions.push(GuiShellAction::FitMeshFace(GuiFitMeshFaceAction::Clear)),
            }
        }
    }
}

fn parse_positive_tolerance_cm(raw: &str) -> Option<f64> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    let (num_str, scale) = if let Some(rest) = trimmed.strip_suffix("mm") {
        (rest.trim(), 0.1)
    } else if let Some(rest) = trimmed.strip_suffix("cm") {
        (rest.trim(), 1.0)
    } else if let Some(rest) = trimmed.strip_suffix("in") {
        (rest.trim(), 2.54)
    } else if let Some(rest) = trimmed.strip_suffix('m') {
        (rest.trim(), 100.0)
    } else {
        (trimmed, 0.1)
    };
    let value: f64 = num_str.parse().ok()?;
    let cm = value * scale;
    (cm.is_finite() && cm > 0.0).then_some(cm)
}
