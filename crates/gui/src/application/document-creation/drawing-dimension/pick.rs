// SPDX-License-Identifier: GPL-2.0-only
//! Edge classification, sheet hit testing, and geometry synthesis for drawing General Dimension.
use super::super::drawing_lines::screen_point;
use crate::declarative::view_models::drawing::{
    GuiDrawingDimensionDefinition as DrawingDimensionDefinition,
    GuiDrawingDimensionKind as DrawingDimensionKind, GuiDrawingDocument as DrawingDocument,
};
use crate::{GuiDrawingLine, GuiDrawingProjection};

/// Orientation of a projected straight edge on the drawing sheet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum StraightEdgeOrientation {
    Horizontal,
    Vertical,
    Slanted,
}

/// Classified geometry of one projected drawing edge.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum PickedEdgeGeometry {
    Straight {
        start_mm: [f64; 2],
        end_mm: [f64; 2],
        orientation: StraightEdgeOrientation,
    },
    Circular {
        center_mm: [f64; 2],
        radius_mm: f64,
        mid_point_mm: [f64; 2],
        full_circle: bool,
    },
}

/// One projected edge picked on the drawing sheet.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct PickedDrawingEdge {
    pub view_name: String,
    pub line_index: usize,
    pub points_mm: Vec<[f64; 2]>,
    pub geometry: PickedEdgeGeometry,
}

/// Explicit dimension type override chosen from the right-click Dimension Type submenu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DimensionTypeChoice {
    Parallel,
    Horizontal,
    Vertical,
    Aligned,
}

/// Classify a visible projected drawing polyline into a straight edge or circular edge/arc.
pub(crate) fn classify_line(line: &GuiDrawingLine) -> Option<PickedEdgeGeometry> {
    if line.hidden || line.preview || line.points.len() < 2 {
        return None;
    }
    let pts = &line.points;
    let first = *pts.first()?;
    let last = *pts.last()?;
    let chord = (last[0] - first[0]).hypot(last[1] - first[1]);
    if pts.len() >= 6
        && chord < 1e-2
        && let Some((center_mm, radius_mm, opp)) = fit_closed_circle(pts, first)
    {
        return Some(PickedEdgeGeometry::Circular {
            center_mm,
            radius_mm,
            mid_point_mm: opp,
            full_circle: true,
        });
    }
    if pts.len() >= 3 && max_chord_deviation(pts, first, last) > 1e-2 * chord.max(1.0) {
        let mid = pts[pts.len() / 2];
        if let Some((center_mm, radius_mm)) = circumcircle(first, mid, last)
            && radius_mm > 1e-3
            && radius_mm < 1e5
            && points_fit_circle(pts, center_mm, radius_mm)
        {
            return Some(PickedEdgeGeometry::Circular {
                center_mm,
                radius_mm,
                mid_point_mm: mid,
                full_circle: false,
            });
        }
    }
    if chord < 1e-3 {
        return None;
    }
    let orientation = straight_orientation(first, last);
    Some(PickedEdgeGeometry::Straight {
        start_mm: first,
        end_mm: last,
        orientation,
    })
}

fn straight_orientation(a: [f64; 2], b: [f64; 2]) -> StraightEdgeOrientation {
    let dx = (b[0] - a[0]).abs();
    let dy = (b[1] - a[1]).abs();
    let len = dx.hypot(dy).max(1.0);
    if dy <= 1e-2 * len {
        StraightEdgeOrientation::Horizontal
    } else if dx <= 1e-2 * len {
        StraightEdgeOrientation::Vertical
    } else {
        StraightEdgeOrientation::Slanted
    }
}

fn fit_closed_circle(pts: &[[f64; 2]], first: [f64; 2]) -> Option<([f64; 2], f64, [f64; 2])> {
    let mut opp = first;
    let mut best_d = 0.0f64;
    for &p in pts {
        let d = (p[0] - first[0]).hypot(p[1] - first[1]);
        if d > best_d {
            best_d = d;
            opp = p;
        }
    }
    if best_d < 1e-2 {
        return None;
    }
    let center = [0.5 * (first[0] + opp[0]), 0.5 * (first[1] + opp[1])];
    let radius = 0.5 * best_d;
    points_fit_circle(pts, center, radius).then_some((center, radius, opp))
}

fn max_chord_deviation(pts: &[[f64; 2]], a: [f64; 2], b: [f64; 2]) -> f64 {
    let dx = b[0] - a[0];
    let dy = b[1] - a[1];
    let len = dx.hypot(dy);
    if len < 1e-9 {
        return pts
            .iter()
            .map(|p| (p[0] - a[0]).hypot(p[1] - a[1]))
            .fold(0.0, f64::max);
    }
    pts.iter()
        .map(|p| ((p[0] - a[0]) * dy - (p[1] - a[1]) * dx).abs() / len)
        .fold(0.0, f64::max)
}

fn circumcircle(a: [f64; 2], b: [f64; 2], c: [f64; 2]) -> Option<([f64; 2], f64)> {
    let d = 2.0 * (a[0] * (b[1] - c[1]) + b[0] * (c[1] - a[1]) + c[0] * (a[1] - b[1]));
    if d.abs() < 1e-9 {
        return None;
    }
    let a2 = a[0] * a[0] + a[1] * a[1];
    let b2 = b[0] * b[0] + b[1] * b[1];
    let c2 = c[0] * c[0] + c[1] * c[1];
    let ux = (a2 * (b[1] - c[1]) + b2 * (c[1] - a[1]) + c2 * (a[1] - b[1])) / d;
    let uy = (a2 * (c[0] - b[0]) + b2 * (a[0] - c[0]) + c2 * (b[0] - a[0])) / d;
    let r = (a[0] - ux).hypot(a[1] - uy);
    (ux.is_finite() && uy.is_finite() && r.is_finite()).then_some(([ux, uy], r))
}

fn points_fit_circle(pts: &[[f64; 2]], center: [f64; 2], radius: f64) -> bool {
    let tol = (0.05 * radius).max(0.05);
    pts.iter()
        .all(|p| ((p[0] - center[0]).hypot(p[1] - center[1]) - radius).abs() <= tol)
}

/// Hit-test visible projected edges in the drawing sheet.
pub(crate) fn hit_test_drawing_edge(
    pointer: [f32; 2],
    projection: &GuiDrawingProjection,
    minimum: [f32; 2],
    maximum: [f32; 2],
    dimensions: [f64; 2],
    view_filter: Option<&str>,
) -> Option<PickedDrawingEdge> {
    let mut best: Option<(f32, PickedDrawingEdge)> = None;
    for (idx, line) in projection.lines.iter().enumerate() {
        let Some(view_name) = line.view_name.as_deref() else {
            continue;
        };
        if view_filter.is_some_and(|v| v != view_name) {
            continue;
        }
        let Some(geometry) = classify_line(line) else {
            continue;
        };
        let mut min_dist = f32::INFINITY;
        for pair in line.points.windows(2) {
            let a = screen_point(pair[0], minimum, maximum, dimensions);
            let b = screen_point(pair[1], minimum, maximum, dimensions);
            min_dist = min_dist.min(point_to_segment_dist(pointer, a, b));
        }
        if min_dist <= 22.0 && best.as_ref().is_none_or(|(d, _)| min_dist < *d) {
            best = Some((
                min_dist,
                PickedDrawingEdge {
                    view_name: view_name.to_owned(),
                    line_index: idx,
                    points_mm: line.points.clone(),
                    geometry,
                },
            ));
        }
    }
    best.map(|(_, edge)| edge)
}

/// Hit-test placed general dimensions on the active drawing sheet.
pub(crate) fn hit_test_placed_dimension(
    pointer: [f32; 2],
    drawing: &DrawingDocument,
    minimum: [f32; 2],
    maximum: [f32; 2],
    dimensions: [f64; 2],
) -> Option<String> {
    let active = drawing.active_sheet();
    let mut best: Option<(f32, String)> = None;
    for dim in drawing.dimensions_on_sheet(active) {
        let text_px = screen_point(dim.text_position_mm, minimum, maximum, dimensions);
        let d_text = (pointer[0] - text_px[0]).hypot(pointer[1] - text_px[1]);
        let a_px = screen_point(dim.anchor_start_mm, minimum, maximum, dimensions);
        let b_px = screen_point(dim.anchor_end_mm, minimum, maximum, dimensions);
        let d_line = match dim.kind {
            DrawingDimensionKind::Radius => point_to_segment_dist(pointer, b_px, text_px),
            DrawingDimensionKind::LinearHorizontal => {
                point_to_segment_dist(pointer, [a_px[0], text_px[1]], [b_px[0], text_px[1]])
            }
            DrawingDimensionKind::LinearVertical => {
                point_to_segment_dist(pointer, [text_px[0], a_px[1]], [text_px[0], b_px[1]])
            }
            DrawingDimensionKind::LinearAligned | DrawingDimensionKind::LinearRotated => {
                point_to_segment_dist(pointer, a_px, b_px).min(d_text)
            }
        };
        let dist = d_text.min(d_line);
        if dist <= 28.0 && best.as_ref().is_none_or(|(d, _)| dist < *d) {
            best = Some((dist, dim.name.clone()));
        }
    }
    best.map(|(_, name)| name)
}

/// Synthesize a drawing dimension from 1 or 2 picked edges and a placement click in sheet mm.
pub(crate) fn build_dimension_from_edges(
    name: String,
    edges: &[PickedDrawingEdge],
    forced_type: Option<DimensionTypeChoice>,
    click_mm: [f64; 2],
    view_scale: f64,
    arrowheads_inside: bool,
) -> Option<DrawingDimensionDefinition> {
    let scale = if view_scale > 1e-6 { view_scale } else { 1.0 };
    let first = edges.first()?;
    if edges.len() == 1 {
        let mut dim = match first.geometry {
            PickedEdgeGeometry::Circular {
                center_mm,
                radius_mm,
                mid_point_mm,
                ..
            } => DrawingDimensionDefinition::new(
                name,
                &first.view_name,
                DrawingDimensionKind::Radius,
                center_mm,
                mid_point_mm,
                click_mm,
                radius_mm / scale,
            ),
            PickedEdgeGeometry::Straight {
                start_mm,
                end_mm,
                orientation,
            } => {
                let kind = match orientation {
                    StraightEdgeOrientation::Horizontal => DrawingDimensionKind::LinearHorizontal,
                    StraightEdgeOrientation::Vertical => DrawingDimensionKind::LinearVertical,
                    StraightEdgeOrientation::Slanted => DrawingDimensionKind::LinearAligned,
                };
                let len = (end_mm[0] - start_mm[0]).hypot(end_mm[1] - start_mm[1]);
                DrawingDimensionDefinition::new(
                    name,
                    &first.view_name,
                    kind,
                    start_mm,
                    end_mm,
                    click_mm,
                    len / scale,
                )
            }
        };
        dim.first_arrowhead_inside = arrowheads_inside;
        dim.second_arrowhead_inside = arrowheads_inside;
        return Some(dim);
    }
    let second = edges.get(1)?;
    let (mut min_x, mut max_x) = (f64::INFINITY, f64::NEG_INFINITY);
    let (mut min_y, mut max_y) = (f64::INFINITY, f64::NEG_INFINITY);
    for edge in [first, second] {
        for &[x, y] in &edge.points_mm {
            min_x = min_x.min(x);
            max_x = max_x.max(x);
            min_y = min_y.min(y);
            max_y = max_y.max(y);
        }
    }
    let span_x = (max_x - min_x).max(0.0);
    let span_y = (max_y - min_y).max(0.0);
    let horizontal = match forced_type {
        Some(DimensionTypeChoice::Horizontal) => true,
        Some(DimensionTypeChoice::Vertical) => false,
        _ => !(click_mm[0] > max_x + 1.0 || click_mm[0] < min_x - 1.0),
    };
    let mut dim = if horizontal {
        let y_ref = if click_mm[1] >= 0.5 * (min_y + max_y) {
            max_y
        } else {
            min_y
        };
        DrawingDimensionDefinition::new(
            name,
            &first.view_name,
            DrawingDimensionKind::LinearHorizontal,
            [min_x, y_ref],
            [max_x, y_ref],
            click_mm,
            span_x / scale,
        )
    } else {
        let x_ref = if click_mm[0] >= 0.5 * (min_x + max_x) {
            max_x
        } else {
            min_x
        };
        DrawingDimensionDefinition::new(
            name,
            &first.view_name,
            DrawingDimensionKind::LinearVertical,
            [x_ref, min_y],
            [x_ref, max_y],
            click_mm,
            span_y / scale,
        )
    };
    dim.first_arrowhead_inside = arrowheads_inside;
    dim.second_arrowhead_inside = arrowheads_inside;
    Some(dim)
}

fn point_to_segment_dist(p: [f32; 2], a: [f32; 2], b: [f32; 2]) -> f32 {
    let dx = b[0] - a[0];
    let dy = b[1] - a[1];
    let len_sq = dx * dx + dy * dy;
    if len_sq <= 1e-6 {
        return (p[0] - a[0]).hypot(p[1] - a[1]);
    }
    let t = (((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / len_sq).clamp(0.0, 1.0);
    (p[0] - (a[0] + t * dx)).hypot(p[1] - (a[1] + t * dy))
}
