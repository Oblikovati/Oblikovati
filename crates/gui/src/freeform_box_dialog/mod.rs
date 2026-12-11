// SPDX-License-Identifier: GPL-2.0-only
//! Dockable Properties dialog for Part Freeform Box (#3918).
mod controls;
pub mod types;

use crate::declarative::view_models::feature::{FreeformBoxDirection, MAX_BOX_FACES};
use crate::feature_properties::freeform::{FreeformDialogShell, FreeformPlanePlacement};
use crate::feature_properties::freeform_macros::impl_freeform_primitive_dialog;
pub use types::{
    GuiFreeformAction, GuiFreeformBoxAction, GuiFreeformBoxPick, GuiFreeformBoxPickTarget,
    GuiFreeformBoxPreview, GuiFreeformBoxPreviewState, GuiFreeformBoxRequest,
};

pub(crate) struct FreeformBoxDialog {
    shell: FreeformDialogShell<GuiFreeformBoxRequest>,
    pub(super) placement: FreeformPlanePlacement,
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
}

impl Default for FreeformBoxDialog {
    fn default() -> Self {
        Self {
            shell: FreeformDialogShell::default(),
            placement: FreeformPlanePlacement::default(),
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
        }
    }
}

impl crate::dockable_window::DockableWindow for FreeformBoxDialog {}
impl_freeform_primitive_dialog! {
    dialog: FreeformBoxDialog,
    request: GuiFreeformBoxRequest,
    title: "Box",
    adv: "##freeform-box-adv",
    size: (312.0, 460.0, 260.0),
    shell_variant: FreeformBox,
    action: GuiFreeformBoxAction,
    pick_field: freeform_box_pick,
    pick_target: GuiFreeformBoxPickTarget,
    preview_field: freeform_box_preview,
    preview: GuiFreeformBoxPreview,
    current_request: |this, state| Some(GuiFreeformBoxRequest {
        document: state.document?,
        generation: state.document_generation?,
        form_id: state.active_freeform_feature,
        plane: this.placement.plane.clone()?,
        center_cm: this.placement.center_cm?,
        length_cm: parse_length_cm(&this.length_text)?,
        width_cm: parse_length_cm(&this.width_text)?,
        height_cm: parse_length_cm(&this.height_text)?,
        length_faces: parse_faces_count(&this.length_faces_text)?,
        width_faces: parse_faces_count(&this.width_faces_text)?,
        height_faces: parse_faces_count(&this.height_faces_text)?,
        direction: this.direction,
        symmetry_length: this.symmetry_length,
        symmetry_width: this.symmetry_width,
        symmetry_height: this.symmetry_height,
    })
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
