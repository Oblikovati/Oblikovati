// SPDX-License-Identifier: GPL-2.0-only
//! Geometric clipping and boundary polyline generation for drawing crop views.
use crate::detail::{clip_detail_lines, clip_detail_shaded};
use crate::shaded::ShadedDrawingTriangle;
use oblikovati_model::drawing::{DetailFenceShape, DrawingCropBoundary, DrawingCropSpec};
use oblikovati_persistence::package::SavedDrawingLine;
use std::f64::consts::TAU;

const CIRCLE_SEGMENTS: usize = 64;

/// Sheet-space closed polyline describing a view's authored crop boundary.
#[derive(Clone, Debug, PartialEq)]
pub struct CropBoundaryGeometry {
    pub crop_name: String,
    pub display_cut_lines: bool,
    pub polyline: Vec<[f64; 2]>,
}

/// Build the closed sheet-space polyline for a rectangular or circular crop boundary.
pub fn build_crop_boundary_polyline(
    view_center_mm: [f64; 2],
    boundary: &DrawingCropBoundary,
) -> Vec<[f64; 2]> {
    match *boundary {
        DrawingCropBoundary::Rectangular { min_mm, max_mm } => {
            let x0 = view_center_mm[0] + min_mm[0].min(max_mm[0]);
            let x1 = view_center_mm[0] + min_mm[0].max(max_mm[0]);
            let y0 = view_center_mm[1] + min_mm[1].min(max_mm[1]);
            let y1 = view_center_mm[1] + min_mm[1].max(max_mm[1]);
            vec![[x0, y0], [x1, y0], [x1, y1], [x0, y1], [x0, y0]]
        }
        DrawingCropBoundary::Circular {
            center_mm,
            radius_mm,
        } => {
            let cx = view_center_mm[0] + center_mm[0];
            let cy = view_center_mm[1] + center_mm[1];
            let r = radius_mm.abs();
            (0..=CIRCLE_SEGMENTS)
                .map(|i| {
                    let angle = TAU * (i as f64) / (CIRCLE_SEGMENTS as f64);
                    [cx + r * angle.cos(), cy + r * angle.sin()]
                })
                .collect()
        }
    }
}

/// Clip projected lines and shaded triangles to the view's crop boundary and return its polyline.
pub fn apply_view_crop(
    view_center_mm: [f64; 2],
    spec: &DrawingCropSpec,
    lines: &mut Vec<SavedDrawingLine>,
    shaded: &mut Vec<ShadedDrawingTriangle>,
) -> CropBoundaryGeometry {
    let (center, extents, shape) = match spec.boundary {
        DrawingCropBoundary::Rectangular { min_mm, max_mm } => {
            let x0 = min_mm[0].min(max_mm[0]);
            let x1 = min_mm[0].max(max_mm[0]);
            let y0 = min_mm[1].min(max_mm[1]);
            let y1 = min_mm[1].max(max_mm[1]);
            (
                [
                    view_center_mm[0] + 0.5 * (x0 + x1),
                    view_center_mm[1] + 0.5 * (y0 + y1),
                ],
                [0.5 * (x1 - x0), 0.5 * (y1 - y0)],
                DetailFenceShape::Rectangular,
            )
        }
        DrawingCropBoundary::Circular {
            center_mm,
            radius_mm,
        } => (
            [
                view_center_mm[0] + center_mm[0],
                view_center_mm[1] + center_mm[1],
            ],
            [radius_mm.abs(), radius_mm.abs()],
            DetailFenceShape::Circular,
        ),
    };
    let taken_lines = std::mem::take(lines);
    *lines = clip_detail_lines(taken_lines, center, extents, shape);
    let taken_shaded = std::mem::take(shaded);
    *shaded = clip_detail_shaded(taken_shaded, center, extents, shape);
    CropBoundaryGeometry {
        crop_name: spec.name.clone(),
        display_cut_lines: spec.display_cut_lines,
        polyline: build_crop_boundary_polyline(view_center_mm, &spec.boundary),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rectangular_crop_clips_lines_and_builds_closed_box() {
        let spec = DrawingCropSpec {
            name: "Crop".into(),
            boundary: DrawingCropBoundary::Rectangular {
                min_mm: [-10.0, -5.0],
                max_mm: [5.0, 5.0],
            },
            source_sketch: None,
            display_cut_lines: true,
        };
        let mut lines = vec![SavedDrawingLine {
            points: vec![[80.0, 100.0], [130.0, 100.0]],
            hidden: false,
        }];
        let mut shaded = Vec::new();
        let geom = apply_view_crop([100.0, 100.0], &spec, &mut lines, &mut shaded);
        assert_eq!(lines.len(), 1);
        assert!((lines[0].points[0][0] - 90.0).abs() < 1e-6);
        assert!((lines[0].points[1][0] - 105.0).abs() < 1e-6);
        assert_eq!(geom.polyline.len(), 5);
        assert_eq!(geom.polyline.first(), geom.polyline.last());
    }

    #[test]
    fn circular_crop_clips_lines_to_circle_and_closes_ring() {
        let spec = DrawingCropSpec {
            name: "Crop".into(),
            boundary: DrawingCropBoundary::Circular {
                center_mm: [0.0, 0.0],
                radius_mm: 8.0,
            },
            source_sketch: Some("Sketch1".into()),
            display_cut_lines: true,
        };
        let mut lines = vec![
            SavedDrawingLine {
                points: vec![[80.0, 100.0], [120.0, 100.0]],
                hidden: false,
            },
            SavedDrawingLine {
                points: vec![[80.0, 120.0], [120.0, 120.0]],
                hidden: false,
            },
        ];
        let mut shaded = Vec::new();
        let geom = apply_view_crop([100.0, 100.0], &spec, &mut lines, &mut shaded);
        assert_eq!(lines.len(), 1);
        assert!((lines[0].points[0][0] - 92.0).abs() < 1e-6);
        assert!((lines[0].points[1][0] - 108.0).abs() < 1e-6);
        assert_eq!(geom.polyline.len(), CIRCLE_SEGMENTS + 1);
        let first = geom.polyline[0];
        let last = geom.polyline[CIRCLE_SEGMENTS];
        assert!((first[0] - last[0]).abs() < 1e-6 && (first[1] - last[1]).abs() < 1e-6);
    }
}
