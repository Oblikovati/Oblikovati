// SPDX-License-Identifier: GPL-2.0-only
//! Live Wayland helpers for `features/drawing/projected-view/projected-view.feature`.
use super::super::drawing_base_view::helpers::{
    active_drawing, active_projection, bounds_span_mm, sheet_mm_to_pixels,
};
use super::super::*;
use oblikovati_api::types::{DRAWING_VIEW_BASE, DRAWING_VIEW_PROJECTED};
use oblikovati_model::drawing::DrawingBaseViewDefinition;
use oblikovati_viewport::{ViewportButton, ViewportEvent, ViewportInput, ViewportModifiers};

/// Pair Focus(true) + Motion + Button(pressed:true) and Focus(true) + Motion + Button(pressed:false).
pub(super) fn click_pos(world: &mut ApplicationWorld, position: [i32; 2]) {
    world.pump(vec![
        ViewportEvent::Focus(true),
        ViewportEvent::Input(ViewportInput::Motion {
            position,
            modifiers: ViewportModifiers::default(),
        }),
        ViewportEvent::Input(ViewportInput::Button {
            button: ViewportButton::Left,
            pressed: true,
            position,
            modifiers: ViewportModifiers::default(),
        }),
    ]);
    world.pump(vec![
        ViewportEvent::Focus(true),
        ViewportEvent::Input(ViewportInput::Motion {
            position,
            modifiers: ViewportModifiers::default(),
        }),
        ViewportEvent::Input(ViewportInput::Button {
            button: ViewportButton::Left,
            pressed: false,
            position,
            modifiers: ViewportModifiers::default(),
        }),
    ]);
    world.pump(Vec::new());
}

pub(super) fn right_click_pos(world: &mut ApplicationWorld, position: [i32; 2]) {
    world.pump(vec![
        ViewportEvent::Focus(true),
        ViewportEvent::Input(ViewportInput::Motion {
            position,
            modifiers: ViewportModifiers::default(),
        }),
        ViewportEvent::Input(ViewportInput::Button {
            button: ViewportButton::Right,
            pressed: true,
            position,
            modifiers: ViewportModifiers::default(),
        }),
    ]);
    world.pump(vec![
        ViewportEvent::Focus(true),
        ViewportEvent::Input(ViewportInput::Motion {
            position,
            modifiers: ViewportModifiers::default(),
        }),
        ViewportEvent::Input(ViewportInput::Button {
            button: ViewportButton::Right,
            pressed: false,
            position,
            modifiers: ViewportModifiers::default(),
        }),
    ]);
    world.pump(Vec::new());
}

pub(super) fn double_click_pos(world: &mut ApplicationWorld, position: [i32; 2]) {
    for _ in 0..2 {
        world.pump(vec![
            ViewportEvent::Focus(true),
            ViewportEvent::Input(ViewportInput::Motion {
                position,
                modifiers: ViewportModifiers::default(),
            }),
            ViewportEvent::Input(ViewportInput::Button {
                button: ViewportButton::Left,
                pressed: true,
                position,
                modifiers: ViewportModifiers::default(),
            }),
        ]);
        world.pump(vec![
            ViewportEvent::Focus(true),
            ViewportEvent::Input(ViewportInput::Motion {
                position,
                modifiers: ViewportModifiers::default(),
            }),
            ViewportEvent::Input(ViewportInput::Button {
                button: ViewportButton::Left,
                pressed: false,
                position,
                modifiers: ViewportModifiers::default(),
            }),
        ]);
    }
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn click_text(world: &mut ApplicationWorld, label: &str) {
    let pos = pointer_pixels(world.run(label).center());
    click_pos(world, pos);
}

pub(super) fn click_in_window(world: &mut ApplicationWorld, window: &str, label: &str) {
    let (pos, size) =
        window_geometry(window).unwrap_or_else(|| panic!("window {window:?}: expected open"));
    let max = [pos[0] + size[0], pos[1] + size[1]];
    let wanted: String = label.chars().filter(|ch| !ch.is_whitespace()).collect();
    let run = world
        .frame
        .runs
        .iter()
        .rev()
        .find(|run| {
            let text: String = run.text.chars().filter(|ch| !ch.is_whitespace()).collect();
            text == wanted
                && (0..2)
                    .all(|axis| run.center()[axis] >= pos[axis] && run.center()[axis] < max[axis])
        })
        .unwrap_or_else(|| {
            panic!(
                "label {label:?}: expected in window {window:?} ({pos:?}..{max:?}); rendered: {:?}",
                world.text()
            )
        });
    click_pos(world, pointer_pixels(run.center()));
}

pub(super) fn select_combo(
    world: &mut ApplicationWorld,
    window: &str,
    current_label: &str,
    choice: &str,
) {
    click_in_window(world, window, current_label);
    click_text(world, choice);
}

pub(super) fn active_base_view(world: &mut ApplicationWorld) -> DrawingBaseViewDefinition {
    let (_, drawing) = active_drawing(world);
    let sheet = &drawing.sheets()[drawing.active_sheet()];
    sheet
        .views
        .iter()
        .rev()
        .find(|v| v.kind == DRAWING_VIEW_BASE)
        .cloned()
        .expect("placed base view")
}

pub(super) fn projected_views(world: &mut ApplicationWorld) -> Vec<DrawingBaseViewDefinition> {
    let (_, drawing) = active_drawing(world);
    let sheet = &drawing.sheets()[drawing.active_sheet()];
    sheet
        .views
        .iter()
        .filter(|v| v.kind == DRAWING_VIEW_PROJECTED)
        .cloned()
        .collect()
}

pub(super) fn latest_projected_view(world: &mut ApplicationWorld) -> DrawingBaseViewDefinition {
    projected_views(world)
        .pop()
        .expect("expected at least one projected view")
}

pub(super) fn view_center_px(world: &mut ApplicationWorld, name: &str) -> [i32; 2] {
    let (_, drawing) = active_drawing(world);
    let sheet = &drawing.sheets()[drawing.active_sheet()];
    let view = sheet
        .views
        .iter()
        .find(|v| v.name == name)
        .unwrap_or_else(|| panic!("view {name:?}: expected on active sheet"));
    let proj = active_projection(world);
    let center_mm = proj
        .view_bounds_mm
        .get(&view.name)
        .map(|[a, b]| [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5])
        .unwrap_or([view.center_x_mm, view.center_y_mm]);
    sheet_mm_to_pixels(world, center_mm)
}

pub(super) fn view_span_mm(world: &mut ApplicationWorld, name: &str) -> f64 {
    let proj = active_projection(world);
    let bounds = proj
        .view_bounds_mm
        .get(name)
        .unwrap_or_else(|| panic!("view {name:?}: expected bounds in projection"));
    bounds_span_mm(*bounds)
}

pub(super) fn stage_offset_from_base(world: &mut ApplicationWorld, offset_mm: [f64; 2]) {
    let base = active_base_view(world);
    let target_mm = [
        base.center_x_mm + offset_mm[0],
        base.center_y_mm + offset_mm[1],
    ];
    let px = sheet_mm_to_pixels(world, target_mm);
    click_pos(world, px);
}

pub(super) fn right_click_choose_create(world: &mut ApplicationWorld) {
    let px = sheet_mm_to_pixels(world, [60., 60.]);
    right_click_pos(world, px);
    click_text(world, "Create");
}

pub(super) fn create_projected_above(world: &mut ApplicationWorld) {
    let base = active_base_view(world);
    let px = view_center_px(world, &base.name);
    click_pos(world, px);
    click_text(world, "Projected View");
    stage_offset_from_base(world, [0., 65.]);
    right_click_choose_create(world);
}

pub(super) fn create_projected_above_and_below(world: &mut ApplicationWorld) {
    let base = active_base_view(world);
    let px = view_center_px(world, &base.name);
    click_pos(world, px);
    click_text(world, "Projected View");
    stage_offset_from_base(world, [0., 65.]);
    stage_offset_from_base(world, [0., -65.]);
    right_click_choose_create(world);
}

pub(super) fn double_click_browser_view(world: &mut ApplicationWorld, label: &str) {
    let (pos, size) = window_geometry("Model").expect("Model browser open");
    let max = [pos[0] + size[0], pos[1] + size[1]];
    let run = world
        .frame
        .runs
        .iter()
        .find(|run| {
            run.text.trim() == label
                && (0..2)
                    .all(|axis| run.center()[axis] >= pos[axis] && run.center()[axis] < max[axis])
        })
        .unwrap_or_else(|| {
            panic!(
                "browser entry {label:?}: expected in Model browser; rendered: {:?}",
                world.text()
            )
        });
    double_click_pos(world, pointer_pixels(run.center()));
}
