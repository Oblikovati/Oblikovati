// SPDX-License-Identifier: GPL-2.0-only
//! Live-window helpers for `features/drawing/leader-text/leader-text.feature`.
use super::super::drawing_base_view::helpers::*;
use super::super::drawing_ordinate_dimension::helpers as ord;
use super::super::*;
use oblikovati_model::drawing::DrawingLeaderTextDefinition;
use oblikovati_viewport::{ViewportButton, ViewportEvent, ViewportInput, ViewportModifiers};

pub(super) const FORMAT_TEXT_WIN: &str = "Format Text###drawing-leader-format-text";
pub(super) const ARROWHEAD_WIN: &str = "Change Arrowhead###drawing-leader-arrowhead";
pub(super) const UNIT_ATTRS_WIN: &str = "Edit Unit Attributes###drawing-leader-unit-attributes";

pub(super) fn switch_to_annotate_tab(world: &mut ApplicationWorld) {
    if !world.shows("Leader Text") {
        click_text_wayland(world, "Annotate");
        world.pump(Vec::new());
        world.pump(Vec::new());
    }
    world.expect_text("Leader Text");
}

pub(super) fn start_leader_text(world: &mut ApplicationWorld) {
    switch_to_annotate_tab(world);
    click_text_wayland(world, "Leader Text");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn first_straight_edge_mm(world: &mut ApplicationWorld) -> ([f64; 2], String) {
    let view = ord::first_view_name(world);
    let proj = active_projection(world);
    for line in &proj.lines {
        if line.hidden || line.preview || line.view_name.as_deref() != Some(view.as_str()) {
            continue;
        }
        if line.points.len() >= 2 {
            let a = line.points[0];
            let b = line.points[line.points.len() - 1];
            if (a[0] - b[0]).hypot(a[1] - b[1]) > 5.0 {
                return ([0.5 * (a[0] + b[0]), 0.5 * (a[1] + b[1])], view);
            }
        }
    }
    let [bmin, bmax] = ord::view_bounds(world, &view);
    ([bmax[0], 0.5 * (bmin[1] + bmax[1])], view)
}

pub(super) fn leader_point_away_mm(world: &mut ApplicationWorld) -> [f64; 2] {
    let view = ord::first_view_name(world);
    let [_, bmax] = ord::view_bounds(world, &view);
    [bmax[0] + 32.0, bmax[1] + 22.0]
}

pub(super) fn second_leader_point_away_mm(world: &mut ApplicationWorld) -> [f64; 2] {
    let p1 = leader_point_away_mm(world);
    [p1[0] + 28.0, p1[1] + 10.0]
}

pub(super) fn active_leaders(world: &mut ApplicationWorld) -> Vec<DrawingLeaderTextDefinition> {
    let (_, doc) = active_drawing(world);
    doc.leader_texts_on_sheet(doc.active_sheet())
        .into_iter()
        .cloned()
        .collect()
}

pub(super) fn click_sheet_mm(world: &mut ApplicationWorld, sheet_mm: [f64; 2]) {
    ord::click_sheet_mm(world, sheet_mm);
}

pub(super) fn right_click_sheet_mm(world: &mut ApplicationWorld, sheet_mm: [f64; 2]) {
    ord::right_click_sheet_mm(world, sheet_mm);
}

pub(super) fn double_click_pixels(world: &mut ApplicationWorld, pos: [i32; 2]) {
    let modifiers = ViewportModifiers::default();
    world.pump(vec![ViewportEvent::Input(ViewportInput::Motion {
        position: pos,
        modifiers,
    })]);
    for _ in 0..2 {
        world.pump(vec![
            ViewportEvent::Input(ViewportInput::Button {
                button: ViewportButton::Left,
                pressed: true,
                position: pos,
                modifiers,
            }),
            ViewportEvent::Input(ViewportInput::Button {
                button: ViewportButton::Left,
                pressed: false,
                position: pos,
                modifiers,
            }),
        ]);
    }
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn click_format_text_body_and_type(world: &mut ApplicationWorld, text: &str) {
    let (pos, size, y_frac) = if let Some((pos, size)) = window_geometry(FORMAT_TEXT_WIN) {
        (pos, size, 0.62)
    } else {
        let (pos, size) = window_geometry("Format Text###drawing-text-note-format-text")
            .expect("Format Text window open");
        (pos, size, 0.68)
    };
    let body_center = pointer_pixels([pos[0] + size[0] * 0.5, pos[1] + size[1] * y_frac]);
    click_wayland(world, body_center);
    world.pump(Vec::new());
    type_text(world, text);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn compact(text: &str) -> String {
    text.chars().filter(|c| !c.is_whitespace()).collect()
}

pub(super) fn status_contains(world: &ApplicationWorld, needle: &str) -> bool {
    compact(&world.window_text("##status-bar")).contains(&compact(needle))
}

pub(super) fn start_pick_edge_point_continue(world: &mut ApplicationWorld) {
    start_leader_text(world);
    let (edge_pt, _) = first_straight_edge_mm(world);
    click_sheet_mm(world, edge_pt);
    let away = leader_point_away_mm(world);
    click_sheet_mm(world, away);
    right_click_sheet_mm(world, away);
    click_text_wayland(world, "Continue");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn enter_note_accept_and_end(world: &mut ApplicationWorld, text: &str) {
    click_format_text_body_and_type(world, text);
    click_label_in_window(world, FORMAT_TEXT_WIN, "OK");
    world.pump(Vec::new());
    world.pump(Vec::new());
    world.escape();
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn leader_midpoint_mm(leader: &DrawingLeaderTextDefinition) -> [f64; 2] {
    let a = leader.points_mm[0];
    let b = leader.points_mm[1];
    [0.5 * (a[0] + b[0]), 0.5 * (a[1] + b[1])]
}
