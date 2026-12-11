// SPDX-License-Identifier: GPL-2.0-only
//! Sheet overlay rendering and pointer interaction for Drawing Leader Text.
use super::super::super::drawing_lines::screen_point;
use super::super::super::drawing_sheet_hit_test::screen_to_sheet_mm;
use super::super::draw_primitives::{draw_arrowhead, draw_grip, resolve_arrow, unit_dir};
use super::super::pick::hit_test_drawing_edge;
use super::tool::{LeaderTextStage, LeaderTextTool};
use crate::declarative::view_models::drawing::{
    GuiDrawingArrowheadStyle as DrawingArrowheadStyle,
    GuiDrawingDimensionStyle as DrawingDimensionStyle, GuiDrawingDocument as DrawingDocument,
    GuiDrawingLeaderTextDefinition as DrawingLeaderTextDefinition,
};
use crate::{GuiCommandState, GuiDrawingProjection, GuiShellAction};
use imgui::{MouseButton, Ui};

const LEADER_COLOR: [f32; 4] = [0.10, 0.12, 0.16, 1.0];
const PREVIEW_COLOR: [f32; 4] = [0.12, 0.48, 0.88, 1.0];
const EDGE_SELECT_COLOR: [f32; 4] = [0.12, 0.48, 0.92, 1.0];
const GRIP_COLOR: [f32; 4] = [0.16, 0.72, 0.30, 1.0];
const LANDING_PX: f32 = 10.0;
const TEXT_GAP_PX: f32 = 6.0;

/// Draw all placed leader notes, active leader preview, edge highlight, and grip markers.
pub(crate) fn draw_overlay(
    ui: &Ui,
    list: &imgui::DrawListMut<'_>,
    drawing: &DrawingDocument,
    tool: &LeaderTextTool,
    [minimum, maximum]: [[f32; 2]; 2],
    dimensions: [f64; 2],
) {
    let active_sheet = drawing.active_sheet();
    let default_style = drawing.resolve_dimension_style(None);

    let editing_name = match &tool.stage {
        LeaderTextStage::EditingExisting { original } => Some(original.name.as_str()),
        _ => None,
    };
    let preview_arrow = tool.arrowhead_palette.preview_leader();

    for leader in drawing.leader_texts_on_sheet(active_sheet) {
        let mut display = leader.clone();
        let mut highlighted = tool.selected_leader.as_deref() == Some(leader.name.as_str());
        if editing_name == Some(leader.name.as_str()) {
            display.text = tool.format_text.current_text().to_owned();
            highlighted = true;
        }
        if let Some(preview) = preview_arrow
            && preview.name == leader.name
        {
            display.arrowhead_style = preview.arrowhead_style;
            highlighted = true;
        }
        draw_leader_note(
            ui,
            list,
            &display,
            &default_style,
            highlighted,
            [minimum, maximum],
            dimensions,
        );
    }

    match &tool.stage {
        LeaderTextStage::PickingPoints {
            edge_points_mm,
            points_mm,
            ..
        } => {
            draw_edge_highlight(list, edge_points_mm, [minimum, maximum], dimensions);
            let mut preview_pts = points_mm.clone();
            if let Some(hover) = tool.hover_sheet_mm
                && preview_pts.len() == 1
            {
                preview_pts.push(hover);
            }
            if preview_pts.len() >= 2 {
                draw_leader_polyline(
                    list,
                    &preview_pts,
                    resolve_arrow(DrawingArrowheadStyle::ByStyle, &default_style),
                    PREVIEW_COLOR,
                    [minimum, maximum],
                    dimensions,
                );
            }
        }
        LeaderTextStage::EditingNew { points_mm, .. } if points_mm.len() >= 2 => {
            let mut draft = DrawingLeaderTextDefinition::new(
                "",
                None,
                points_mm.clone(),
                tool.format_text.current_text(),
            );
            draft.arrowhead_style = DrawingArrowheadStyle::ByStyle;
            draw_leader_note(
                ui,
                list,
                &draft,
                &default_style,
                true,
                [minimum, maximum],
                dimensions,
            );
        }
        _ => {}
    }
}

/// Handle sheet pointer input for Leader Text placement and placed-leader editing/context menus.
pub(crate) fn handle_sheet_input(
    ui: &Ui,
    state: &GuiCommandState,
    drawing: &DrawingDocument,
    projection: Option<&GuiDrawingProjection>,
    (pointer, minimum, maximum, dimensions): ([f32; 2], [f32; 2], [f32; 2], [f64; 2]),
    tool: &mut LeaderTextTool,
    _actions: &mut Vec<GuiShellAction>,
) -> bool {
    let sheet_mm = screen_to_sheet_mm(pointer, minimum, maximum, dimensions);
    tool.hover_sheet_mm = Some(sheet_mm);

    match tool.stage.clone() {
        LeaderTextStage::SelectLocation => {
            if ui.is_mouse_clicked(MouseButton::Left) {
                let (view_name, edge_points_mm, tip_mm) = projection
                    .and_then(|proj| {
                        hit_test_drawing_edge(pointer, proj, minimum, maximum, dimensions, None)
                    })
                    .map(|edge| {
                        let snapped = project_point_onto_polyline(sheet_mm, &edge.points_mm);
                        (Some(edge.view_name), edge.points_mm, snapped)
                    })
                    .unwrap_or((None, Vec::new(), sheet_mm));
                tool.stage = LeaderTextStage::PickingPoints {
                    view_name,
                    edge_points_mm,
                    points_mm: vec![tip_mm],
                };
                tool.redraw_frames = 3;
            }
            true
        }
        LeaderTextStage::PickingPoints { .. } => {
            if ui.is_mouse_clicked(MouseButton::Left) {
                if let LeaderTextStage::PickingPoints { points_mm, .. } = &mut tool.stage {
                    let too_close = points_mm.last().is_some_and(|last| {
                        (last[0] - sheet_mm[0]).hypot(last[1] - sheet_mm[1]) < 0.5
                    });
                    if !too_close {
                        points_mm.push(sheet_mm);
                        tool.redraw_frames = 3;
                    }
                }
            } else if ui.is_mouse_released(MouseButton::Right) {
                tool.pending_placement_menu = true;
                tool.redraw_frames = 3;
            }
            true
        }
        LeaderTextStage::EditingNew { .. } | LeaderTextStage::EditingExisting { .. } => true,
        LeaderTextStage::AddVertex { .. } => {
            if ui.is_mouse_clicked(MouseButton::Left) {
                tool.stage = LeaderTextStage::Idle;
                tool.redraw_frames = 2;
            }
            true
        }
        LeaderTextStage::Idle => {
            let hit = hit_test_placed_leader(ui, pointer, drawing, [minimum, maximum], dimensions);
            let Some((leader_name, _hit_text)) = hit else {
                return false;
            };
            let Some(doc_id) = state.document else {
                return false;
            };
            if ui.is_mouse_double_clicked(MouseButton::Left) {
                if let Some(leader) = drawing
                    .leader_texts_on_sheet(drawing.active_sheet())
                    .into_iter()
                    .find(|l| l.name == leader_name)
                    .cloned()
                {
                    tool.open_edit_existing(doc_id, leader);
                    return true;
                }
            } else if ui.is_mouse_clicked(MouseButton::Left) {
                tool.document = Some(doc_id);
                tool.selected_leader = Some(leader_name);
                tool.redraw_frames = 2;
                return true;
            } else if ui.is_mouse_released(MouseButton::Right) {
                tool.document = Some(doc_id);
                tool.pending_placed_menu = Some(leader_name);
                tool.redraw_frames = 3;
                return true;
            }
            false
        }
    }
}

fn draw_edge_highlight(
    list: &imgui::DrawListMut<'_>,
    edge_points_mm: &[[f64; 2]],
    [minimum, maximum]: [[f32; 2]; 2],
    dimensions: [f64; 2],
) {
    for pair in edge_points_mm.windows(2) {
        let a = screen_point(pair[0], minimum, maximum, dimensions);
        let b = screen_point(pair[1], minimum, maximum, dimensions);
        list.add_line(a, b, EDGE_SELECT_COLOR)
            .thickness(2.6)
            .build();
    }
}

fn draw_leader_polyline(
    list: &imgui::DrawListMut<'_>,
    points_mm: &[[f64; 2]],
    arrow_style: DrawingArrowheadStyle,
    color: [f32; 4],
    [minimum, maximum]: [[f32; 2]; 2],
    dimensions: [f64; 2],
) {
    if points_mm.len() < 2 {
        return;
    }
    let pts: Vec<[f32; 2]> = points_mm
        .iter()
        .map(|&p| screen_point(p, minimum, maximum, dimensions))
        .collect();
    for pair in pts.windows(2) {
        list.add_line(pair[0], pair[1], color)
            .thickness(1.4)
            .build();
    }
    let tip = pts[0];
    let dir = unit_dir(pts[1], tip);
    draw_arrowhead(list, tip, dir, arrow_style, color);
}

fn draw_leader_note(
    ui: &Ui,
    list: &imgui::DrawListMut<'_>,
    leader: &DrawingLeaderTextDefinition,
    style: &DrawingDimensionStyle,
    highlighted: bool,
    bounds: [[f32; 2]; 2],
    dimensions: [f64; 2],
) {
    let color = if highlighted {
        PREVIEW_COLOR
    } else {
        LEADER_COLOR
    };
    let arrow = resolve_arrow(leader.arrowhead_style, style);
    draw_leader_polyline(list, &leader.points_mm, arrow, color, bounds, dimensions);

    if leader.points_mm.len() < 2 {
        return;
    }
    let pts: Vec<[f32; 2]> = leader
        .points_mm
        .iter()
        .map(|&p| screen_point(p, bounds[0], bounds[1], dimensions))
        .collect();
    let end = pts[pts.len() - 1];
    let prev = pts[pts.len() - 2];
    let go_right = end[0] >= prev[0];
    let landing_end = [
        if go_right {
            end[0] + LANDING_PX
        } else {
            end[0] - LANDING_PX
        },
        end[1],
    ];
    list.add_line(end, landing_end, color)
        .thickness(1.4)
        .build();

    if !leader.text.is_empty() {
        let text_size = ui.calc_text_size(&leader.text);
        let text_pos = leader_text_origin(landing_end, text_size, go_right);
        list.add_text(text_pos, color, &leader.text);
    }

    if highlighted {
        for &pt in &pts {
            draw_grip(list, pt, GRIP_COLOR);
        }
        draw_grip(list, landing_end, GRIP_COLOR);
    }
}

fn leader_text_origin(landing_end: [f32; 2], text_size: [f32; 2], go_right: bool) -> [f32; 2] {
    let x = if go_right {
        landing_end[0] + TEXT_GAP_PX
    } else {
        landing_end[0] - TEXT_GAP_PX - text_size[0]
    };
    [x, landing_end[1] - text_size[1] * 0.5]
}

fn hit_test_placed_leader(
    ui: &Ui,
    pointer: [f32; 2],
    drawing: &DrawingDocument,
    bounds: [[f32; 2]; 2],
    dimensions: [f64; 2],
) -> Option<(String, bool)> {
    let mut best: Option<(f32, String, bool)> = None;
    for leader in drawing.leader_texts_on_sheet(drawing.active_sheet()) {
        if leader.points_mm.len() < 2 {
            continue;
        }
        let pts: Vec<[f32; 2]> = leader
            .points_mm
            .iter()
            .map(|&p| screen_point(p, bounds[0], bounds[1], dimensions))
            .collect();
        let end = pts[pts.len() - 1];
        let prev = pts[pts.len() - 2];
        let go_right = end[0] >= prev[0];
        let landing_end = [
            if go_right {
                end[0] + LANDING_PX
            } else {
                end[0] - LANDING_PX
            },
            end[1],
        ];
        let text_size = ui.calc_text_size(&leader.text);
        let text_pos = leader_text_origin(landing_end, text_size, go_right);
        let in_text = pointer[0] >= text_pos[0] - 8.0
            && pointer[0] <= text_pos[0] + text_size[0] + 8.0
            && pointer[1] >= text_pos[1] - 8.0
            && pointer[1] <= text_pos[1] + text_size[1] + 8.0;
        if in_text {
            return Some((leader.name.clone(), true));
        }
        let mut min_dist = point_to_segment_dist(pointer, end, landing_end);
        for pair in pts.windows(2) {
            min_dist = min_dist.min(point_to_segment_dist(pointer, pair[0], pair[1]));
        }
        if min_dist <= 18.0 && best.as_ref().is_none_or(|(d, _, _)| min_dist < *d) {
            best = Some((min_dist, leader.name.clone(), false));
        }
    }
    best.map(|(_, name, hit_text)| (name, hit_text))
}

fn project_point_onto_polyline(point: [f64; 2], polyline: &[[f64; 2]]) -> [f64; 2] {
    let mut best = point;
    let mut best_dist = f64::INFINITY;
    for pair in polyline.windows(2) {
        let a = pair[0];
        let b = pair[1];
        let dx = b[0] - a[0];
        let dy = b[1] - a[1];
        let len_sq = dx * dx + dy * dy;
        let cand = if len_sq <= 1e-12 {
            a
        } else {
            let t = (((point[0] - a[0]) * dx + (point[1] - a[1]) * dy) / len_sq).clamp(0.0, 1.0);
            [a[0] + t * dx, a[1] + t * dy]
        };
        let dist = (point[0] - cand[0]).hypot(point[1] - cand[1]);
        if dist < best_dist {
            best_dist = dist;
            best = cand;
        }
    }
    best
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
