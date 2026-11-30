// SPDX-License-Identifier: GPL-2.0-only
//! Dockable Properties dialog for Part Freeform Cylinder (#3918).
mod controls;
pub mod types;

use crate::dockable_window::DockableWindow;
use crate::feature_properties::draw_properties_header;
use crate::freeform_box_dialog::parse_length_cm;
use crate::icons::GuiRibbonIcons;
use crate::widget_abi;
use crate::{GuiAuthoringContext, GuiCommandState, GuiShellAction};
use imgui::Ui;
use oblikovati_model::feature::{
    freeform::{FreeformCylinderDirection, MAX_CYLINDER_FACES, MIN_CYLINDER_DIAMETER_FACES},
    work_plane::WorkPlaneReference,
};
pub use types::{
    GuiFreeformCylinderAction, GuiFreeformCylinderPick, GuiFreeformCylinderPickTarget,
    GuiFreeformCylinderPreview, GuiFreeformCylinderPreviewState, GuiFreeformCylinderRequest,
};

pub(crate) struct FreeformCylinderDialog {
    dock: crate::dockable_lifecycle::DockableState,
    document: Option<u64>,
    pub(super) plane: Option<WorkPlaneReference>,
    pub(super) plane_label: String,
    pub(super) center_cm: Option<[f64; 2]>,
    pub(super) pick_target: GuiFreeformCylinderPickTarget,
    pub(super) radius_text: String,
    pub(super) height_text: String,
    pub(super) diameter_faces_text: String,
    pub(super) height_faces_text: String,
    pub(super) direction: FreeformCylinderDirection,
    pub(super) capped: bool,
    pub(super) symmetry_x: bool,
    pub(super) symmetry_y: bool,
    pub(super) symmetry_z: bool,
    presets_shown: bool,
    attempted: Option<GuiFreeformCylinderRequest>,
    consumed_pick_seq: u64,
}

impl Default for FreeformCylinderDialog {
    fn default() -> Self {
        Self {
            dock: Default::default(),
            document: None,
            plane: None,
            plane_label: String::new(),
            center_cm: None,
            pick_target: GuiFreeformCylinderPickTarget::Plane,
            radius_text: "50 mm".to_string(),
            height_text: "50 mm".to_string(),
            diameter_faces_text: "4".to_string(),
            height_faces_text: "2".to_string(),
            direction: FreeformCylinderDirection::Symmetric,
            capped: true,
            symmetry_x: false,
            symmetry_y: false,
            symmetry_z: false,
            presets_shown: false,
            attempted: None,
            consumed_pick_seq: 0,
        }
    }
}

impl DockableWindow for FreeformCylinderDialog {}

impl FreeformCylinderDialog {
    pub(crate) fn register_dockable(
        &self,
        registry: &mut crate::dockable_lifecycle::DockRegistry,
    ) -> Result<(), String> {
        registry.register::<Self>("Cylinder", &self.dock)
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
        self.pick_target = GuiFreeformCylinderPickTarget::Plane;
        self.radius_text = "50 mm".to_string();
        self.height_text = "50 mm".to_string();
        self.diameter_faces_text = "4".to_string();
        self.height_faces_text = "2".to_string();
        self.direction = FreeformCylinderDirection::Symmetric;
        self.capped = true;
        self.symmetry_x = false;
        self.symmetry_y = false;
        self.symmetry_z = false;
        self.attempted = None;
        self.consumed_pick_seq = state
            .freeform_cylinder_pick
            .as_ref()
            .map_or(0, |pick| pick.sequence);
        self.dock.set_open(true);
        actions.push(GuiShellAction::FreeformCylinder(
            GuiFreeformCylinderAction::Open,
        ));
    }

    pub(crate) fn close(&mut self, actions: &mut Vec<GuiShellAction>) {
        if self.document.take().is_some() {
            self.dock.set_open(false);
            self.attempted = None;
            actions.push(GuiShellAction::FreeformCylinder(
                GuiFreeformCylinderAction::Clear,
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
        let height = 460.0_f32.min((area.bottom - area.top) - 12.0).max(260.0);
        widget_abi::fit_viewport_properties(ui, "Cylinder", area, [312.0, height]);
        let _border = crate::theme::property_window_border(ui);
        let mut open = true;
        Self::dockable_window(ui, "Cylinder", &mut open).build(|| {
            crate::theme::floating_property_shadow(ui);
            draw_properties_header(
                ui,
                icons,
                "Cylinder",
                "##freeform-cyl-adv",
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
        let Some(pick) = state.freeform_cylinder_pick.as_ref() else {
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
                self.pick_target = GuiFreeformCylinderPickTarget::Center;
            }
        }
        if let Some(center) = pick.center_cm {
            self.center_cm = Some(center);
        }
    }

    fn current_request(&self, state: &GuiCommandState) -> Option<GuiFreeformCylinderRequest> {
        let document = state.document?;
        let generation = state.document_generation?;
        let plane = self.plane.clone()?;
        let center_cm = self.center_cm?;
        let radius_cm = parse_length_cm(&self.radius_text)?;
        let height_cm = parse_length_cm(&self.height_text)?;
        let diameter_faces =
            parse_cylinder_faces(&self.diameter_faces_text, MIN_CYLINDER_DIAMETER_FACES)?;
        let height_faces = parse_cylinder_faces(&self.height_faces_text, 1)?;
        Some(GuiFreeformCylinderRequest {
            document,
            generation,
            form_id: state.active_freeform_feature,
            plane,
            center_cm,
            radius_cm,
            height_cm,
            diameter_faces,
            height_faces,
            direction: self.direction,
            capped: self.capped,
            symmetry_x: self.symmetry_x,
            symmetry_y: self.symmetry_y,
            symmetry_z: self.symmetry_z,
        })
    }

    fn sync_preview(
        &mut self,
        request: Option<GuiFreeformCylinderRequest>,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if request == self.attempted {
            return;
        }
        self.attempted = request.clone();
        if let Some(req) = request {
            actions.push(GuiShellAction::FreeformCylinder(
                GuiFreeformCylinderAction::Preview(Box::new(req)),
            ));
        }
    }
}

pub(super) fn parse_cylinder_faces(raw: &str, min: u32) -> Option<u32> {
    let val: u32 = raw.trim().parse().ok()?;
    (min..=MAX_CYLINDER_FACES).contains(&val).then_some(val)
}
