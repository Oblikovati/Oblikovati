// SPDX-License-Identifier: GPL-2.0-only
use super::super::DrawingError;
use oblikovati_api::types::{
    BASE_VIEW_BACK, BASE_VIEW_BOTTOM, BASE_VIEW_FRONT, BASE_VIEW_ISO, BASE_VIEW_LEFT,
    BASE_VIEW_RIGHT, BASE_VIEW_TOP, BaseViewOrientation,
};
use serde::{Deserialize, Serialize};

/// Orthonormal 3D viewing frame for an auxiliary view derived from a parent edge.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AuxiliaryProjectionFrame {
    pub normal: [f64; 3],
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
    let (z_raw, x_raw) = match parent_orientation {
        BASE_VIEW_FRONT => ([0., -1., 0.], [-1., 0., 0.]),
        BASE_VIEW_BACK => ([0., 1., 0.], [1., 0., 0.]),
        BASE_VIEW_TOP => ([0., 0., 1.], [-1., 0., 0.]),
        BASE_VIEW_BOTTOM => ([0., 0., -1.], [-1., 0., 0.]),
        BASE_VIEW_RIGHT => ([1., 0., 0.], [0., -1., 0.]),
        BASE_VIEW_LEFT => ([-1., 0., 0.], [0., 1., 0.]),
        BASE_VIEW_ISO => ([1., -1., 1.], [-1., -1., 0.]),
        _ => {
            return Err(DrawingError(format!(
                "parent orientation {parent_orientation:?}: expected a standard base orientation"
            )));
        }
    };
    let z = normalize3(z_raw);
    let x = normalize3(x_raw);
    let up = normalize3(cross3(x, z));
    let hinge = normalize3([
        dx * x[0] + dy * up[0],
        dx * x[1] + dy * up[1],
        dx * x[2] + dy * up[2],
    ]);
    let sign = if side < 0. { -1. } else { 1. };
    let normal = normalize3([
        sign * (-dy * x[0] + dx * up[0]),
        sign * (-dy * x[1] + dx * up[1]),
        sign * (-dy * x[2] + dx * up[2]),
    ]);
    Ok(AuxiliaryProjectionFrame {
        normal,
        x_direction: hinge,
    })
}

fn cross3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn normalize3(v: [f64; 3]) -> [f64; 3] {
    let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if len <= crate::tolerances::NORM_EPS {
        [0., 0., 1.]
    } else {
        [v[0] / len, v[1] / len, v[2] / len]
    }
}
