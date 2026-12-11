// SPDX-License-Identifier: GPL-2.0-only
//! Public GUI state snapshots for 3D Sketch Silhouette Curve authoring.
use oblikovati_foundation::{DocumentSketchId, SketchLocalEntityId as SketchEntityId};

/// Active selector inside the Create Silhouette Curve dialog.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiSpatialSilhouettePickMode {
    Body,
    #[default]
    Direction,
    Faces,
}

/// Read-only GUI state snapshot for the Create Silhouette Curve dialog and viewport cues.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GuiSpatialSilhouetteState {
    pub active: bool,
    pub editing: Option<(DocumentSketchId, SketchEntityId)>,
    pub pick_mode: GuiSpatialSilhouettePickMode,
    pub body_name: Option<String>,
    pub body_highlighted_cyan: bool,
    pub direction_label: Option<String>,
    pub direction_preview_visible: bool,
    pub exclude_straight_faces: bool,
    pub exclude_internal_faces: bool,
    pub excluded_face_count: usize,
    pub can_ok: bool,
    pub can_apply: bool,
    pub update_error: Option<String>,
}
