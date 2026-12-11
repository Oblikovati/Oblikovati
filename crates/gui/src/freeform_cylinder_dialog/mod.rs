// SPDX-License-Identifier: GPL-2.0-only
//! Dockable Properties dialog for Part Freeform Cylinder (#3918).
mod controls;
pub mod types;

use crate::declarative::view_models::feature::{
    FreeformCylinderDirection, MAX_CYLINDER_FACES, MIN_CYLINDER_DIAMETER_FACES,
};
use crate::feature_properties::freeform::{FreeformDialogShell, FreeformPlanePlacement};
use crate::feature_properties::freeform_macros::impl_freeform_primitive_dialog;
use crate::freeform_box_dialog::parse_length_cm;
pub use types::{
    GuiFreeformCylinderAction, GuiFreeformCylinderPick, GuiFreeformCylinderPickTarget,
    GuiFreeformCylinderPreview, GuiFreeformCylinderPreviewState, GuiFreeformCylinderRequest,
};

pub(crate) struct FreeformCylinderDialog {
    shell: FreeformDialogShell<GuiFreeformCylinderRequest>,
    pub(super) placement: FreeformPlanePlacement,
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
}

impl Default for FreeformCylinderDialog {
    fn default() -> Self {
        Self {
            shell: FreeformDialogShell::default(),
            placement: FreeformPlanePlacement::default(),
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
        }
    }
}

impl crate::dockable_window::DockableWindow for FreeformCylinderDialog {}
impl_freeform_primitive_dialog! {
    dialog: FreeformCylinderDialog,
    request: GuiFreeformCylinderRequest,
    title: "Cylinder",
    adv: "##freeform-cyl-adv",
    size: (312.0, 460.0, 260.0),
    shell_variant: FreeformCylinder,
    action: GuiFreeformCylinderAction,
    pick_field: freeform_cylinder_pick,
    pick_target: GuiFreeformCylinderPickTarget,
    preview_field: freeform_cylinder_preview,
    preview: GuiFreeformCylinderPreview,
    current_request: |this, state| Some(GuiFreeformCylinderRequest {
        document: state.document?,
        generation: state.document_generation?,
        form_id: state.active_freeform_feature,
        plane: this.placement.plane.clone()?,
        center_cm: this.placement.center_cm?,
        radius_cm: parse_length_cm(&this.radius_text)?,
        height_cm: parse_length_cm(&this.height_text)?,
        diameter_faces: parse_cylinder_faces(
            &this.diameter_faces_text,
            MIN_CYLINDER_DIAMETER_FACES,
        )?,
        height_faces: parse_cylinder_faces(&this.height_faces_text, 1)?,
        direction: this.direction,
        capped: this.capped,
        symmetry_x: this.symmetry_x,
        symmetry_y: this.symmetry_y,
        symmetry_z: this.symmetry_z,
    })
}

pub(super) fn parse_cylinder_faces(raw: &str, min: u32) -> Option<u32> {
    let val: u32 = raw.trim().parse().ok()?;
    (min..=MAX_CYLINDER_FACES).contains(&val).then_some(val)
}
