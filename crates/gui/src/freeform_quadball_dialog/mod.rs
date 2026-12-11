// SPDX-License-Identifier: GPL-2.0-only
//! Dockable Properties dialog for Part Freeform Quadball (#3918).
mod controls;
pub mod types;

use crate::declarative::view_models::feature::{
    DEFAULT_QUADBALL_FACES, MAX_QUADBALL_FACES, MIN_QUADBALL_FACES,
};
use crate::feature_properties::freeform::{FreeformDialogShell, FreeformPlanePlacement};
use crate::feature_properties::freeform_macros::impl_freeform_primitive_dialog;
use crate::freeform_box_dialog::parse_length_cm;
pub use types::{
    GuiFreeformQuadballAction, GuiFreeformQuadballPick, GuiFreeformQuadballPickTarget,
    GuiFreeformQuadballPreview, GuiFreeformQuadballPreviewState, GuiFreeformQuadballRequest,
};

pub(crate) struct FreeformQuadballDialog {
    shell: FreeformDialogShell<GuiFreeformQuadballRequest>,
    pub(super) placement: FreeformPlanePlacement,
    pub(super) pick_target: GuiFreeformQuadballPickTarget,
    pub(super) radius_text: String,
    pub(super) faces_text: String,
    pub(super) symmetry_x: bool,
    pub(super) symmetry_y: bool,
    pub(super) symmetry_z: bool,
}

impl Default for FreeformQuadballDialog {
    fn default() -> Self {
        Self {
            shell: FreeformDialogShell::default(),
            placement: FreeformPlanePlacement::default(),
            pick_target: GuiFreeformQuadballPickTarget::Plane,
            radius_text: "50 mm".to_string(),
            faces_text: format_quadball_faces(DEFAULT_QUADBALL_FACES),
            symmetry_x: false,
            symmetry_y: false,
            symmetry_z: false,
        }
    }
}

impl crate::dockable_window::DockableWindow for FreeformQuadballDialog {}
impl_freeform_primitive_dialog! {
    dialog: FreeformQuadballDialog,
    request: GuiFreeformQuadballRequest,
    title: "Quadball",
    adv: "##freeform-quadball-adv",
    size: (312.0, 340.0, 220.0),
    shell_variant: FreeformQuadball,
    action: GuiFreeformQuadballAction,
    pick_field: freeform_quadball_pick,
    pick_target: GuiFreeformQuadballPickTarget,
    preview_field: freeform_quadball_preview,
    preview: GuiFreeformQuadballPreview,
    current_request: |this, state| Some(GuiFreeformQuadballRequest {
        document: state.document?,
        generation: state.document_generation?,
        form_id: state.active_freeform_feature,
        plane: this.placement.plane.clone()?,
        center_cm: this.placement.center_cm?,
        radius_cm: parse_length_cm(&this.radius_text)?,
        faces: parse_quadball_faces(&this.faces_text)?,
        symmetry_x: this.symmetry_x,
        symmetry_y: this.symmetry_y,
        symmetry_z: this.symmetry_z,
    })
}

pub(super) fn format_quadball_faces(count: u32) -> String {
    format!("{count} Span")
}

pub(super) fn parse_quadball_faces(raw: &str) -> Option<u32> {
    let trimmed = raw.trim();
    let num = trimmed
        .strip_suffix("Span")
        .or_else(|| trimmed.strip_suffix("span"))
        .map(str::trim)
        .unwrap_or(trimmed);
    let val: u32 = num.parse().ok()?;
    (MIN_QUADBALL_FACES..=MAX_QUADBALL_FACES)
        .contains(&val)
        .then_some(val)
}
