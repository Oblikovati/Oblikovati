// SPDX-License-Identifier: GPL-2.0-only
use super::*;

fn box_lines(cx: f64, cy: f64, w: f64, h: f64) -> Vec<SavedDrawingLine> {
    let (x0, x1) = (cx - w * 0.5, cx + w * 0.5);
    let (y0, y1) = (cy - h * 0.5, cy + h * 0.5);
    vec![SavedDrawingLine {
        points: vec![[x0, y0], [x1, y0], [x1, y1], [x0, y1], [x0, y0]],
        hidden: false,
    }]
}

#[test]
fn horizontal_break_shortens_width_and_adds_jagged_or_structural_boundaries() {
    let mut lines = box_lines(200.0, 150.0, 120.0, 20.0);
    let mut shaded = Vec::new();
    let spec = DrawingBreakSpec {
        name: "Break1".into(),
        style: DrawingBreakStyle::Rectangular,
        orientation: DrawingBreakOrientation::Horizontal,
        start_offset_mm: -20.0,
        end_offset_mm: 20.0,
        gap_mm: 5.0,
        display_amplitude: 1.0,
        symbols: 1,
        propagate_to_parent: false,
    };
    let boundaries = apply_view_breaks([200.0, 150.0], &[spec], &mut lines, &mut shaded);
    assert_eq!(boundaries.len(), 1);
    assert_eq!(boundaries[0].polylines.len(), 2);
    // Rectangular style produces repeated jagged vertices (> 8 points per boundary).
    assert!(boundaries[0].polylines[0].len() >= 10);
    let bounds = drawing_view_bounds(lines.iter().flat_map(|l| l.points.iter().copied())).unwrap();
    let width = bounds[1][0] - bounds[0][0];
    // Original width 120mm minus (40 - 5) = 85mm.
    assert!(
        (width - 85.0).abs() < 1e-3,
        "expected ~85mm width, got {width}"
    );
}

#[test]
fn vertical_break_shortens_height_between_horizontal_boundaries() {
    let mut lines = box_lines(200.0, 150.0, 20.0, 120.0);
    let mut shaded = Vec::new();
    let spec = DrawingBreakSpec {
        name: "Break1".into(),
        style: DrawingBreakStyle::Structural,
        orientation: DrawingBreakOrientation::Vertical,
        start_offset_mm: -20.0,
        end_offset_mm: 20.0,
        gap_mm: 5.0,
        display_amplitude: 1.0,
        symbols: 1,
        propagate_to_parent: false,
    };
    let boundaries = apply_view_breaks([200.0, 150.0], &[spec], &mut lines, &mut shaded);
    assert_eq!(boundaries.len(), 1);
    assert_eq!(boundaries[0].polylines[0].len(), 6);
    let bounds = drawing_view_bounds(lines.iter().flat_map(|l| l.points.iter().copied())).unwrap();
    let height = bounds[1][1] - bounds[0][1];
    assert!(
        (height - 85.0).abs() < 1e-3,
        "expected ~85mm height, got {height}"
    );
}
