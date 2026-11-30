// SPDX-License-Identifier: GPL-2.0-only
//! Dockable Properties dialog for Part Freeform Sphere (#3918).
mod controls;
pub mod types;

use crate::dockable_window::DockableWindow;
use crate::feature_properties::draw_properties_header;
use crate::icons::GuiRibbonIcons;
use crate::widget_abi;
use crate::{GuiAuthoringContext, GuiCommandState, GuiShellAction};
use imgui::Ui;
use oblikovati_model::feature::{
    freeform::MAX_SPHERE_SUBDIVISIONS, work_plane::WorkPlaneReference,
};
pub use types::{
    GuiFreeformSphereAction, GuiFreeformSpherePick, GuiFreeformSpherePickTarget,
    GuiFreeformSpherePreview, GuiFreeformSpherePreviewState, GuiFreeformSphereRequest,
};

pub(crate) struct FreeformSphereDialog {
    dock: crate::dockable_lifecycle::DockableState,
    document: Option<u64>,
    pub(super) plane: Option<WorkPlaneReference>,
    pub(super) plane_label: String,
    pub(super) center_cm: Option<[f64; 2]>,
    pub(super) pick_target: GuiFreeformSpherePickTarget,
    pub(super) radius_text: String,
    pub(super) longitude_text: String,
    pub(super) latitude_text: String,
    pub(super) symmetry_x: bool,
    pub(super) symmetry_y: bool,
    pub(super) symmetry_z: bool,
    presets_shown: bool,
    attempted: Option<GuiFreeformSphereRequest>,
    consumed_pick_seq: u64,
}

impl Default for FreeformSphereDialog {
    fn default() -> Self {
        Self {
            dock: Default::default(),
            document: None,
            plane: None,
            plane_label: String::new(),
            center_cm: None,
            pick_target: GuiFreeformSpherePickTarget::Plane,
            radius_text: "50 mm".to_string(),
            longitude_text: "4".to_string(),
            latitude_text: "4".to_string(),
            symmetry_x: false,
            symmetry_y: false,
            symmetry_z: false,
            presets_shown: false,
            attempted: None,
            consumed_pick_seq: 0,
        }
    }
}

impl DockableWindow for FreeformSphereDialog {}

impl FreeformSphereDialog {
    pub(crate) fn register_dockable(
        &self,
        registry: &mut crate::dockable_lifecycle::DockRegistry,
    ) -> Result<(), String> {
        registry.register::<Self>("Sphere", &self.dock)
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
        self.pick_target = GuiFreeformSpherePickTarget::Plane;
        self.radius_text = "50 mm".to_string();
        self.longitude_text = "4".to_string();
        self.latitude_text = "4".to_string();
        self.symmetry_x = false;
        self.symmetry_y = false;
        self.symmetry_z = false;
        self.attempted = None;
        self.consumed_pick_seq = state
            .freeform_sphere_pick
            .as_ref()
            .map_or(0, |pick| pick.sequence);
        self.dock.set_open(true);
        actions.push(GuiShellAction::FreeformSphere(
            GuiFreeformSphereAction::Open,
        ));
    }

    pub(crate) fn close(&mut self, actions: &mut Vec<GuiShellAction>) {
        if self.document.take().is_some() {
            self.dock.set_open(false);
            self.attempted = None;
            actions.push(GuiShellAction::FreeformSphere(
                GuiFreeformSphereAction::Clear,
            ));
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
        let height = 360.0_f32.min((area.bottom - area.top) - 12.0).max(240.0);
        widget_abi::fit_viewport_properties(ui, "Sphere", area, [312.0, height]);
        let _border = crate::theme::property_window_border(ui);
        let mut open = true;
        Self::dockable_window(ui, "Sphere", &mut open).build(|| {
            crate::theme::floating_property_shadow(ui);
            draw_properties_header(
                ui,
                icons,
                "Sphere",
                "##freeform-sphere-adv",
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
        let Some(pick) = state.freeform_sphere_pick.as_ref() else {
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
                self.pick_target = GuiFreeformSpherePickTarget::Center;
            }
        }
        if let Some(center) = pick.center_cm {
            self.center_cm = Some(center);
        }
    }

    fn current_request(&self, state: &GuiCommandState) -> Option<GuiFreeformSphereRequest> {
        let document = state.document?;
        let generation = state.document_generation?;
        let plane = self.plane.clone()?;
        let center_cm = self.center_cm?;
        let radius_cm = parse_length_cm(&self.radius_text)?;
        let longitude = parse_subdivision_count(&self.longitude_text)?;
        let latitude = parse_subdivision_count(&self.latitude_text)?;
        Some(GuiFreeformSphereRequest {
            document,
            generation,
            form_id: state.active_freeform_feature,
            plane,
            center_cm,
            radius_cm,
            longitude,
            latitude,
            symmetry_x: self.symmetry_x,
            symmetry_y: self.symmetry_y,
            symmetry_z: self.symmetry_z,
        })
    }

    fn sync_preview(
        &mut self,
        request: Option<GuiFreeformSphereRequest>,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if request == self.attempted {
            return;
        }
        self.attempted = request.clone();
        if let Some(req) = request {
            actions.push(GuiShellAction::FreeformSphere(
                GuiFreeformSphereAction::Preview(Box::new(req)),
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

pub(super) fn parse_subdivision_count(raw: &str) -> Option<u32> {
    let val: u32 = raw.trim().parse().ok()?;
    (1..=MAX_SPHERE_SUBDIVISIONS).contains(&val).then_some(val)
}
