// SPDX-License-Identifier: GPL-2.0-only
//! Dockable Properties dialog for Part Freeform Sphere (#3918).
mod controls;
pub mod types;

use crate::declarative::view_models::feature::MAX_SPHERE_SUBDIVISIONS;
use crate::feature_properties::freeform::{FreeformDialogShell, FreeformPlanePlacement};
use crate::feature_properties::freeform_macros::impl_freeform_primitive_dialog;
use crate::freeform_box_dialog::parse_length_cm;
pub use types::{
    GuiFreeformSphereAction, GuiFreeformSpherePick, GuiFreeformSpherePickTarget,
    GuiFreeformSpherePreview, GuiFreeformSpherePreviewState, GuiFreeformSphereRequest,
};

pub(crate) struct FreeformSphereDialog {
    shell: FreeformDialogShell<GuiFreeformSphereRequest>,
    pub(super) placement: FreeformPlanePlacement,
    pub(super) pick_target: GuiFreeformSpherePickTarget,
    pub(super) radius_text: String,
    pub(super) longitude_text: String,
    pub(super) latitude_text: String,
    pub(super) symmetry_x: bool,
    pub(super) symmetry_y: bool,
    pub(super) symmetry_z: bool,
}

impl Default for FreeformSphereDialog {
    fn default() -> Self {
        Self {
            shell: FreeformDialogShell::default(),
            placement: FreeformPlanePlacement::default(),
            pick_target: GuiFreeformSpherePickTarget::Plane,
            radius_text: "50 mm".to_string(),
            longitude_text: "4".to_string(),
            latitude_text: "4".to_string(),
            symmetry_x: false,
            symmetry_y: false,
            symmetry_z: false,
        }
    }
}

impl crate::dockable_window::DockableWindow for FreeformSphereDialog {}
impl_freeform_primitive_dialog! {
    dialog: FreeformSphereDialog,
    request: GuiFreeformSphereRequest,
    title: "Sphere",
    adv: "##freeform-sphere-adv",
    size: (312.0, 360.0, 240.0),
    shell_variant: FreeformSphere,
    action: GuiFreeformSphereAction,
    pick_field: freeform_sphere_pick,
    pick_target: GuiFreeformSpherePickTarget,
    preview_field: freeform_sphere_preview,
    preview: GuiFreeformSpherePreview,
    current_request: |this, state| Some(GuiFreeformSphereRequest {
        document: state.document?,
        generation: state.document_generation?,
        form_id: state.active_freeform_feature,
        plane: this.placement.plane.clone()?,
        center_cm: this.placement.center_cm?,
        radius_cm: parse_length_cm(&this.radius_text)?,
        longitude: parse_subdivision_count(&this.longitude_text)?,
        latitude: parse_subdivision_count(&this.latitude_text)?,
        symmetry_x: this.symmetry_x,
        symmetry_y: this.symmetry_y,
        symmetry_z: this.symmetry_z,
    })
}

pub(super) fn parse_subdivision_count(raw: &str) -> Option<u32> {
    let val: u32 = raw.trim().parse().ok()?;
    (1..=MAX_SPHERE_SUBDIVISIONS).contains(&val).then_some(val)
}
