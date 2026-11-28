// SPDX-License-Identifier: GPL-2.0-only
//! Dockable Properties dialog for Part Freeform Plane (#3918).
mod controls;
pub mod types;

use crate::dockable_window::DockableWindow;
use crate::feature_properties::draw_properties_header;
use crate::freeform_box_dialog::{parse_faces_count, parse_length_cm};
use crate::icons::GuiRibbonIcons;
use crate::widget_abi;
use crate::{GuiAuthoringContext, GuiCommandState, GuiShellAction};
pub(crate) use controls::draw_freeform_panel;
use imgui::Ui;
use oblikovati_model::feature::work_plane::WorkPlaneReference;
pub use types::{
    GuiFreeformPlaneAction, GuiFreeformPlanePick, GuiFreeformPlanePickTarget,
    GuiFreeformPlanePreview, GuiFreeformPlanePreviewState, GuiFreeformPlaneRequest,
};

pub(crate) struct FreeformPlaneDialog {
    dock: crate::dockable_lifecycle::DockableState,
    document: Option<u64>,
    pub(super) plane: Option<WorkPlaneReference>,
    pub(super) plane_label: String,
    pub(super) center_cm: Option<[f64; 2]>,
    pub(super) pick_target: GuiFreeformPlanePickTarget,
    pub(super) length_text: String,
    pub(super) width_text: String,
    pub(super) length_faces_text: String,
    pub(super) width_faces_text: String,
    pub(super) symmetry_length: bool,
    pub(super) symmetry_width: bool,
    presets_shown: bool,
    attempted: Option<GuiFreeformPlaneRequest>,
    consumed_pick_seq: u64,
}

impl Default for FreeformPlaneDialog {
    fn default() -> Self {
        Self {
            dock: Default::default(),
            document: None,
            plane: None,
            plane_label: String::new(),
            center_cm: None,
            pick_target: GuiFreeformPlanePickTarget::Plane,
            length_text: "75 mm".to_string(),
            width_text: "50 mm".to_string(),
            length_faces_text: "2".to_string(),
            width_faces_text: "2".to_string(),
            symmetry_length: false,
            symmetry_width: false,
            presets_shown: false,
            attempted: None,
            consumed_pick_seq: 0,
        }
    }
}

impl DockableWindow for FreeformPlaneDialog {}

impl FreeformPlaneDialog {
    pub(crate) fn register_dockable(
        &self,
        registry: &mut crate::dockable_lifecycle::DockRegistry,
    ) -> Result<(), String> {
        registry.register::<Self>("Plane", &self.dock)
    }

    pub(crate) fn open(&mut self, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
        if state.document.is_none()
            || !matches!(
                state.authoring,
                GuiAuthoringContext::Part | GuiAuthoringContext::Freeform
            )
        {
            return;
        }
        self.document = state.document;
        self.plane = None;
        self.plane_label.clear();
        self.center_cm = None;
        self.pick_target = GuiFreeformPlanePickTarget::Plane;
        self.length_text = "75 mm".to_string();
        self.width_text = "50 mm".to_string();
        self.length_faces_text = "2".to_string();
        self.width_faces_text = "2".to_string();
        self.symmetry_length = false;
        self.symmetry_width = false;
        self.attempted = None;
        self.consumed_pick_seq = state
            .freeform_plane_pick
            .as_ref()
            .map_or(0, |pick| pick.sequence);
        self.dock.set_open(true);
        actions.push(GuiShellAction::FreeformPlane(GuiFreeformPlaneAction::Open));
    }

    pub(crate) fn close(&mut self, actions: &mut Vec<GuiShellAction>) {
        if self.document.take().is_some() {
            self.dock.set_open(false);
            self.attempted = None;
            actions.push(GuiShellAction::FreeformPlane(GuiFreeformPlaneAction::Clear));
        }
    }

    pub(super) fn close_after_commit(&mut self) {
        self.document = None;
        self.dock.set_open(false);
        self.attempted = None;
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
        if self.document.is_none() {
            return;
        }
        if self.document != state.document
            || !matches!(
                state.authoring,
                GuiAuthoringContext::Part | GuiAuthoringContext::Freeform
            )
        {
            self.close(actions);
            return;
        }
        self.consume_pick(state);
        let height = 380.0_f32.min((area.bottom - area.top) - 12.0).max(240.0);
        widget_abi::fit_viewport_properties(ui, "Plane", area, [312.0, height]);
        let _border = crate::theme::property_window_border(ui);
        let mut open = true;
        Self::dockable_window(ui, "Plane", &mut open).build(|| {
            crate::theme::floating_property_shadow(ui);
            draw_properties_header(
                ui,
                icons,
                "Plane",
                "##freeform-plane-adv",
                &mut self.presets_shown,
                None,
                |_| {},
            );
            ui.separator();
            self.draw_body(ui, state, actions);
            let footer_request = self.current_request(state);
            self.draw_footer(ui, state, footer_request.as_ref(), actions);
        });
        if !open {
            self.close(actions);
            return;
        }
        if self.document.is_some() {
            let next_request = self.current_request(state);
            self.sync_preview(next_request, actions);
        }
    }

    fn consume_pick(&mut self, state: &GuiCommandState) {
        let Some(pick) = state.freeform_plane_pick.as_ref() else {
            return;
        };
        if pick.document != self.document.unwrap_or(0) || pick.sequence <= self.consumed_pick_seq {
            return;
        }
        self.consumed_pick_seq = pick.sequence;
        if let Some((plane, label)) = &pick.plane {
            self.plane = Some(plane.clone());
            self.plane_label = label.clone();
            if self.center_cm.is_none() {
                self.pick_target = GuiFreeformPlanePickTarget::Center;
            }
        }
        if let Some(center) = pick.center_cm {
            self.center_cm = Some(center);
        }
    }

    fn current_request(&self, state: &GuiCommandState) -> Option<GuiFreeformPlaneRequest> {
        let document = state.document?;
        let generation = state.document_generation?;
        let plane = self.plane.clone()?;
        let center_cm = self.center_cm?;
        let length_cm = parse_length_cm(&self.length_text)?;
        let width_cm = parse_length_cm(&self.width_text)?;
        let length_faces = parse_faces_count(&self.length_faces_text)?;
        let width_faces = parse_faces_count(&self.width_faces_text)?;
        Some(GuiFreeformPlaneRequest {
            document,
            generation,
            form_id: state.active_freeform_feature,
            plane,
            center_cm,
            length_cm,
            width_cm,
            length_faces,
            width_faces,
            symmetry_length: self.symmetry_length,
            symmetry_width: self.symmetry_width,
        })
    }

    fn sync_preview(
        &mut self,
        request: Option<GuiFreeformPlaneRequest>,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if request == self.attempted {
            return;
        }
        self.attempted = request.clone();
        if let Some(req) = request {
            actions.push(GuiShellAction::FreeformPlane(
                GuiFreeformPlaneAction::Preview(Box::new(req)),
            ));
        }
    }
}
