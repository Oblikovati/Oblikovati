// SPDX-License-Identifier: GPL-2.0-only
//! Geometry synthesis for drawing Baseline Dimension sets and added baseline members.
use super::pick::{PickedDrawingEdge, PickedEdgeGeometry};
use oblikovati_model::drawing::{DrawingDimensionDefinition, DrawingDimensionKind};

/// Default sheet-space horizontal offset between stepped vertical baseline dimensions (mm).
pub(crate) const BASELINE_STEP_MM: f64 = 12.0;

/// Persistent placement anchor for an active Baseline Dimension command after initial placement.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct BaselinePlacementState {
    pub view_name: String,
    pub view_scale: f64,
    pub kind: DrawingDimensionKind,
    pub baseline_anchor_mm: [f64; 2],
    pub placement_coord_mm: f64,
    pub direction: f64,
    pub spacing_mm: f64,
    pub placed_count: usize,
    pub baseline_set_id: Option<String>,
}

/// Compute initial vertical or horizontal baseline dimensions from selected edges and a sheet placement point.
pub(crate) fn compute_baseline_dimensions(
    edges: &[PickedDrawingEdge],
    click_mm: [f64; 2],
    view_scale: f64,
    spacing_mm: f64,
) -> Option<(BaselinePlacementState, Vec<DrawingDimensionDefinition>)> {
    let first = edges.first()?;
    let scale = if view_scale > 1e-6 { view_scale } else { 1.0 };
    let baseline_anchor_mm = datum_anchor_for_edge(first);

    let (mut min_x, mut max_x) = (f64::INFINITY, f64::NEG_INFINITY);
    let (mut min_y, mut max_y) = (f64::INFINITY, f64::NEG_INFINITY);
    for edge in edges {
        for &[x, y] in &edge.points_mm {
            min_x = min_x.min(x);
            max_x = max_x.max(x);
            min_y = min_y.min(y);
            max_y = max_y.max(y);
        }
    }

    let horizontal = (click_mm[1] < min_y - 2.0 || click_mm[1] > max_y + 2.0)
        && click_mm[0] >= min_x - 10.0
        && click_mm[0] <= max_x + 10.0;

    if horizontal {
        let x_base = baseline_anchor_mm[0];
        let direction = if click_mm[1] >= max_y { 1.0 } else { -1.0 };
        let mut targets = collect_horizontal_targets(edges, x_base);
        if targets.is_empty() {
            return None;
        }
        targets.sort_by(|a, b| a.1.total_cmp(&b.1));
        let dims: Vec<DrawingDimensionDefinition> = targets
            .into_iter()
            .enumerate()
            .map(|(idx, (target_pt, delta_x))| {
                let y_pos = click_mm[1] + direction * spacing_mm * idx as f64;
                let text_pos = [0.5 * (x_base + target_pt[0]), y_pos];
                DrawingDimensionDefinition::new(
                    format!("BaselinePreview{}", idx + 1),
                    &first.view_name,
                    DrawingDimensionKind::LinearHorizontal,
                    baseline_anchor_mm,
                    target_pt,
                    text_pos,
                    delta_x / scale,
                )
            })
            .collect();
        let state = BaselinePlacementState {
            view_name: first.view_name.clone(),
            view_scale: scale,
            kind: DrawingDimensionKind::LinearHorizontal,
            baseline_anchor_mm,
            placement_coord_mm: click_mm[1],
            direction,
            spacing_mm,
            placed_count: dims.len(),
            baseline_set_id: None,
        };
        return Some((state, dims));
    }

    let y_base = baseline_anchor_mm[1];
    let direction = if click_mm[0] >= max_x - 1.0 {
        1.0
    } else {
        -1.0
    };

    let mut targets = collect_vertical_targets(edges, y_base);
    if targets.is_empty() {
        return None;
    }
    targets.sort_by(|a, b| a.1.total_cmp(&b.1));

    let dims: Vec<DrawingDimensionDefinition> = targets
        .into_iter()
        .enumerate()
        .map(|(idx, (target_pt, delta_y))| {
            let x_pos = click_mm[0] + direction * spacing_mm * idx as f64;
            let text_pos = [x_pos, 0.5 * (y_base + target_pt[1])];
            DrawingDimensionDefinition::new(
                format!("BaselinePreview{}", idx + 1),
                &first.view_name,
                DrawingDimensionKind::LinearVertical,
                baseline_anchor_mm,
                target_pt,
                text_pos,
                delta_y / scale,
            )
        })
        .collect();

    let state = BaselinePlacementState {
        view_name: first.view_name.clone(),
        view_scale: scale,
        kind: DrawingDimensionKind::LinearVertical,
        baseline_anchor_mm,
        placement_coord_mm: click_mm[0],
        direction,
        spacing_mm,
        placed_count: dims.len(),
        baseline_set_id: None,
    };
    Some((state, dims))
}

/// Build one additional baseline dimension for an edge picked after initial placement.
pub(crate) fn build_additional_baseline_dimension(
    placement: &BaselinePlacementState,
    edge: &PickedDrawingEdge,
    name: String,
) -> Option<DrawingDimensionDefinition> {
    let scale = if placement.view_scale > 1e-6 {
        placement.view_scale
    } else {
        1.0
    };
    let mut dim = if placement.kind == DrawingDimensionKind::LinearHorizontal {
        let x_base = placement.baseline_anchor_mm[0];
        let target_pt = primary_horizontal_target(edge, x_base)?;
        let delta_x = (target_pt[0] - x_base).abs();
        if delta_x <= 1e-2 {
            return None;
        }
        let y_pos = placement.placement_coord_mm
            + placement.direction * placement.spacing_mm * placement.placed_count as f64;
        let text_pos = [0.5 * (x_base + target_pt[0]), y_pos];
        DrawingDimensionDefinition::new(
            name,
            &placement.view_name,
            DrawingDimensionKind::LinearHorizontal,
            placement.baseline_anchor_mm,
            target_pt,
            text_pos,
            delta_x / scale,
        )
    } else {
        let y_base = placement.baseline_anchor_mm[1];
        let target_pt = primary_vertical_target(edge, y_base)?;
        let delta_y = (target_pt[1] - y_base).abs();
        if delta_y <= 1e-2 {
            return None;
        }
        let x_pos = placement.placement_coord_mm
            + placement.direction * placement.spacing_mm * placement.placed_count as f64;
        let text_pos = [x_pos, 0.5 * (y_base + target_pt[1])];
        DrawingDimensionDefinition::new(
            name,
            &placement.view_name,
            DrawingDimensionKind::LinearVertical,
            placement.baseline_anchor_mm,
            target_pt,
            text_pos,
            delta_y / scale,
        )
    };
    dim.baseline_set_id = placement.baseline_set_id.clone();
    Some(dim)
}

fn datum_anchor_for_edge(edge: &PickedDrawingEdge) -> [f64; 2] {
    match edge.geometry {
        PickedEdgeGeometry::Straight {
            start_mm, end_mm, ..
        } => {
            if start_mm[1] <= end_mm[1] {
                start_mm
            } else {
                end_mm
            }
        }
        PickedEdgeGeometry::Circular {
            center_mm,
            radius_mm,
            ..
        } => [center_mm[0], center_mm[1] - radius_mm],
    }
}

fn collect_horizontal_targets(edges: &[PickedDrawingEdge], x_base: f64) -> Vec<([f64; 2], f64)> {
    let mut targets = Vec::new();
    for edge in edges {
        if let Some(pt) = primary_horizontal_target(edge, x_base) {
            let delta = (pt[0] - x_base).abs();
            if delta > 1e-2 {
                targets.push((pt, delta));
            }
        }
    }
    targets
}

pub(crate) fn primary_horizontal_target(edge: &PickedDrawingEdge, x_base: f64) -> Option<[f64; 2]> {
    match edge.geometry {
        PickedEdgeGeometry::Straight {
            start_mm, end_mm, ..
        } => {
            let d_start = (start_mm[0] - x_base).abs();
            let d_end = (end_mm[0] - x_base).abs();
            if d_start >= d_end && d_start > 1e-2 {
                Some(start_mm)
            } else if d_end > 1e-2 {
                Some(end_mm)
            } else {
                None
            }
        }
        PickedEdgeGeometry::Circular {
            center_mm,
            radius_mm,
            ..
        } => {
            if (center_mm[0] - x_base).abs() > 1e-2 {
                Some(center_mm)
            } else {
                Some([center_mm[0] + radius_mm, center_mm[1]])
            }
        }
    }
}

fn collect_vertical_targets(edges: &[PickedDrawingEdge], y_base: f64) -> Vec<([f64; 2], f64)> {
    let mut targets = Vec::new();
    for edge in edges {
        if let Some(pt) = primary_vertical_target(edge, y_base) {
            let delta = (pt[1] - y_base).abs();
            if delta > 1e-2 {
                targets.push((pt, delta));
            }
        }
    }
    targets
}

pub(crate) fn primary_vertical_target(edge: &PickedDrawingEdge, y_base: f64) -> Option<[f64; 2]> {
    match edge.geometry {
        PickedEdgeGeometry::Straight {
            start_mm, end_mm, ..
        } => {
            let d_start = (start_mm[1] - y_base).abs();
            let d_end = (end_mm[1] - y_base).abs();
            if d_start >= d_end && d_start > 1e-2 {
                Some(start_mm)
            } else if d_end > 1e-2 {
                Some(end_mm)
            } else {
                None
            }
        }
        PickedEdgeGeometry::Circular {
            center_mm,
            radius_mm,
            ..
        } => {
            if (center_mm[1] - y_base).abs() > 1e-2 {
                Some(center_mm)
            } else {
                Some([center_mm[0], center_mm[1] + radius_mm])
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::pick::StraightEdgeOrientation;
    use super::*;

    fn sample_vertical_edge() -> PickedDrawingEdge {
        PickedDrawingEdge {
            view_name: "View1".into(),
            line_index: 0,
            points_mm: vec![[80.0, 100.0], [80.0, 130.0]],
            geometry: PickedEdgeGeometry::Straight {
                start_mm: [80.0, 100.0],
                end_mm: [80.0, 130.0],
                orientation: StraightEdgeOrientation::Vertical,
            },
        }
    }

    fn sample_circle(line_index: usize, cx: f64, cy: f64, r: f64) -> PickedDrawingEdge {
        PickedDrawingEdge {
            view_name: "View1".into(),
            line_index,
            points_mm: vec![[cx + r, cy], [cx, cy + r], [cx - r, cy], [cx, cy - r]],
            geometry: PickedEdgeGeometry::Circular {
                center_mm: [cx, cy],
                radius_mm: r,
                mid_point_mm: [cx + r, cy],
                full_circle: true,
            },
        }
    }

    #[test]
    fn vertical_and_circle_edges_produce_stepped_baseline_dimensions() {
        let edges = vec![sample_vertical_edge(), sample_circle(1, 90.0, 115.0, 5.0)];
        let (state, dims) =
            compute_baseline_dimensions(&edges, [140.0, 115.0], 1.0, BASELINE_STEP_MM)
                .expect("baseline dims");
        assert_eq!(dims.len(), 2);
        assert_eq!(state.placed_count, 2);
        assert!((dims[0].model_value_mm - 15.0).abs() < 1e-6);
        assert!((dims[1].model_value_mm - 30.0).abs() < 1e-6);
        assert!((dims[0].text_position_mm[0] - 140.0).abs() < 1e-6);
        assert!((dims[1].text_position_mm[0] - 152.0).abs() < 1e-6);
    }

    #[test]
    fn adding_second_circle_creates_next_stepped_dimension_even_at_same_y() {
        let edges = vec![sample_vertical_edge(), sample_circle(1, 90.0, 115.0, 5.0)];
        let (state, _) = compute_baseline_dimensions(&edges, [140.0, 115.0], 1.0, BASELINE_STEP_MM)
            .expect("baseline dims");
        let right_circle = sample_circle(2, 110.0, 115.0, 5.0);
        let added = build_additional_baseline_dimension(&state, &right_circle, "D3".into())
            .expect("additional dim");
        assert_eq!(added.kind, DrawingDimensionKind::LinearVertical);
        assert!((added.model_value_mm - 15.0).abs() < 1e-6);
        assert!((added.text_position_mm[0] - 164.0).abs() < 1e-6);
    }

    #[test]
    fn horizontal_baseline_below_view_produces_14_and_28() {
        let left = sample_vertical_edge();
        let right = PickedDrawingEdge {
            view_name: "View1".into(),
            line_index: 1,
            points_mm: vec![[108.0, 100.0], [108.0, 130.0]],
            geometry: PickedEdgeGeometry::Straight {
                start_mm: [108.0, 100.0],
                end_mm: [108.0, 130.0],
                orientation: StraightEdgeOrientation::Vertical,
            },
        };
        let circle = sample_circle(2, 94.0, 115.0, 5.0);
        let (state, dims) = compute_baseline_dimensions(
            &[left, right, circle],
            [94.0, 80.0],
            1.0,
            BASELINE_STEP_MM,
        )
        .expect("horizontal baseline dims");
        assert_eq!(state.kind, DrawingDimensionKind::LinearHorizontal);
        assert_eq!(dims.len(), 2);
        assert!((dims[0].model_value_mm - 14.0).abs() < 1e-6);
        assert!((dims[1].model_value_mm - 28.0).abs() < 1e-6);
        assert!((dims[0].text_position_mm[1] - 80.0).abs() < 1e-6);
        assert!((dims[1].text_position_mm[1] - 68.0).abs() < 1e-6);
    }
}
