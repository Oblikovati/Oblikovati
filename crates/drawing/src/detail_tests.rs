// SPDX-License-Identifier: GPL-2.0-only
use super::*;

#[test]
fn circular_clipping_trims_segments_to_radius() {
    let lines = vec![SavedDrawingLine {
        points: vec![[0., 0.], [20., 0.]],
        hidden: false,
    }];
    let clipped = clip_detail_lines(lines, [10., 0.], [5., 5.], DetailFenceShape::Circular);
    assert_eq!(clipped.len(), 1);
    assert!((clipped[0].points[0][0] - 5.).abs() < 1e-6);
    assert!((clipped[0].points[1][0] - 15.).abs() < 1e-6);
}

#[test]
fn rectangular_clipping_trims_and_rejects_outside_segments() {
    let lines = vec![
        SavedDrawingLine {
            points: vec![[0., 10.], [30., 10.]],
            hidden: false,
        },
        SavedDrawingLine {
            points: vec![[0., 50.], [30., 50.]],
            hidden: true,
        },
    ];
    let clipped = clip_detail_lines(lines, [15., 10.], [5., 4.], DetailFenceShape::Rectangular);
    assert_eq!(clipped.len(), 1);
    assert!((clipped[0].points[0][0] - 10.).abs() < 1e-6);
    assert!((clipped[0].points[1][0] - 20.).abs() < 1e-6);
}
