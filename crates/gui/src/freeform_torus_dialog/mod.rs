// SPDX-License-Identifier: GPL-2.0-only
//! Dockable Properties dialog for Part Freeform Torus (#3918).
mod controls;
pub mod types;

use crate::GuiFreeformBoxPickTarget;
use crate::declarative::view_models::feature::{MAX_TORUS_FACES, MIN_TORUS_FACES};
use crate::feature_properties::freeform::{FreeformDialogShell, FreeformPlanePlacement};
use crate::feature_properties::freeform_macros::impl_freeform_primitive_dialog;
use crate::freeform_box_dialog::parse_length_cm;
pub use types::{
    GuiFreeformTorusAction, GuiFreeformTorusPick, GuiFreeformTorusPreview,
    GuiFreeformTorusPreviewState, GuiFreeformTorusRequest,
};

pub(crate) struct FreeformTorusDialog {
    shell: FreeformDialogShell<GuiFreeformTorusRequest>,
    pub(super) placement: FreeformPlanePlacement,
    pub(super) pick_target: GuiFreeformBoxPickTarget,
    pub(super) radius_text: String,
    pub(super) ring_text: String,
    pub(super) radius_faces_text: String,
    pub(super) ring_faces_text: String,
    pub(super) symmetry_x: bool,
    pub(super) symmetry_y: bool,
    pub(super) symmetry_z: bool,
}

impl Default for FreeformTorusDialog {
    fn default() -> Self {
        Self {
            shell: FreeformDialogShell::default(),
            placement: FreeformPlanePlacement::default(),
            pick_target: GuiFreeformBoxPickTarget::Plane,
            radius_text: "50 mm".to_string(),
            ring_text: "12 mm".to_string(),
            radius_faces_text: "8".to_string(),
            ring_faces_text: "4".to_string(),
            symmetry_x: false,
            symmetry_y: false,
            symmetry_z: false,
        }
    }
}

impl crate::dockable_window::DockableWindow for FreeformTorusDialog {}
impl_freeform_primitive_dialog! {
    dialog: FreeformTorusDialog,
    request: GuiFreeformTorusRequest,
    title: "Torus",
    adv: "##freeform-torus-adv",
    size: (312.0, 380.0, 240.0),
    shell_variant: FreeformTorus,
    action: GuiFreeformTorusAction,
    pick_field: freeform_torus_pick,
    pick_target: GuiFreeformBoxPickTarget,
    preview_field: freeform_torus_preview,
    preview: GuiFreeformTorusPreview,
    current_request: |this, state| {
        let radius_cm = parse_length_cm(&this.radius_text)?;
        let ring_cm = parse_length_cm(&this.ring_text)?;
        if radius_cm <= ring_cm + 1.0e-5 {
            return None;
        }
        Some(GuiFreeformTorusRequest {
            document: state.document?,
            generation: state.document_generation?,
            form_id: state.active_freeform_feature,
            plane: this.placement.plane.clone()?,
            center_cm: this.placement.center_cm?,
            radius_cm,
            ring_cm,
            radius_faces: parse_torus_faces_count(&this.radius_faces_text)?,
            ring_faces: parse_torus_faces_count(&this.ring_faces_text)?,
            symmetry_x: this.symmetry_x,
            symmetry_y: this.symmetry_y,
            symmetry_z: this.symmetry_z,
        })
    }
}

pub(super) fn parse_torus_faces_count(raw: &str) -> Option<u32> {
    let val: u32 = raw.trim().parse().ok()?;
    (MIN_TORUS_FACES..=MAX_TORUS_FACES)
        .contains(&val)
        .then_some(val)
}
