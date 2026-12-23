// SPDX-License-Identifier: GPL-2.0-only
use super::super::DrawingError;
use crate::view_frame::ViewFrame;
use oblikovati_api::types::BaseViewOrientation;
use serde::{Deserialize, Serialize};

/// Orthonormal 3D viewing frame for an auxiliary view derived from a parent edge.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AuxiliaryProjectionFrame {
    /// The direction toward the viewer.
    pub normal: [f64; 3],
    /// The direction that the sheet shows to the left; see `ViewFrame::from_saved`.
    pub x_direction: [f64; 3],
}

/// Derive a 3D auxiliary projection frame perpendicular to a 2D straight edge on the parent view.
pub fn auxiliary_frame_from_parent_edge(
    parent_orientation: BaseViewOrientation,
    edge_dir_sheet: [f64; 2],
    side: f64,
) -> Result<AuxiliaryProjectionFrame, DrawingError> {
    let edge_len = edge_dir_sheet[0].hypot(edge_dir_sheet[1]);
    if !edge_len.is_finite() || edge_len <= crate::tolerances::MODEL_EPS || !side.is_finite() {
        return Err(DrawingError(format!(
            "auxiliary edge direction {edge_dir_sheet:?}: expected a non-zero finite direction"
        )));
    }
    let [dx, dy] = [edge_dir_sheet[0] / edge_len, edge_dir_sheet[1] / edge_len];
    let parent = ViewFrame::standard(parent_orientation).map_err(DrawingError)?;
    let along = parent.direction([dx, dy]);
    let sign = if side < 0. { -1. } else { 1. };
    let toward_viewer = parent.direction([-sign * dy, sign * dx]);
    Ok(ViewFrame::new(toward_viewer, along).to_saved())
}
