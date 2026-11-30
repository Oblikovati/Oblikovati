// SPDX-License-Identifier: GPL-2.0-only
//! Live-window helpers for `features/drawing/ordinate-dimension-set/ordinate-dimension-set.feature`.
use super::super::drawing_base_view::helpers::*;
use super::super::drawing_ordinate_dimension::helpers as ord;
use super::super::*;
use oblikovati_model::drawing::DrawingOrdinateDimension;
use oblikovati_viewport::{ViewportEvent, ViewportInput, ViewportModifiers};

pub(super) fn switch_to_annotate_tab_for_set(world: &mut ApplicationWorld) {
    if !world.shows("Ordinate Set") {
        click_text_wayland(world, "Annotate");
        world.pump(Vec::new());
        world.pump(Vec::new());
    }
    world.expect_text("Ordinate Set");
}

pub(super) fn start_ordinate_set(world: &mut ApplicationWorld) {
    switch_to_annotate_tab_for_set(world);
    click_text_wayland(world, "Ordinate Set");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn find_left_vertical_edge_endpoints_mm(
    world: &mut ApplicationWorld,
    view_name: &str,
) -> ([f64; 2], [f64; 2]) {
    let proj = active_projection(world);
    let mut best: Option<(f64, [f64; 2], [f64; 2])> = None;
    for line in &proj.lines {
        if line.hidden || line.preview || line.view_name.as_deref() != Some(view_name) {
            continue;
        }
        if line.points.len() < 2 {
            continue;
        }
        let a = line.points[0];
        let b = *line.points.last().expect("last point");
        if (a[0] - b[0]).abs() < 0.2 && (a[1] - b[1]).abs() > 5.0 {
            let x = 0.5 * (a[0] + b[0]);
            if best.is_none_or(|(bx, _, _)| x < bx) {
                let (lo, hi) = if a[1] <= b[1] { (a, b) } else { (b, a) };
                best = Some((x, lo, hi));
            }
        }
    }
    let (_, lo, hi) = best.unwrap_or_else(|| {
        let [bmin, bmax] = ord::view_bounds(world, view_name);
        (bmin[0], [bmin[0], bmin[1]], [bmin[0], bmax[1]])
    });
    (lo, hi)
}

pub(super) fn left_edge_midpoint_mm(world: &mut ApplicationWorld, view_name: &str) -> [f64; 2] {
    let (lo, hi) = find_left_vertical_edge_endpoints_mm(world, view_name);
    [0.5 * (lo[0] + hi[0]), 0.5 * (lo[1] + hi[1])]
}

pub(super) fn place_background_ordinate_at_left_midpoint(world: &mut ApplicationWorld) {
    ord::start_ordinate(world);
    let view = ord::first_view_name(world);
    let [bmin, bmax] = ord::view_bounds(world, &view);
    ord::click_sheet_mm(
        world,
        [0.5 * (bmin[0] + bmax[0]), 0.5 * (bmin[1] + bmax[1])],
    );
    let mid = left_edge_midpoint_mm(world, &view);
    ord::click_sheet_mm(world, mid);
    let circle_pt = ord::find_circular_edge_mm(world, &view);
    ord::click_sheet_mm(world, circle_pt);
    ord::right_click_sheet_mm(world, [60.0, 60.0]);
    click_text_wayland(world, "Continue");
    world.pump(Vec::new());
    world.pump(Vec::new());
    ord::click_sheet_mm(world, [bmax[0] + 22.0, 0.5 * (bmin[1] + bmax[1])]);
    ord::right_click_sheet_mm(world, [60.0, 60.0]);
    click_text_wayland(world, "OK");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn press_escape(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn select_existing_origin(world: &mut ApplicationWorld) {
    let origins = ord::active_ordinate_origins(world);
    let origin = origins
        .first()
        .expect("expected an existing ordinate origin indicator");
    ord::click_sheet_mm(world, origin.origin_mm);
}

pub(super) fn place_ordinate_set_from_circle(world: &mut ApplicationWorld) {
    start_ordinate_set(world);
    select_existing_origin(world);
    let view = ord::first_view_name(world);
    let circle_pt = ord::find_circular_edge_mm(world, &view);
    ord::click_sheet_mm(world, circle_pt);
    ord::right_click_sheet_mm(world, [60.0, 60.0]);
    click_text_wayland(world, "Continue");
    world.pump(Vec::new());
    world.pump(Vec::new());
    let [bmin, bmax] = ord::view_bounds(world, &view);
    ord::click_sheet_mm(world, [bmax[0] + 42.0, 0.5 * (bmin[1] + bmax[1])]);
    press_escape(world);
}

pub(super) fn place_ordinate_set_from_left_edge_endpoints(world: &mut ApplicationWorld) {
    start_ordinate_set(world);
    select_existing_origin(world);
    let view = ord::first_view_name(world);
    let (lo, hi) = find_left_vertical_edge_endpoints_mm(world, &view);
    let edge_mid = [0.5 * (lo[0] + hi[0]), 0.5 * (lo[1] + hi[1])];
    ord::click_sheet_mm(world, edge_mid);
    ord::right_click_sheet_mm(world, [60.0, 60.0]);
    click_text_wayland(world, "Continue");
    world.pump(Vec::new());
    world.pump(Vec::new());
    let [bmin, bmax] = ord::view_bounds(world, &view);
    ord::click_sheet_mm(world, [bmax[0] + 42.0, 0.5 * (bmin[1] + bmax[1])]);
    press_escape(world);
}

pub(super) fn active_ordinate_set_members(
    world: &mut ApplicationWorld,
) -> Vec<DrawingOrdinateDimension> {
    ord::active_ordinates(world)
        .into_iter()
        .filter(|d| d.ordinate_set_id.is_some())
        .collect()
}

pub(super) fn right_click_set_label(world: &mut ApplicationWorld) {
    let members = active_ordinate_set_members(world);
    let target = members
        .first()
        .expect("expected placed ordinate set members");
    ord::right_click_sheet_mm(world, target.text_position_mm);
}

pub(super) fn hover_label(world: &mut ApplicationWorld, label: &str) {
    let px = rendered_label_center(label);
    world.pump(vec![ViewportEvent::Input(ViewportInput::Motion {
        position: px,
        modifiers: ViewportModifiers::default(),
    })]);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn formatted_set_labels(world: &mut ApplicationWorld) -> Vec<(f64, String)> {
    let (_, doc) = active_drawing(world);
    let active = doc.active_sheet();
    let style = doc.resolve_dimension_style(None);
    doc.ordinate_dimensions_on_sheet(active)
        .into_iter()
        .filter(|d| d.ordinate_set_id.is_some())
        .map(|d| (d.target_mm[1], d.format(&style)))
        .collect()
}
