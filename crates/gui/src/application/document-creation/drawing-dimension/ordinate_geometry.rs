// SPDX-License-Identifier: GPL-2.0-only
//! Geometry snapping, coordinate synthesis, and arrangement for drawing Ordinate Dimension.
use super::pick::{PickedDrawingEdge, PickedEdgeGeometry, classify_line};
use crate::GuiDrawingProjection;
use crate::declarative::view_models::drawing::{
    GuiDrawingOrdinateAxis as DrawingOrdinateAxis,
    GuiDrawingOrdinateDimension as DrawingOrdinateDimension,
    GuiDrawingOrdinateSetOptions as DrawingOrdinateSetOptions,
};

pub(crate) const MIN_ORDINATE_LABEL_SPACING_MM: f64 = 6.0;
const CORNER_SNAP_TOL_MM: f64 = 12.0;
pub(super) const COORD_DEDUP_TOL_MM: f64 = 0.05;

/// Persistent placement metadata while adding extra ordinate points after initial placement.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct OrdinatePlacementState {
    pub view_name: String,
    pub origin_name: String,
    pub origin_mm: [f64; 2],
    pub axis: DrawingOrdinateAxis,
    pub label_coord_mm: f64,
    pub placed_coords: Vec<f64>,
    pub ordinate_set_id: Option<String>,
    pub set_options: DrawingOrdinateSetOptions,
}

/// Snap a sheet click to the nearest projected straight-edge endpoint or midpoint in `view_name`.
pub(crate) fn snap_origin_corner_mm(
    click_mm: [f64; 2],
    projection: Option<&GuiDrawingProjection>,
    view_name: &str,
) -> [f64; 2] {
    let Some(proj) = projection else {
        return click_mm;
    };
    let mut best: Option<(f64, [f64; 2])> = None;
    for line in &proj.lines {
        if line.view_name.as_deref() != Some(view_name) {
            continue;
        }
        if let Some(PickedEdgeGeometry::Straight {
            start_mm, end_mm, ..
        }) = classify_line(line)
        {
            let mid_mm = [
                0.5 * (start_mm[0] + end_mm[0]),
                0.5 * (start_mm[1] + end_mm[1]),
            ];
            for pt in [start_mm, end_mm, mid_mm] {
                let d = (pt[0] - click_mm[0]).hypot(pt[1] - click_mm[1]);
                if d <= CORNER_SNAP_TOL_MM && best.is_none_or(|(bd, _)| d < bd) {
                    best = Some((d, pt));
                }
            }
        }
    }
    if let Some((_, pt)) = best {
        return pt;
    }
    if let Some(&[bmin, bmax]) = proj.view_bounds_mm.get(view_name) {
        let corners = [
            [bmin[0], bmin[1]],
            [bmin[0], bmax[1]],
            [bmax[0], bmin[1]],
            [bmax[0], bmax[1]],
        ];
        for pt in corners {
            let d = (pt[0] - click_mm[0]).hypot(pt[1] - click_mm[1]);
            if d <= CORNER_SNAP_TOL_MM && best.is_none_or(|(bd, _)| d < bd) {
                best = Some((d, pt));
            }
        }
    }
    best.map_or(click_mm, |(_, pt)| pt)
}

/// Synthesize ordinate dimensions from an origin, selected edges, and placement click in sheet mm.
pub(crate) fn compute_ordinate_dimensions(
    view_name: &str,
    origin_name: &str,
    origin_mm: [f64; 2],
    edges: &[PickedDrawingEdge],
    click_mm: [f64; 2],
    view_scale: f64,
) -> Option<(OrdinatePlacementState, Vec<DrawingOrdinateDimension>)> {
    if edges.is_empty() {
        return None;
    }
    let scale = if view_scale > 1e-6 { view_scale } else { 1.0 };
    let axis = choose_ordinate_axis(origin_mm, edges, click_mm);
    let label_coord_mm = match axis {
        DrawingOrdinateAxis::Vertical => click_mm[0],
        DrawingOrdinateAxis::Horizontal => click_mm[1],
    };
    let mut targets = collect_unique_targets(edges, axis);
    if targets.is_empty() {
        return None;
    }
    targets.sort_by(|a, b| primary_coord(*a, axis).total_cmp(&primary_coord(*b, axis)));
    let origin_coord = primary_coord(origin_mm, axis);
    let mut placed_coords = Vec::with_capacity(targets.len());
    let mut dims = Vec::with_capacity(targets.len());
    for (idx, target) in targets.into_iter().enumerate() {
        let coord = primary_coord(target, axis);
        placed_coords.push(coord);
        let value_mm = (coord - origin_coord).abs() / scale;
        let text_pos = match axis {
            DrawingOrdinateAxis::Vertical => [label_coord_mm, coord],
            DrawingOrdinateAxis::Horizontal => [coord, label_coord_mm],
        };
        dims.push(DrawingOrdinateDimension::new(
            format!("OrdPreview{}", idx + 1),
            view_name,
            origin_name,
            axis,
            target,
            text_pos,
            value_mm,
        ));
    }
    let dims = arrange_ordinate_dimensions(&dims);
    let state = OrdinatePlacementState {
        view_name: view_name.to_owned(),
        origin_name: origin_name.to_owned(),
        origin_mm,
        axis,
        label_coord_mm,
        placed_coords,
        ordinate_set_id: None,
        set_options: DrawingOrdinateSetOptions::default(),
    };
    Some((state, dims))
}

/// Synthesize one additional ordinate dimension for an extra edge picked after initial placement.
pub(crate) fn build_additional_ordinate_dimension(
    placement: &OrdinatePlacementState,
    edge: &PickedDrawingEdge,
    name: String,
    view_scale: f64,
) -> Option<DrawingOrdinateDimension> {
    let scale = if view_scale > 1e-6 { view_scale } else { 1.0 };
    let candidates = edge_targets(edge, placement.axis);
    let target = candidates.into_iter().find(|pt| {
        let c = primary_coord(*pt, placement.axis);
        !placement
            .placed_coords
            .iter()
            .any(|existing| (existing - c).abs() < COORD_DEDUP_TOL_MM)
    })?;
    let coord = primary_coord(target, placement.axis);
    let origin_coord = primary_coord(placement.origin_mm, placement.axis);
    let signed_delta = (coord - origin_coord) / scale;
    let value_mm = signed_delta.abs();
    let text_pos = match placement.axis {
        DrawingOrdinateAxis::Vertical => [placement.label_coord_mm, coord],
        DrawingOrdinateAxis::Horizontal => [coord, placement.label_coord_mm],
    };
    let mut dim = DrawingOrdinateDimension::new(
        name,
        &placement.view_name,
        &placement.origin_name,
        placement.axis,
        target,
        text_pos,
        value_mm,
    );
    dim.ordinate_set_id = placement.ordinate_set_id.clone();
    dim.set_options = placement.set_options;
    if placement.ordinate_set_id.is_some() {
        dim.signed_delta_mm = Some(signed_delta);
    }
    Some(dim)
}

/// Arrange ordinate labels along their axis so adjacent labels keep readable spacing.
pub(crate) fn arrange_ordinate_dimensions(
    dims: &[DrawingOrdinateDimension],
) -> Vec<DrawingOrdinateDimension> {
    let mut out = dims.to_vec();
    if out.len() < 2 {
        return out;
    }
    let axis = out[0].axis;
    let mut order: Vec<usize> = (0..out.len()).collect();
    order.sort_by(|&a, &b| {
        primary_coord(out[a].target_mm, axis).total_cmp(&primary_coord(out[b].target_mm, axis))
    });
    let mut prev_pos: Option<f64> = None;
    for idx in order {
        let target_c = primary_coord(out[idx].target_mm, axis);
        let placed = match prev_pos {
            Some(prev) if target_c < prev + MIN_ORDINATE_LABEL_SPACING_MM => {
                prev + MIN_ORDINATE_LABEL_SPACING_MM
            }
            _ => target_c,
        };
        match axis {
            DrawingOrdinateAxis::Vertical => out[idx].text_position_mm[1] = placed,
            DrawingOrdinateAxis::Horizontal => out[idx].text_position_mm[0] = placed,
        }
        prev_pos = Some(placed);
    }
    out
}

pub(super) fn choose_ordinate_axis(
    origin_mm: [f64; 2],
    edges: &[PickedDrawingEdge],
    click_mm: [f64; 2],
) -> DrawingOrdinateAxis {
    let (mut min_x, mut max_x) = (origin_mm[0], origin_mm[0]);
    let (mut min_y, mut max_y) = (origin_mm[1], origin_mm[1]);
    for edge in edges {
        for &[x, y] in &edge.points_mm {
            min_x = min_x.min(x);
            max_x = max_x.max(x);
            min_y = min_y.min(y);
            max_y = max_y.max(y);
        }
    }
    if click_mm[0] > max_x + 1.0 || click_mm[0] < min_x - 1.0 {
        DrawingOrdinateAxis::Vertical
    } else if click_mm[1] > max_y + 1.0 || click_mm[1] < min_y - 1.0 {
        DrawingOrdinateAxis::Horizontal
    } else {
        DrawingOrdinateAxis::Vertical
    }
}

pub(super) fn collect_unique_targets(
    edges: &[PickedDrawingEdge],
    axis: DrawingOrdinateAxis,
) -> Vec<[f64; 2]> {
    let mut unique: Vec<[f64; 2]> = Vec::new();
    for edge in edges {
        for pt in edge_targets(edge, axis) {
            let c = primary_coord(pt, axis);
            if !unique
                .iter()
                .any(|existing| (primary_coord(*existing, axis) - c).abs() < COORD_DEDUP_TOL_MM)
            {
                unique.push(pt);
            }
        }
    }
    unique
}

pub(super) fn edge_targets(edge: &PickedDrawingEdge, axis: DrawingOrdinateAxis) -> Vec<[f64; 2]> {
    match edge.geometry {
        PickedEdgeGeometry::Circular {
            center_mm,
            radius_mm,
            ..
        } => match axis {
            DrawingOrdinateAxis::Vertical => vec![
                [center_mm[0], center_mm[1] - radius_mm],
                center_mm,
                [center_mm[0], center_mm[1] + radius_mm],
            ],
            DrawingOrdinateAxis::Horizontal => vec![
                [center_mm[0] - radius_mm, center_mm[1]],
                center_mm,
                [center_mm[0] + radius_mm, center_mm[1]],
            ],
        },
        PickedEdgeGeometry::Straight {
            start_mm, end_mm, ..
        } => vec![start_mm, end_mm],
    }
}

pub(super) fn primary_coord(pt: [f64; 2], axis: DrawingOrdinateAxis) -> f64 {
    match axis {
        DrawingOrdinateAxis::Vertical => pt[1],
        DrawingOrdinateAxis::Horizontal => pt[0],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn circular_edge_synthesizes_three_vertical_ordinates() {
        let circle = PickedDrawingEdge {
            view_name: "VIEW1".into(),
            line_index: 4,
            points_mm: vec![[140.0, 130.0], [160.0, 150.0]],
            geometry: PickedEdgeGeometry::Circular {
                center_mm: [150.0, 140.0],
                radius_mm: 10.0,
                mid_point_mm: [160.0, 140.0],
                full_circle: true,
            },
        };
        let (placement, dims) = compute_ordinate_dimensions(
            "VIEW1",
            "OrdOrigin1",
            [110.0, 120.0],
            &[circle],
            [185.0, 140.0],
            1.0,
        )
        .expect("three ordinate dimensions");
        assert_eq!(placement.axis, DrawingOrdinateAxis::Vertical);
        assert_eq!(dims.len(), 3);
        let values: Vec<f64> = dims.iter().map(|d| d.model_value_mm).collect();
        assert_eq!(values, vec![10.0, 20.0, 30.0]);
        assert!(
            dims.iter()
                .all(|d| (d.text_position_mm[0] - 185.0).abs() < 1e-6)
        );
    }

    #[test]
    fn arrange_separates_overlapping_labels() {
        let a = DrawingOrdinateDimension::new(
            "Ord1",
            "VIEW1",
            "OrdOrigin1",
            DrawingOrdinateAxis::Vertical,
            [120.0, 100.0],
            [180.0, 100.0],
            0.0,
        );
        let b = DrawingOrdinateDimension::new(
            "Ord2",
            "VIEW1",
            "OrdOrigin1",
            DrawingOrdinateAxis::Vertical,
            [120.0, 102.0],
            [180.0, 102.0],
            2.0,
        );
        let arranged = arrange_ordinate_dimensions(&[a, b]);
        assert!(
            arranged[1].text_position_mm[1] - arranged[0].text_position_mm[1]
                >= MIN_ORDINATE_LABEL_SPACING_MM - 1e-6
        );
    }
}
