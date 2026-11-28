// SPDX-License-Identifier: GPL-2.0-only
//! Dockable Properties dialog for Part Freeform Quadball (#3918).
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
    freeform::{DEFAULT_QUADBALL_FACES, MAX_QUADBALL_FACES, MIN_QUADBALL_FACES},
    work_plane::WorkPlaneReference,
};
pub use types::{
    GuiFreeformQuadballAction, GuiFreeformQuadballPick, GuiFreeformQuadballPickTarget,
    GuiFreeformQuadballPreview, GuiFreeformQuadballPreviewState, GuiFreeformQuadballRequest,
};

pub(crate) struct FreeformQuadballDialog {
    dock: crate::dockable_lifecycle::DockableState,
    document: Option<u64>,
    pub(super) plane: Option<WorkPlaneReference>,
    pub(super) plane_label: String,
    pub(super) center_cm: Option<[f64; 2]>,
    pub(super) pick_target: GuiFreeformQuadballPickTarget,
    pub(super) radius_text: String,
    pub(super) faces_text: String,
    pub(super) symmetry_x: bool,
    pub(super) symmetry_y: bool,
    pub(super) symmetry_z: bool,
    presets_shown: bool,
    attempted: Option<GuiFreeformQuadballRequest>,
    consumed_pick_seq: u64,
}

impl Default for FreeformQuadballDialog {
    fn default() -> Self {
        Self {
            dock: Default::default(),
            document: None,
            plane: None,
            plane_label: String::new(),
            center_cm: None,
            pick_target: GuiFreeformQuadballPickTarget::Plane,
            radius_text: "50 mm".to_string(),
            faces_text: format_quadball_faces(DEFAULT_QUADBALL_FACES),
            symmetry_x: false,
            symmetry_y: false,
            symmetry_z: false,
            presets_shown: false,
            attempted: None,
            consumed_pick_seq: 0,
        }
    }
}

impl DockableWindow for FreeformQuadballDialog {}

impl FreeformQuadballDialog {
    pub(crate) fn register_dockable(
        &self,
        registry: &mut crate::dockable_lifecycle::DockRegistry,
    ) -> Result<(), String> {
        registry.register::<Self>("Quadball", &self.dock)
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
        self.pick_target = GuiFreeformQuadballPickTarget::Plane;
        self.radius_text = "50 mm".to_string();
        self.faces_text = format_quadball_faces(DEFAULT_QUADBALL_FACES);
        self.symmetry_x = false;
        self.symmetry_y = false;
        self.symmetry_z = false;
        self.attempted = None;
        self.consumed_pick_seq = state
            .freeform_quadball_pick
            .as_ref()
            .map_or(0, |pick| pick.sequence);
        self.dock.set_open(true);
        actions.push(GuiShellAction::FreeformQuadball(
            GuiFreeformQuadballAction::Open,
        ));
    }

    pub(crate) fn close(&mut self, actions: &mut Vec<GuiShellAction>) {
        if self.document.take().is_some() {
            self.dock.set_open(false);
            self.attempted = None;
            actions.push(GuiShellAction::FreeformQuadball(
                GuiFreeformQuadballAction::Clear,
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
        let height = 340.0_f32.min((area.bottom - area.top) - 12.0).max(220.0);
        widget_abi::fit_viewport_properties(ui, "Quadball", area, [312.0, height]);
        let _border = crate::theme::property_window_border(ui);
        let mut open = true;
        Self::dockable_window(ui, "Quadball", &mut open).build(|| {
            crate::theme::floating_property_shadow(ui);
            draw_properties_header(
                ui,
                icons,
                "Quadball",
                "##freeform-quadball-adv",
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
        let Some(pick) = state.freeform_quadball_pick.as_ref() else {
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
                self.pick_target = GuiFreeformQuadballPickTarget::Center;
            }
        }
        if let Some(center) = pick.center_cm {
            self.center_cm = Some(center);
        }
    }

    fn current_request(&self, state: &GuiCommandState) -> Option<GuiFreeformQuadballRequest> {
        let document = state.document?;
        let generation = state.document_generation?;
        let plane = self.plane.clone()?;
        let center_cm = self.center_cm?;
        let radius_cm = parse_length_cm(&self.radius_text)?;
        let faces = parse_quadball_faces(&self.faces_text)?;
        Some(GuiFreeformQuadballRequest {
            document,
            generation,
            form_id: state.active_freeform_feature,
            plane,
            center_cm,
            radius_cm,
            faces,
            symmetry_x: self.symmetry_x,
            symmetry_y: self.symmetry_y,
            symmetry_z: self.symmetry_z,
        })
    }

    fn sync_preview(
        &mut self,
        request: Option<GuiFreeformQuadballRequest>,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if request == self.attempted {
            return;
        }
        self.attempted = request.clone();
        if let Some(req) = request {
            actions.push(GuiShellAction::FreeformQuadball(
                GuiFreeformQuadballAction::Preview(Box::new(req)),
            ));
        }
    }
}

pub(super) fn format_quadball_faces(count: u32) -> String {
    format!("{count} Span")
}

pub(super) fn parse_quadball_faces(raw: &str) -> Option<u32> {
    let trimmed = raw.trim();
    let lower = trimmed.to_ascii_lowercase();
    let digits = lower
        .strip_suffix("spans")
        .or_else(|| lower.strip_suffix("span"))
        .unwrap_or(&lower)
        .trim();
    let val: u32 = digits.parse().ok()?;
    (MIN_QUADBALL_FACES..=MAX_QUADBALL_FACES)
        .contains(&val)
        .then_some(val)
}
