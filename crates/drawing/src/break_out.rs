// SPDX-License-Identifier: GPL-2.0-only
//! Sheet-space boundary polyline generation for drawing Break Out operations.
use crate::crop_view::build_crop_boundary_polyline;
use oblikovati_model::drawing::DrawingBreakOutSpec;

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
mod tests {
    use super::*;
    use oblikovati_model::drawing::{DrawingBreakOutDepthMode, DrawingCropBoundary};

    #[test]
    fn builds_closed_circular_break_out_boundary() {
        let spec = DrawingBreakOutSpec {
            name: "Break Out1".into(),
            boundary: DrawingCropBoundary::Circular {
                center_mm: [2.0, -3.0],
                radius_mm: 10.0,
            },
            source_sketch: "Sketch1".into(),
            depth_mode: DrawingBreakOutDepthMode::ThroughPart,
            depth_mm: 0.0,
            depth_point_mm: None,
            target_part: Some("VIEW1".into()),
            section_all_parts: false,
            components_within_section_cut: false,
        };
        let boundaries = build_break_out_boundaries([100.0, 120.0], &[spec]);
        assert_eq!(boundaries.len(), 1);
        assert_eq!(boundaries[0].break_out_name, "Break Out1");
        assert!(boundaries[0].polyline.len() >= 32);
        let first = boundaries[0].polyline[0];
        let last = *boundaries[0].polyline.last().unwrap();
        assert!((first[0] - last[0]).abs() < 1e-6 && (first[1] - last[1]).abs() < 1e-6);
    }
}
