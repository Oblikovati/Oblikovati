// SPDX-License-Identifier: GPL-2.0-only
//! Clipping of client graphics by the planes of the view.

use super::*;

const RED: [f32; 4] = [1.0, 0.0, 0.0, 1.0];
const BLUE: [f32; 4] = [0.0, 0.0, 1.0, 1.0];

fn corner(x: f64, y: f64, color: [f32; 4]) -> ViewportCorner {
    ViewportCorner {
        at: [x, y, 0.0],
        normal: None,
        color,
    }
}

/// Remove all points with x > `limit`.
fn left_of(limit: f64) -> SectionClipPlane {
    SectionClipPlane::new([limit, 0.0, 0.0], [1.0, 0.0, 0.0]).unwrap()
}

fn clipped(shape: ViewportGraphicShape, limit: f64) -> Option<ViewportGraphicShape> {
    let graphic = ViewportGraphic {
        shape,
        on_top: false,
        priority: 0,
    };
    graphic
        .clipped(&[left_of(limit)])
        .map(|graphic| graphic.shape)
}

fn area([a, b, c]: &[ViewportCorner; 3]) -> f64 {
    let turn = (b.at[0] - a.at[0]) * (c.at[1] - a.at[1]);
    (turn - (b.at[1] - a.at[1]) * (c.at[0] - a.at[0])) / 2.0
}

#[test]
fn a_cut_triangle_keeps_its_direction_its_area_and_its_colors() {
    let corners = [
        corner(0.0, 0.0, RED),
        corner(4.0, 0.0, BLUE),
        corner(0.0, 4.0, RED),
    ];
    let shape = ViewportGraphicShape::Triangles(vec![corners]);
    let Some(ViewportGraphicShape::Triangles(kept)) = clipped(shape.clone(), 2.0) else {
        panic!("expected triangles")
    };
    assert_eq!(kept.len(), 2);
    assert_eq!(kept.iter().map(area).sum::<f64>(), 6.0);
    let cut = kept.iter().flatten().find(|it| it.at == [2.0, 0.0, 0.0]);
    assert_eq!(cut.unwrap().color, [0.5, 0.0, 0.5, 1.0]);
    assert_eq!(clipped(shape.clone(), -1.0), None);
    assert_eq!(clipped(shape.clone(), 4.0), Some(shape));
}

#[test]
fn lines_points_and_labels_lose_their_hidden_part() {
    let ends = [corner(0.0, 0.0, RED), corner(4.0, 0.0, BLUE)];
    let line = ViewportGraphicShape::Lines {
        segments: vec![ends],
        pattern: ViewportLinePattern::Continuous,
        width: 1.0,
    };
    let Some(ViewportGraphicShape::Lines { segments, .. }) = clipped(line.clone(), 1.0) else {
        panic!("expected lines")
    };
    assert_eq!(segments[0].map(|end| end.at[0]), [0.0, 1.0]);
    assert_eq!(clipped(line, 0.0), None, "one end point is not a line");
    let points = ViewportGraphicShape::Points {
        points: ends.to_vec(),
        mark: ViewportPointMark::Dot,
        size: 4.0,
    };
    let Some(ViewportGraphicShape::Points { points, .. }) = clipped(points, 1.0) else {
        panic!("expected points")
    };
    assert_eq!(points, [ends[0]]);
    let label = |at| ViewportGraphicShape::Label {
        at,
        text: "A".into(),
        size: 12.0,
        boxed: false,
    };
    assert!(clipped(label(ends[0]), 1.0).is_some());
    assert!(clipped(label(ends[1]), 1.0).is_none());
}
