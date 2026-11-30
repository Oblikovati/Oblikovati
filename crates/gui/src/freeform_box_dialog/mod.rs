// SPDX-License-Identifier: GPL-2.0-only
//! Dockable Properties dialog for Part Freeform Box (#3918).
mod controls;
pub mod types;

use crate::dockable_window::DockableWindow;
use crate::feature_properties::draw_properties_header;
use crate::icons::GuiRibbonIcons;
use crate::widget_abi;
use crate::{GuiAuthoringContext, GuiCommandState, GuiShellAction};
use imgui::Ui;
use oblikovati_model::feature::{
    freeform::{FreeformBoxDirection, MAX_BOX_FACES},
    work_plane::WorkPlaneReference,
};
pub use types::{
    GuiFreeformAction, GuiFreeformBoxAction, GuiFreeformBoxPick, GuiFreeformBoxPickTarget,
    GuiFreeformBoxPreview, GuiFreeformBoxPreviewState, GuiFreeformBoxRequest,
};

pub(crate) struct FreeformBoxDialog {
    dock: crate::dockable_lifecycle::DockableState,
    document: Option<u64>,
    pub(super) plane: Option<WorkPlaneReference>,
    pub(super) plane_label: String,
    pub(super) center_cm: Option<[f64; 2]>,
    pub(super) pick_target: GuiFreeformBoxPickTarget,
    pub(super) length_text: String,
    pub(super) width_text: String,
    pub(super) height_text: String,
    pub(super) length_faces_text: String,
    pub(super) width_faces_text: String,
    pub(super) height_faces_text: String,
    pub(super) direction: FreeformBoxDirection,
    pub(super) symmetry_length: bool,
    pub(super) symmetry_width: bool,
    pub(super) symmetry_height: bool,
    presets_shown: bool,
    attempted: Option<GuiFreeformBoxRequest>,
    consumed_pick_seq: u64,
}

impl Default for FreeformBoxDialog {
    fn default() -> Self {
        Self {
            dock: Default::default(),
            document: None,
            plane: None,
            plane_label: String::new(),
            center_cm: None,
            pick_target: GuiFreeformBoxPickTarget::Plane,
            length_text: "75 mm".to_string(),
            width_text: "50 mm".to_string(),
            height_text: "25 mm".to_string(),
            length_faces_text: "2".to_string(),
            width_faces_text: "2".to_string(),
            height_faces_text: "2".to_string(),
            direction: FreeformBoxDirection::OneSide,
            symmetry_length: false,
            symmetry_width: false,
            symmetry_height: false,
            presets_shown: false,
            attempted: None,
            consumed_pick_seq: 0,
        }
    }
}

impl DockableWindow for FreeformBoxDialog {}

impl FreeformBoxDialog {
    pub(crate) fn register_dockable(
        &self,
        registry: &mut crate::dockable_lifecycle::DockRegistry,
    ) -> Result<(), String> {
        registry.register::<Self>("Box", &self.dock)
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
        self.pick_target = GuiFreeformBoxPickTarget::Plane;
        self.length_text = "75 mm".to_string();
        self.width_text = "50 mm".to_string();
        self.height_text = "25 mm".to_string();
        self.length_faces_text = "2".to_string();
        self.width_faces_text = "2".to_string();
        self.height_faces_text = "2".to_string();
        self.direction = FreeformBoxDirection::OneSide;
        self.symmetry_length = false;
        self.symmetry_width = false;
        self.symmetry_height = false;
        self.attempted = None;
        self.consumed_pick_seq = state
            .freeform_box_pick
            .as_ref()
            .map_or(0, |pick| pick.sequence);
        self.dock.set_open(true);
        actions.push(GuiShellAction::FreeformBox(GuiFreeformBoxAction::Open));
    }

    pub(crate) fn close(&mut self, actions: &mut Vec<GuiShellAction>) {
        if self.document.take().is_some() {
            self.dock.set_open(false);
            self.attempted = None;
            actions.push(GuiShellAction::FreeformBox(GuiFreeformBoxAction::Clear));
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
        let height = 460.0_f32.min((area.bottom - area.top) - 12.0).max(260.0);
        widget_abi::fit_viewport_properties(ui, "Box", area, [312.0, height]);
        let _border = crate::theme::property_window_border(ui);
        let mut open = true;
        Self::dockable_window(ui, "Box", &mut open).build(|| {
            crate::theme::floating_property_shadow(ui);
            draw_properties_header(
                ui,
                icons,
                "Box",
                "##freeform-box-adv",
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
        let Some(pick) = state.freeform_box_pick.as_ref() else {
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
                self.pick_target = GuiFreeformBoxPickTarget::Center;
            }
        }
        if let Some(center) = pick.center_cm {
            self.center_cm = Some(center);
        }
    }

    fn current_request(&self, state: &GuiCommandState) -> Option<GuiFreeformBoxRequest> {
        let document = state.document?;
        let generation = state.document_generation?;
        let plane = self.plane.clone()?;
        let center_cm = self.center_cm?;
        let length_cm = parse_length_cm(&self.length_text)?;
        let width_cm = parse_length_cm(&self.width_text)?;
        let height_cm = parse_length_cm(&self.height_text)?;
        let length_faces = parse_faces_count(&self.length_faces_text)?;
        let width_faces = parse_faces_count(&self.width_faces_text)?;
        let height_faces = parse_faces_count(&self.height_faces_text)?;
        Some(GuiFreeformBoxRequest {
            document,
            generation,
            form_id: state.active_freeform_feature,
            plane,
            center_cm,
            length_cm,
            width_cm,
            height_cm,
            length_faces,
            width_faces,
            height_faces,
            direction: self.direction,
            symmetry_length: self.symmetry_length,
            symmetry_width: self.symmetry_width,
            symmetry_height: self.symmetry_height,
        })
    }

    fn sync_preview(
        &mut self,
        request: Option<GuiFreeformBoxRequest>,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if request == self.attempted {
            return;
        }
        self.attempted = request.clone();
        if let Some(req) = request {
            actions.push(GuiShellAction::FreeformBox(GuiFreeformBoxAction::Preview(
                Box::new(req),
            )));
        }
    }
}

pub(crate) fn parse_length_cm(raw: &str) -> Option<f64> {
    let trimmed = raw.trim();
    let (num_str, scale_to_cm) = if let Some(s) = trimmed.strip_suffix("mm") {
        (s.trim(), 0.1)
    } else if let Some(s) = trimmed.strip_suffix("cm") {
        (s.trim(), 1.0)
    } else if let Some(s) = trimmed.strip_suffix("in") {
        (s.trim(), 2.54)
    } else if let Some(s) = trimmed.strip_suffix('m') {
        (s.trim(), 100.0)
    } else {
        (trimmed, 0.1)
    };
    let val: f64 = num_str.parse().ok()?;
    let cm = val * scale_to_cm;
    (cm.is_finite() && cm > 1.0e-5).then_some(cm)
}

pub(crate) fn parse_faces_count(raw: &str) -> Option<u32> {
    let val: u32 = raw.trim().parse().ok()?;
    (1..=MAX_BOX_FACES).contains(&val).then_some(val)
}
