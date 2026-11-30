// SPDX-License-Identifier: GPL-2.0-only
//! Dockable Properties dialog for Part Convert to Freeform (#3918).
mod controls;
pub mod types;

use crate::dockable_window::DockableWindow;
use crate::feature_properties::draw_properties_header;
use crate::freeform_box_dialog::parse_faces_count;
use crate::icons::GuiRibbonIcons;
use crate::widget_abi;
use crate::{GuiAuthoringContext, GuiCommandState, GuiFreeformAction, GuiShellAction};
use imgui::Ui;
use oblikovati_model::feature::work_plane::WorkPlaneReference;
use types::parse_deviation_mm;
pub use types::{
    GuiFreeformConvertAction, GuiFreeformConvertPick, GuiFreeformConvertPreview,
    GuiFreeformConvertPreviewState, GuiFreeformConvertRequest, GuiFreeformConvertSpacing,
};

pub(crate) const CONVERT_DIALOG_TITLE: &str = "Convert to Freeform";

pub(crate) struct FreeformConvertDialog {
    dock: crate::dockable_lifecycle::DockableState,
    document: Option<u64>,
    pub(super) face: Option<WorkPlaneReference>,
    pub(super) face_label: String,
    pub(super) center_cm: Option<[f64; 2]>,
    pub(super) length_cm: Option<f64>,
    pub(super) width_cm: Option<f64>,
    pub(super) length_spacing: GuiFreeformConvertSpacing,
    pub(super) width_spacing: GuiFreeformConvertSpacing,
    pub(super) length_faces_text: String,
    pub(super) width_faces_text: String,
    pub(super) length_deviation_text: String,
    pub(super) width_deviation_text: String,
    presets_shown: bool,
    attempted: Option<GuiFreeformConvertRequest>,
    consumed_pick_seq: u64,
}

impl Default for FreeformConvertDialog {
    fn default() -> Self {
        Self {
            dock: Default::default(),
            document: None,
            face: None,
            face_label: String::new(),
            center_cm: None,
            length_cm: None,
            width_cm: None,
            length_spacing: GuiFreeformConvertSpacing::Uniform,
            width_spacing: GuiFreeformConvertSpacing::Uniform,
            length_faces_text: "4".to_string(),
            width_faces_text: "4".to_string(),
            length_deviation_text: "1,000 mm".to_string(),
            width_deviation_text: "1,000 mm".to_string(),
            presets_shown: false,
            attempted: None,
            consumed_pick_seq: 0,
        }
    }
}

impl DockableWindow for FreeformConvertDialog {}

impl FreeformConvertDialog {
    pub(crate) fn register_dockable(
        &self,
        registry: &mut crate::dockable_lifecycle::DockRegistry,
    ) -> Result<(), String> {
        registry.register::<Self>(CONVERT_DIALOG_TITLE, &self.dock)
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
        self.face = None;
        self.face_label.clear();
        self.center_cm = None;
        self.length_cm = None;
        self.width_cm = None;
        self.attempted = None;
        self.consumed_pick_seq = state
            .freeform_convert_pick
            .as_ref()
            .map_or(0, |pick| pick.sequence);
        self.dock.set_open(true);
        actions.push(GuiShellAction::Freeform(GuiFreeformAction::Convert(
            GuiFreeformConvertAction::Open,
        )));
    }

    pub(crate) fn close(&mut self, actions: &mut Vec<GuiShellAction>) {
        if self.document.take().is_some() {
            self.dock.set_open(false);
            self.face = None;
            self.face_label.clear();
            self.center_cm = None;
            self.length_cm = None;
            self.width_cm = None;
            self.attempted = None;
            actions.push(GuiShellAction::Freeform(GuiFreeformAction::Convert(
                GuiFreeformConvertAction::Clear,
            )));
        }
    }

    pub(super) fn close_after_commit(&mut self) {
        self.document = None;
        self.dock.set_open(false);
        self.face = None;
        self.face_label.clear();
        self.center_cm = None;
        self.length_cm = None;
        self.width_cm = None;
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
        let height = 340.0_f32.min((area.bottom - area.top) - 12.0).max(240.0);
        widget_abi::fit_viewport_properties(ui, CONVERT_DIALOG_TITLE, area, [316.0, height]);
        let _border = crate::theme::property_window_border(ui);
        let mut open = true;
        Self::dockable_window(ui, CONVERT_DIALOG_TITLE, &mut open).build(|| {
            crate::theme::floating_property_shadow(ui);
            draw_properties_header(
                ui,
                icons,
                CONVERT_DIALOG_TITLE,
                "##freeform-convert-adv",
                &mut self.presets_shown,
                None,
                |_| {},
            );
            ui.separator();
            self.draw_body(ui, state);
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
        let Some(pick) = state.freeform_convert_pick.as_ref() else {
            return;
        };
        if pick.document != self.document.unwrap_or(0) || pick.sequence <= self.consumed_pick_seq {
            return;
        }
        self.consumed_pick_seq = pick.sequence;
        self.face = Some(pick.face.clone());
        self.face_label = pick.label.clone();
        self.center_cm = Some(pick.center_cm);
        self.length_cm = Some(pick.length_cm);
        self.width_cm = Some(pick.width_cm);
    }

    fn current_request(&self, state: &GuiCommandState) -> Option<GuiFreeformConvertRequest> {
        let document = state.document?;
        let generation = state.document_generation?;
        let face = self.face.clone()?;
        let center_cm = self.center_cm?;
        let length_cm = self.length_cm?;
        let width_cm = self.width_cm?;
        let length_faces = match self.length_spacing {
            GuiFreeformConvertSpacing::Uniform => parse_faces_count(&self.length_faces_text)?,
            GuiFreeformConvertSpacing::Curvature => {
                parse_faces_count(&self.length_faces_text).unwrap_or(4)
            }
        };
        let width_faces = match self.width_spacing {
            GuiFreeformConvertSpacing::Uniform => parse_faces_count(&self.width_faces_text)?,
            GuiFreeformConvertSpacing::Curvature => {
                parse_faces_count(&self.width_faces_text).unwrap_or(4)
            }
        };
        let length_deviation_mm = match self.length_spacing {
            GuiFreeformConvertSpacing::Uniform => {
                parse_deviation_mm(&self.length_deviation_text).unwrap_or(1.0)
            }
            GuiFreeformConvertSpacing::Curvature => {
                parse_deviation_mm(&self.length_deviation_text)?
            }
        };
        let width_deviation_mm = match self.width_spacing {
            GuiFreeformConvertSpacing::Uniform => {
                parse_deviation_mm(&self.width_deviation_text).unwrap_or(1.0)
            }
            GuiFreeformConvertSpacing::Curvature => parse_deviation_mm(&self.width_deviation_text)?,
        };
        Some(GuiFreeformConvertRequest {
            document,
            generation,
            form_id: state.active_freeform_feature,
            face,
            center_cm,
            length_cm,
            width_cm,
            length_spacing: self.length_spacing,
            width_spacing: self.width_spacing,
            length_faces,
            width_faces,
            length_deviation_mm,
            width_deviation_mm,
        })
    }

    fn sync_preview(
        &mut self,
        request: Option<GuiFreeformConvertRequest>,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if request == self.attempted {
            return;
        }
        self.attempted = request.clone();
        if let Some(req) = request {
            actions.push(GuiShellAction::Freeform(GuiFreeformAction::Convert(
                GuiFreeformConvertAction::Preview(Box::new(req)),
            )));
        }
    }
}
