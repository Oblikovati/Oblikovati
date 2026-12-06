// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::model::{DrawingBreakOutDepthMode, DrawingCropBoundary};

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
