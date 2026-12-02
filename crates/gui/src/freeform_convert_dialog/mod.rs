// SPDX-License-Identifier: GPL-2.0-only
//! Dockable Properties dialog for Part Convert to Freeform (#3918).
mod controls;
pub mod types;

use crate::dockable_window::DockableWindow;
use crate::feature_properties::freeform::{FreeformDialogShell, FreeformPanelDialog};
use crate::feature_properties::freeform_macros::impl_freeform_shell_methods;
use crate::freeform_box_dialog::parse_faces_count;
use crate::{GuiCommandState, GuiFreeformAction, GuiShellAction};
use imgui::Ui;
use oblikovati_model::feature::work_plane::WorkPlaneReference;
use types::parse_deviation_mm;
pub use types::{
    GuiFreeformConvertAction, GuiFreeformConvertPick, GuiFreeformConvertPreview,
    GuiFreeformConvertPreviewState, GuiFreeformConvertRequest, GuiFreeformConvertSpacing,
};

pub(crate) const CONVERT_DIALOG_TITLE: &str = "Convert to Freeform";

pub(crate) struct FreeformConvertDialog {
    shell: FreeformDialogShell<GuiFreeformConvertRequest>,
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
}

impl Default for FreeformConvertDialog {
    fn default() -> Self {
        Self {
            shell: FreeformDialogShell::default(),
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
        }
    }
}

impl DockableWindow for FreeformConvertDialog {}

impl FreeformPanelDialog for FreeformConvertDialog {
    type Request = GuiFreeformConvertRequest;
    const TITLE: &'static str = CONVERT_DIALOG_TITLE;
    const ADV_POPUP_ID: &'static str = "##freeform-convert-adv";
    const SIZE: (f32, f32, f32) = (316.0, 340.0, 240.0);

    fn shell(&self) -> &FreeformDialogShell<Self::Request> {
        &self.shell
    }

    fn shell_mut(&mut self) -> &mut FreeformDialogShell<Self::Request> {
        &mut self.shell
    }

    fn clear_action(&self) -> GuiShellAction {
        GuiShellAction::Freeform(GuiFreeformAction::Convert(GuiFreeformConvertAction::Clear))
    }

    fn preview_action(&self, req: Self::Request) -> GuiShellAction {
        GuiShellAction::Freeform(GuiFreeformAction::Convert(
            GuiFreeformConvertAction::Preview(Box::new(req)),
        ))
    }

    fn commit_action(&self, req: Self::Request) -> GuiShellAction {
        GuiShellAction::Freeform(GuiFreeformAction::Convert(
            GuiFreeformConvertAction::Commit(Box::new(req)),
        ))
    }

    fn on_close(&mut self) {
        self.face = None;
        self.face_label.clear();
        self.center_cm = None;
        self.length_cm = None;
        self.width_cm = None;
    }

    fn consume_pick(&mut self, state: &GuiCommandState) {
        let Some(pick) = state.freeform_convert_pick.as_ref() else {
            return;
        };
        if pick.document != self.shell.document.unwrap_or(0)
            || pick.sequence <= self.shell.consumed_pick_seq
        {
            return;
        }
        self.shell.consumed_pick_seq = pick.sequence;
        self.face = Some(pick.face.clone());
        self.face_label = pick.label.clone();
        self.center_cm = Some(pick.center_cm);
        self.length_cm = Some(pick.length_cm);
        self.width_cm = Some(pick.width_cm);
    }

    fn current_request(&self, state: &GuiCommandState) -> Option<GuiFreeformConvertRequest> {
        let (length_faces, length_deviation_mm) = parse_spacing_params(
            self.length_spacing,
            &self.length_faces_text,
            &self.length_deviation_text,
        )?;
        let (width_faces, width_deviation_mm) = parse_spacing_params(
            self.width_spacing,
            &self.width_faces_text,
            &self.width_deviation_text,
        )?;
        Some(GuiFreeformConvertRequest {
            document: state.document?,
            generation: state.document_generation?,
            form_id: state.active_freeform_feature,
            face: self.face.clone()?,
            center_cm: self.center_cm?,
            length_cm: self.length_cm?,
            width_cm: self.width_cm?,
            length_spacing: self.length_spacing,
            width_spacing: self.width_spacing,
            length_faces,
            width_faces,
            length_deviation_mm,
            width_deviation_mm,
        })
    }

    fn is_preview_ready(&self, state: &GuiCommandState, req: &Self::Request) -> bool {
        state
            .freeform_convert_preview
            .as_ref()
            .is_some_and(|preview| {
                preview.request == *req
                    && matches!(preview.result, GuiFreeformConvertPreview::Ready)
            })
    }

    fn draw_body(&mut self, ui: &Ui, state: &GuiCommandState, _actions: &mut Vec<GuiShellAction>) {
        self.draw_controls(ui, state);
    }
}

impl_freeform_shell_methods!(
    FreeformConvertDialog,
    freeform_convert_pick,
    GuiShellAction::Freeform(GuiFreeformAction::Convert(GuiFreeformConvertAction::Open))
);

fn parse_spacing_params(
    spacing: GuiFreeformConvertSpacing,
    faces_text: &str,
    deviation_text: &str,
) -> Option<(u32, f64)> {
    match spacing {
        GuiFreeformConvertSpacing::Uniform => {
            let faces = parse_faces_count(faces_text)?;
            let dev = parse_deviation_mm(deviation_text).unwrap_or(1.0);
            Some((faces, dev))
        }
        GuiFreeformConvertSpacing::Curvature => {
            let faces = parse_faces_count(faces_text).unwrap_or(4);
            let dev = parse_deviation_mm(deviation_text)?;
            Some((faces, dev))
        }
    }
}
