// SPDX-License-Identifier: GPL-2.0-only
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
