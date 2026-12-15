// SPDX-License-Identifier: GPL-2.0-only
//! Set-level operations for placed drawing Baseline Dimension Sets (Make Origin, Add Member, Arrange).
use super::baseline_geometry::{
    BASELINE_STEP_MM, BaselinePlacementState, build_additional_baseline_dimension,
};
use super::pick::PickedDrawingEdge;
use crate::declarative::view_models::drawing::{
    GuiDrawingDimensionDefinition as DrawingDimensionDefinition,
    GuiDrawingDimensionKind as DrawingDimensionKind,
};

/// Recalculate a baseline dimension set when `origin_member_name` becomes the new baseline origin.
/// Preserves per-member annotations such as Reference tolerance, precision, and text templates.
pub(crate) fn make_origin_in_set(
    members: &[DrawingDimensionDefinition],
    origin_member_name: &str,
    view_scale: f64,
) -> Vec<DrawingDimensionDefinition> {
    let Some(origin_dim) = members.iter().find(|d| d.name == origin_member_name) else {
        return Vec::new();
    };
    let scale = if view_scale > 1e-6 { view_scale } else { 1.0 };
    let old_origin = origin_dim.anchor_start_mm;
    let new_origin = origin_dim.anchor_end_mm;
    let is_horizontal = origin_dim.kind == DrawingDimensionKind::LinearHorizontal;

    let mut updated: Vec<DrawingDimensionDefinition> = members
        .iter()
        .map(|dim| {
            let mut next = dim.clone();
            next.anchor_start_mm = new_origin;
            if dim.name == origin_member_name {
                next.anchor_end_mm = old_origin;
            }
            let delta = if is_horizontal {
                (next.anchor_end_mm[0] - new_origin[0]).abs()
            } else {
                (next.anchor_end_mm[1] - new_origin[1]).abs()
            };
            next.model_value_mm = delta / scale;
            next
        })
        .collect();

    arrange_baseline_set_in_place(&mut updated);
    updated
}

/// Re-step a baseline dimension set cleanly along its placement axis.
pub(crate) fn arrange_baseline_set(
    members: &[DrawingDimensionDefinition],
) -> Vec<DrawingDimensionDefinition> {
    let mut updated = members.to_vec();
    arrange_baseline_set_in_place(&mut updated);
    updated
}

fn arrange_baseline_set_in_place(members: &mut [DrawingDimensionDefinition]) {
    let Some(first) = members.first() else {
        return;
    };
    let is_horizontal = first.kind == DrawingDimensionKind::LinearHorizontal;
    let (base_coord, direction) = infer_placement_axis(members, is_horizontal);

    let mut order: Vec<(usize, f64)> = members
        .iter()
        .enumerate()
        .map(|(i, d)| (i, d.model_value_mm))
        .collect();
    order.sort_by(|a, b| a.1.total_cmp(&b.1));

    for (step_idx, (member_idx, _)) in order.into_iter().enumerate() {
        let dim = &mut members[member_idx];
        let coord = base_coord + direction * BASELINE_STEP_MM * step_idx as f64;
        if is_horizontal {
            dim.text_position_mm = [0.5 * (dim.anchor_start_mm[0] + dim.anchor_end_mm[0]), coord];
        } else {
            dim.text_position_mm = [coord, 0.5 * (dim.anchor_start_mm[1] + dim.anchor_end_mm[1])];
        }
    }
}

/// Build a new member for an existing placed baseline dimension set from a picked edge or click point.
pub(crate) fn build_member_for_placed_set(
    members: &[DrawingDimensionDefinition],
    edge: Option<&PickedDrawingEdge>,
    click_mm: [f64; 2],
    view_scale: f64,
    name: String,
) -> Option<DrawingDimensionDefinition> {
    let first = members.first()?;
    let set_id = first.baseline_set_id.clone()?;
    let is_horizontal = first.kind == DrawingDimensionKind::LinearHorizontal;
    let (base_coord, direction) = infer_placement_axis(members, is_horizontal);
    let placement = BaselinePlacementState {
        view_name: first.view_name.clone(),
        view_scale: if view_scale > 1e-6 { view_scale } else { 1.0 },
        kind: first.kind,
        baseline_anchor_mm: first.anchor_start_mm,
        placement_coord_mm: base_coord,
        direction,
        spacing_mm: BASELINE_STEP_MM,
        placed_count: members.len(),
        baseline_set_id: Some(set_id.clone()),
    };

    if let Some(picked) = edge
        && let Some(dim) = build_additional_baseline_dimension(&placement, picked, name.clone())
    {
        return Some(dim);
    }

    // Fallback: measure directly to the clicked sheet location if edge target coincided with origin.
    let target_pt = click_mm;
    let delta = if is_horizontal {
        (target_pt[0] - placement.baseline_anchor_mm[0]).abs()
    } else {
        (target_pt[1] - placement.baseline_anchor_mm[1]).abs()
    };
    if delta <= 1e-2 {
        return None;
    }
    let coord = placement.placement_coord_mm
        + placement.direction * placement.spacing_mm * placement.placed_count as f64;
    let text_pos = if is_horizontal {
        [
            0.5 * (placement.baseline_anchor_mm[0] + target_pt[0]),
            coord,
        ]
    } else {
        [
            coord,
            0.5 * (placement.baseline_anchor_mm[1] + target_pt[1]),
        ]
    };
    let mut dim = DrawingDimensionDefinition::new(
        name,
        &placement.view_name,
        placement.kind,
        placement.baseline_anchor_mm,
        target_pt,
        text_pos,
        delta / placement.view_scale,
    );
    dim.baseline_set_id = Some(set_id);
    Some(dim)
}

fn infer_placement_axis(members: &[DrawingDimensionDefinition], is_horizontal: bool) -> (f64, f64) {
    let first = &members[0];
    let anchor_coord = if is_horizontal {
        first.anchor_start_mm[1]
    } else {
        first.anchor_start_mm[0]
    };
    let mut nearest = if is_horizontal {
        first.text_position_mm[1]
    } else {
        first.text_position_mm[0]
    };
    for dim in members.iter().skip(1) {
        let c = if is_horizontal {
            dim.text_position_mm[1]
        } else {
            dim.text_position_mm[0]
        };
        if (c - anchor_coord).abs() < (nearest - anchor_coord).abs() {
            nearest = c;
        }
    }
    let direction = if nearest >= anchor_coord { 1.0 } else { -1.0 };
    (nearest, direction)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::declarative::view_models::drawing::GuiDrawingToleranceMethod as DrawingToleranceMethod;

    fn sample_set() -> Vec<DrawingDimensionDefinition> {
        let mut d1 = DrawingDimensionDefinition::new(
            "Dim1",
            "View1",
            DrawingDimensionKind::LinearVertical,
            [80.0, 100.0],
            [103.0, 115.0],
            [140.0, 107.5],
            15.0,
        );
        d1.baseline_set_id = Some("BaselineSet1".into());
        d1.tolerance_method = DrawingToleranceMethod::Reference;

        let mut d2 = DrawingDimensionDefinition::new(
            "Dim2",
            "View1",
            DrawingDimensionKind::LinearVertical,
            [80.0, 100.0],
            [80.0, 130.0],
            [152.0, 115.0],
            30.0,
        );
        d2.baseline_set_id = Some("BaselineSet1".into());
        vec![d1, d2]
    }

    #[test]
    fn make_origin_recalculates_values_changes_layout_and_keeps_reference() {
        let members = sample_set();
        let updated = make_origin_in_set(&members, "Dim1", 1.0);
        assert_eq!(updated.len(), 2);
        let u1 = updated.iter().find(|d| d.name == "Dim1").expect("Dim1");
        let u2 = updated.iter().find(|d| d.name == "Dim2").expect("Dim2");
        assert_eq!(u1.tolerance_method, DrawingToleranceMethod::Reference);
        assert!((u1.model_value_mm - 15.0).abs() < 1e-6);
        assert!((u2.model_value_mm - 15.0).abs() < 1e-6);
        assert!((u2.text_position_mm[1] - 122.5).abs() < 1e-6);
    }

    #[test]
    fn build_member_for_placed_set_steps_outward_with_same_set_id() {
        let members = sample_set();
        let added = build_member_for_placed_set(&members, None, [95.0, 125.0], 1.0, "Dim3".into())
            .expect("added member");
        assert_eq!(added.baseline_set_id.as_deref(), Some("BaselineSet1"));
        assert!((added.model_value_mm - 25.0).abs() < 1e-6);
        assert!((added.text_position_mm[0] - 164.0).abs() < 1e-6);
    }
}
