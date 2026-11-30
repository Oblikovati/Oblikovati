// SPDX-License-Identifier: GPL-2.0-only
//! Dockable Properties dialog for Part Freeform Torus (#3918).
mod controls;
pub mod types;

use crate::dockable_window::DockableWindow;
use crate::feature_properties::draw_properties_header;
use crate::icons::GuiRibbonIcons;
use crate::widget_abi;
use crate::{GuiAuthoringContext, GuiCommandState, GuiFreeformBoxPickTarget, GuiShellAction};
use imgui::Ui;
use oblikovati_model::feature::{
    freeform::{MAX_TORUS_FACES, MIN_TORUS_FACES},
    work_plane::WorkPlaneReference,
};
pub use types::{
    GuiFreeformTorusAction, GuiFreeformTorusPick, GuiFreeformTorusPreview,
    GuiFreeformTorusPreviewState, GuiFreeformTorusRequest,
};

pub(crate) struct FreeformTorusDialog {
    dock: crate::dockable_lifecycle::DockableState,
    document: Option<u64>,
    pub(super) plane: Option<WorkPlaneReference>,
    pub(super) plane_label: String,
    pub(super) center_cm: Option<[f64; 2]>,
    pub(super) pick_target: GuiFreeformBoxPickTarget,
    pub(super) radius_text: String,
    pub(super) ring_text: String,
    pub(super) radius_faces_text: String,
    pub(super) ring_faces_text: String,
    pub(super) symmetry_x: bool,
    pub(super) symmetry_y: bool,
    pub(super) symmetry_z: bool,
    presets_shown: bool,
    attempted: Option<GuiFreeformTorusRequest>,
    consumed_pick_seq: u64,
}

impl Default for FreeformTorusDialog {
    fn default() -> Self {
        Self {
            dock: Default::default(),
            document: None,
            plane: None,
            plane_label: String::new(),
            center_cm: None,
            pick_target: GuiFreeformBoxPickTarget::Plane,
            radius_text: "50 mm".to_string(),
            ring_text: "12 mm".to_string(),
            radius_faces_text: "8".to_string(),
            ring_faces_text: "4".to_string(),
            symmetry_x: false,
            symmetry_y: false,
            symmetry_z: false,
            presets_shown: false,
            attempted: None,
            consumed_pick_seq: 0,
        }
    }
}

impl DockableWindow for FreeformTorusDialog {}

impl FreeformTorusDialog {
    pub(crate) fn register_dockable(
        &self,
        registry: &mut crate::dockable_lifecycle::DockRegistry,
    ) -> Result<(), String> {
        registry.register::<Self>("Torus", &self.dock)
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
        self.radius_text = "50 mm".to_string();
        self.ring_text = "12 mm".to_string();
        self.radius_faces_text = "8".to_string();
        self.ring_faces_text = "4".to_string();
        self.symmetry_x = false;
        self.symmetry_y = false;
        self.symmetry_z = false;
        self.attempted = None;
        self.consumed_pick_seq = state
            .freeform_torus_pick
            .as_ref()
            .map_or(0, |pick| pick.sequence);
        self.dock.set_open(true);
        actions.push(GuiShellAction::FreeformTorus(GuiFreeformTorusAction::Open));
    }

    pub(crate) fn close(&mut self, actions: &mut Vec<GuiShellAction>) {
        if self.document.take().is_some() {
            self.dock.set_open(false);
            self.attempted = None;
            actions.push(GuiShellAction::FreeformTorus(GuiFreeformTorusAction::Clear));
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
        widget_abi::fit_viewport_properties(ui, "Torus", area, [312.0, height]);
        let _border = crate::theme::property_window_border(ui);
        let mut open = true;
        Self::dockable_window(ui, "Torus", &mut open).build(|| {
            crate::theme::floating_property_shadow(ui);
            draw_properties_header(
                ui,
                icons,
                "Torus",
                "##freeform-torus-adv",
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
        let Some(pick) = state.freeform_torus_pick.as_ref() else {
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

    fn current_request(&self, state: &GuiCommandState) -> Option<GuiFreeformTorusRequest> {
        let document = state.document?;
        let generation = state.document_generation?;
        let plane = self.plane.clone()?;
        let center_cm = self.center_cm?;
        let radius_cm = parse_length_cm(&self.radius_text)?;
        let ring_cm = parse_length_cm(&self.ring_text)?;
        if radius_cm <= ring_cm + 1.0e-5 {
            return None;
        }
        let radius_faces = parse_torus_faces_count(&self.radius_faces_text)?;
        let ring_faces = parse_torus_faces_count(&self.ring_faces_text)?;
        Some(GuiFreeformTorusRequest {
            document,
            generation,
            form_id: state.active_freeform_feature,
            plane,
            center_cm,
            radius_cm,
            ring_cm,
            radius_faces,
            ring_faces,
            symmetry_x: self.symmetry_x,
            symmetry_y: self.symmetry_y,
            symmetry_z: self.symmetry_z,
        })
    }

    fn sync_preview(
        &mut self,
        request: Option<GuiFreeformTorusRequest>,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if request == self.attempted {
            return;
        }
        self.attempted = request.clone();
        if let Some(req) = request {
            actions.push(GuiShellAction::FreeformTorus(
                GuiFreeformTorusAction::Preview(Box::new(req)),
            ));
        }
    }
}

pub(super) fn parse_length_cm(raw: &str) -> Option<f64> {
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

pub(super) fn parse_torus_faces_count(raw: &str) -> Option<u32> {
    let val: u32 = raw.trim().parse().ok()?;
    (MIN_TORUS_FACES..=MAX_TORUS_FACES)
        .contains(&val)
        .then_some(val)
}
