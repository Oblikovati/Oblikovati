// SPDX-License-Identifier: GPL-2.0-only
//! Ordinate Dimension Set synthesis, active/placed context menus, and set-wide option updates.
use super::ordinate_geometry::{
    COORD_DEDUP_TOL_MM, OrdinatePlacementState, arrange_ordinate_dimensions, choose_ordinate_axis,
    collect_unique_targets, primary_coord,
};
use super::ordinate_tool::{OrdinateDimensionTool, PRECISION_MENU_LABELS};
use super::pick::PickedDrawingEdge;
use super::style_editor::{DimensionStyleEditorDialog, StyleEditorTab};
use crate::declarative::view_models::drawing::{
    GuiDrawingDocument as DrawingDocument, GuiDrawingOrdinateAxis as DrawingOrdinateAxis,
    GuiDrawingOrdinateDimension as DrawingOrdinateDimension,
    GuiDrawingOrdinateSetOptions as DrawingOrdinateSetOptions,
};
use crate::{GuiCommandState, GuiDrawingDimensionAction, GuiShellAction};
use imgui::Ui;

/// Synthesize ordinate set members (always including the zero origin label) with signed deltas.
#[allow(clippy::too_many_arguments)]
pub(crate) fn compute_ordinate_set_dimensions(
    view_name: &str,
    origin_name: &str,
    set_id: &str,
    origin_mm: [f64; 2],
    edges: &[PickedDrawingEdge],
    click_mm: [f64; 2],
    view_scale: f64,
    options: DrawingOrdinateSetOptions,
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
    let origin_coord = primary_coord(origin_mm, axis);
    if !targets
        .iter()
        .any(|pt| (primary_coord(*pt, axis) - origin_coord).abs() < COORD_DEDUP_TOL_MM)
    {
        targets.push(origin_mm);
    }
    if targets.is_empty() {
        return None;
    }
    targets.sort_by(|a, b| primary_coord(*a, axis).total_cmp(&primary_coord(*b, axis)));
    let mut placed_coords = Vec::with_capacity(targets.len());
    let mut dims = Vec::with_capacity(targets.len());
    for (idx, target) in targets.into_iter().enumerate() {
        let coord = primary_coord(target, axis);
        placed_coords.push(coord);
        let signed_delta = (coord - origin_coord) / scale;
        let text_pos = match axis {
            DrawingOrdinateAxis::Vertical => [label_coord_mm, coord],
            DrawingOrdinateAxis::Horizontal => [coord, label_coord_mm],
        };
        let mut dim = DrawingOrdinateDimension::new(
            format!("OrdSetPreview{}", idx + 1),
            view_name,
            origin_name,
            axis,
            target,
            text_pos,
            signed_delta.abs(),
        );
        dim.ordinate_set_id = Some(set_id.to_owned());
        dim.set_options = options;
        dim.signed_delta_mm = Some(signed_delta);
        dims.push(dim);
    }
    let dims = arrange_ordinate_dimensions(&dims);
    let state = OrdinatePlacementState {
        view_name: view_name.to_owned(),
        origin_name: origin_name.to_owned(),
        origin_mm,
        axis,
        label_coord_mm,
        placed_coords,
        ordinate_set_id: Some(set_id.to_owned()),
        set_options: options,
    };
    Some((state, dims))
}

/// Draw the placed right-click context menu for a member of an Ordinate Dimension Set.
#[allow(clippy::too_many_arguments)]
pub(super) fn draw_set_placed_menu(
    tool: &mut OrdinateDimensionTool,
    ui: &Ui,
    state: &GuiCommandState,
    doc_id: u64,
    drawing: &DrawingDocument,
    ord: &DrawingOrdinateDimension,
    set_id: &str,
    style_editor: &mut DimensionStyleEditorDialog,
    actions: &mut Vec<GuiShellAction>,
) {
    let active = drawing.active_sheet();
    let members: Vec<DrawingOrdinateDimension> = drawing
        .ordinate_dimensions_on_sheet(active)
        .into_iter()
        .filter(|d| d.ordinate_set_id.as_deref() == Some(set_id))
        .cloned()
        .collect();
    let opts = ord.set_options;
    let origin_hidden = drawing
        .ordinate_origins_on_sheet(active)
        .into_iter()
        .find(|o| o.name == ord.origin_name)
        .is_some_and(|o| !o.indicator_visible);

    if crate::accessibility::menu_item(ui, "Repeat Ordinate Set") {
        tool.start_set(state);
    }
    let _ = crate::accessibility::menu_item(ui, "Select Other");
    if crate::accessibility::menu_item(ui, "Delete") {
        actions.push(GuiShellAction::DrawingDimension(
            GuiDrawingDimensionAction::DeleteOrdinate {
                drawing: doc_id,
                name: ord.name.clone(),
            },
        ));
        tool.selected_ordinate = None;
    }
    ui.separator();
    if crate::accessibility::menu_item_selected(ui, "Continuous Running", opts.continuous_running) {
        let mut next = opts;
        next.continuous_running = !next.continuous_running;
        emit_set_options(doc_id, "Continuous Running", &members, next, actions);
        tool.mark_redraw();
    }
    if crate::accessibility::menu_item_selected(ui, "Reverse Direction", opts.reverse_direction) {
        let mut next = opts;
        next.reverse_direction = !next.reverse_direction;
        emit_set_options(doc_id, "Reverse Direction", &members, next, actions);
        tool.mark_redraw();
    }
    if crate::accessibility::menu_item(ui, "Add Member")
        && let Some(placement) = placement_from_set(drawing, &members)
    {
        tool.enter_add_member_stage(doc_id, placement);
    }
    ui.separator();
    draw_placed_options_submenu(
        tool,
        ui,
        doc_id,
        ord,
        &members,
        opts,
        origin_hidden,
        actions,
    );
    if let Some(_prec) = ui.begin_menu("Precision") {
        let style = drawing.resolve_dimension_style(ord.style_name.as_deref());
        let cur = ord.effective_precision(&style);
        for (idx, label) in PRECISION_MENU_LABELS.iter().enumerate() {
            if crate::accessibility::menu_item_selected(ui, label, cur == idx) {
                let updated: Vec<DrawingOrdinateDimension> = members
                    .iter()
                    .cloned()
                    .map(|mut m| {
                        m.precision = Some(idx as u8);
                        m
                    })
                    .collect();
                actions.push(GuiShellAction::DrawingDimension(
                    GuiDrawingDimensionAction::UpdateOrdinateBatch {
                        drawing: doc_id,
                        label: "Set Ordinate Precision".into(),
                        dimensions: updated,
                    },
                ));
            }
        }
    }
    crate::accessibility::record_list_item(ui, "Precision", true);
    let _ = crate::accessibility::menu_item(ui, "Edit");
    let _ = crate::accessibility::menu_item(ui, "Text");
    draw_arrange_and_edit_style(ui, drawing, doc_id, ord, &members, style_editor, actions);
}

pub(super) fn draw_hide_origin_indicator_item(
    ui: &Ui,
    tool: &mut OrdinateDimensionTool,
    doc_id: u64,
    origin_name: &str,
    origin_hidden: bool,
    actions: &mut Vec<GuiShellAction>,
) {
    if crate::accessibility::menu_item_selected(ui, "Hide Origin Indicator", origin_hidden) {
        actions.push(GuiShellAction::DrawingDimension(
            GuiDrawingDimensionAction::SetOrdinateOriginVisibility {
                drawing: doc_id,
                origin_name: origin_name.to_owned(),
                visible: origin_hidden,
            },
        ));
        tool.mark_redraw();
    }
}

pub(super) fn draw_arrange_and_edit_style(
    ui: &Ui,
    drawing: &DrawingDocument,
    doc_id: u64,
    ord: &DrawingOrdinateDimension,
    group: &[DrawingOrdinateDimension],
    style_editor: &mut DimensionStyleEditorDialog,
    actions: &mut Vec<GuiShellAction>,
) {
    if crate::accessibility::menu_item(ui, "Arrange Dimensions") {
        let arranged = arrange_ordinate_dimensions(group);
        if !arranged.is_empty() {
            actions.push(GuiShellAction::DrawingDimension(
                GuiDrawingDimensionAction::UpdateOrdinateBatch {
                    drawing: doc_id,
                    label: "Arrange Ordinate Dimensions".into(),
                    dimensions: arranged,
                },
            ));
        }
    }
    if crate::accessibility::menu_item(ui, "Edit Dimension Style") {
        let style = drawing.resolve_dimension_style(ord.style_name.as_deref());
        style_editor.open_for(doc_id, style, StyleEditorTab::Units);
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_placed_options_submenu(
    tool: &mut OrdinateDimensionTool,
    ui: &Ui,
    doc_id: u64,
    ord: &DrawingOrdinateDimension,
    members: &[DrawingOrdinateDimension],
    opts: DrawingOrdinateSetOptions,
    origin_hidden: bool,
    actions: &mut Vec<GuiShellAction>,
) {
    if let Some(_menu) = ui.begin_menu("Options") {
        let toggle_opt = |label: &str,
                          selected: bool,
                          mutator: fn(&mut DrawingOrdinateSetOptions),
                          tool: &mut OrdinateDimensionTool,
                          actions: &mut Vec<GuiShellAction>| {
            if crate::accessibility::menu_item_selected(ui, label, selected) {
                let mut next = opts;
                mutator(&mut next);
                emit_set_options(doc_id, label, members, next, actions);
                tool.mark_redraw();
            }
        };
        toggle_opt(
            "Align Members",
            opts.align_members,
            |o| o.align_members = !o.align_members,
            tool,
            actions,
        );
        toggle_opt(
            "Allow Broken Leaders",
            opts.allow_broken_leaders,
            |o| o.allow_broken_leaders = !o.allow_broken_leaders,
            tool,
            actions,
        );
        toggle_opt(
            "Positive Both Directions",
            opts.positive_both_directions,
            |o| o.positive_both_directions = !o.positive_both_directions,
            tool,
            actions,
        );
        toggle_opt(
            "Show Direction",
            opts.show_direction,
            |o| o.show_direction = !o.show_direction,
            tool,
            actions,
        );
        toggle_opt(
            "Use Origin Indicator",
            opts.use_origin_indicator,
            |o| o.use_origin_indicator = !o.use_origin_indicator,
            tool,
            actions,
        );
        draw_hide_origin_indicator_item(ui, tool, doc_id, &ord.origin_name, origin_hidden, actions);
    }
    crate::accessibility::record_list_item(ui, "Options", true);
}

fn emit_set_options(
    doc_id: u64,
    label: &str,
    members: &[DrawingOrdinateDimension],
    options: DrawingOrdinateSetOptions,
    actions: &mut Vec<GuiShellAction>,
) {
    let updated: Vec<DrawingOrdinateDimension> = members
        .iter()
        .cloned()
        .map(|mut m| {
            m.set_options = options;
            m
        })
        .collect();
    if !updated.is_empty() {
        actions.push(GuiShellAction::DrawingDimension(
            GuiDrawingDimensionAction::UpdateOrdinateBatch {
                drawing: doc_id,
                label: label.to_owned(),
                dimensions: updated,
            },
        ));
    }
}

fn placement_from_set(
    drawing: &DrawingDocument,
    members: &[DrawingOrdinateDimension],
) -> Option<OrdinatePlacementState> {
    let first = members.first()?;
    let active = drawing.active_sheet();
    let origin_mm = drawing
        .ordinate_origins_on_sheet(active)
        .into_iter()
        .find(|o| o.name == first.origin_name)
        .map(|o| o.origin_mm)
        .unwrap_or(first.target_mm);
    let label_coord_mm = match first.axis {
        DrawingOrdinateAxis::Vertical => first.text_position_mm[0],
        DrawingOrdinateAxis::Horizontal => first.text_position_mm[1],
    };
    let placed_coords = members
        .iter()
        .map(|m| primary_coord(m.target_mm, first.axis))
        .collect();
    Some(OrdinatePlacementState {
        view_name: first.view_name.clone(),
        origin_name: first.origin_name.clone(),
        origin_mm,
        axis: first.axis,
        label_coord_mm,
        placed_coords,
        ordinate_set_id: first.ordinate_set_id.clone(),
        set_options: first.set_options,
    })
}

#[cfg(test)]
mod tests {
    use super::super::pick::{PickedEdgeGeometry, StraightEdgeOrientation};
    use super::*;
    use crate::declarative::view_models::drawing::GuiDrawingDimensionStyle as DrawingDimensionStyle;
    use oblikovati_api::types::DRAFTING_ISO;

    #[test]
    fn ordinate_set_includes_zero_and_opposite_side_signed_deltas() {
        let left_edge = PickedDrawingEdge {
            view_name: "VIEW1".into(),
            line_index: 1,
            points_mm: vec![[100.0, 105.0], [100.0, 135.0]],
            geometry: PickedEdgeGeometry::Straight {
                start_mm: [100.0, 105.0],
                end_mm: [100.0, 135.0],
                orientation: StraightEdgeOrientation::Vertical,
            },
        };
        let (_, mut dims) = compute_ordinate_set_dimensions(
            "VIEW1",
            "OrdOrigin1",
            "OrdSet1",
            [100.0, 120.0],
            &[left_edge],
            [170.0, 120.0],
            1.0,
            DrawingOrdinateSetOptions::default(),
        )
        .expect("ordinate set members");
        assert_eq!(dims.len(), 3);
        let style = DrawingDimensionStyle::for_standard(DRAFTING_ISO);
        let pos_labels: Vec<String> = dims.iter().map(|d| d.format(&style)).collect();
        assert_eq!(pos_labels, vec!["15.00", "0.00", "15.00"]);

        for d in &mut dims {
            d.set_options.positive_both_directions = false;
        }
        let signed_labels: Vec<String> = dims.iter().map(|d| d.format(&style)).collect();
        assert_eq!(signed_labels, vec!["-15.00", "0.00", "15.00"]);

        for d in &mut dims {
            d.set_options.reverse_direction = true;
        }
        let reversed_labels: Vec<String> = dims.iter().map(|d| d.format(&style)).collect();
        assert_eq!(reversed_labels, vec!["15.00", "0.00", "-15.00"]);
    }
}
