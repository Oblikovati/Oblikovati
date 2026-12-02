// SPDX-License-Identifier: GPL-2.0-only
//! Dockable Properties dialog for Part Freeform Plane (#3918).
mod controls;
pub mod types;

use crate::feature_properties::freeform::{FreeformDialogShell, FreeformPlanePlacement};
use crate::feature_properties::freeform_macros::impl_freeform_primitive_dialog;
use crate::freeform_box_dialog::{parse_faces_count, parse_length_cm};
pub use types::{
    GuiFreeformPlaneAction, GuiFreeformPlanePick, GuiFreeformPlanePickTarget,
    GuiFreeformPlanePreview, GuiFreeformPlanePreviewState, GuiFreeformPlaneRequest,
};

pub(crate) struct FreeformPlaneDialog {
    shell: FreeformDialogShell<GuiFreeformPlaneRequest>,
    pub(super) placement: FreeformPlanePlacement,
    pub(super) pick_target: GuiFreeformPlanePickTarget,
    pub(super) length_text: String,
    pub(super) width_text: String,
    pub(super) length_faces_text: String,
    pub(super) width_faces_text: String,
    pub(super) symmetry_length: bool,
    pub(super) symmetry_width: bool,
}

impl Default for FreeformPlaneDialog {
    fn default() -> Self {
        Self {
            shell: FreeformDialogShell::default(),
            placement: FreeformPlanePlacement::default(),
            pick_target: GuiFreeformPlanePickTarget::Plane,
            length_text: "75 mm".to_string(),
            width_text: "50 mm".to_string(),
            length_faces_text: "2".to_string(),
            width_faces_text: "2".to_string(),
            symmetry_length: false,
            symmetry_width: false,
        }
    }
}

impl crate::dockable_window::DockableWindow for FreeformPlaneDialog {}
impl_freeform_primitive_dialog! {
    dialog: FreeformPlaneDialog,
    request: GuiFreeformPlaneRequest,
    title: "Plane",
    adv: "##freeform-plane-adv",
    size: (312.0, 380.0, 240.0),
    shell_variant: FreeformPlane,
    action: GuiFreeformPlaneAction,
    pick_field: freeform_plane_pick,
    pick_target: GuiFreeformPlanePickTarget,
    preview_field: freeform_plane_preview,
    preview: GuiFreeformPlanePreview,
    current_request: |this, state| Some(GuiFreeformPlaneRequest {
        document: state.document?,
        generation: state.document_generation?,
        form_id: state.active_freeform_feature,
        plane: this.placement.plane.clone()?,
        center_cm: this.placement.center_cm?,
        length_cm: parse_length_cm(&this.length_text)?,
        width_cm: parse_length_cm(&this.width_text)?,
        length_faces: parse_faces_count(&this.length_faces_text)?,
        width_faces: parse_faces_count(&this.width_faces_text)?,
        symmetry_length: this.symmetry_length,
        symmetry_width: this.symmetry_width,
    })
}
