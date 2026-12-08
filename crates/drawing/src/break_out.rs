// SPDX-License-Identifier: GPL-2.0-only
//! Sheet-space boundary polyline generation for drawing Break Out operations.
use crate::crop_view::build_crop_boundary_polyline;
use crate::model::DrawingBreakOutSpec;

/// Sheet-space closed polyline describing an authored Break Out boundary on a drawing view.
#[derive(Clone, Debug, PartialEq)]
pub struct BreakOutBoundaryGeometry {
    pub break_out_name: String,
    pub polyline: Vec<[f64; 2]>,
}

/// Build sheet-space closed boundary polylines for all Break Out operations on a view.
pub fn build_break_out_boundaries(
    view_center_mm: [f64; 2],
    break_outs: &[DrawingBreakOutSpec],
) -> Vec<BreakOutBoundaryGeometry> {
    break_outs
        .iter()
        .map(|spec| BreakOutBoundaryGeometry {
            break_out_name: spec.name.clone(),
            polyline: build_crop_boundary_polyline(view_center_mm, &spec.boundary),
        })
        .collect()
}

#[cfg(test)]
#[path = "break_out_tests.rs"]
mod tests;
