// SPDX-License-Identifier: GPL-2.0-only
//! Live Wayland helpers for drawing section-view BDD scenarios.
use super::super::*;
use oblikovati_api::types::{DRAWING_VIEW_BASE, DRAWING_VIEW_SECTION};
use oblikovati_gui::GuiDrawingProjection;
use oblikovati_model::drawing::{DrawingBaseViewDefinition, DrawingDocument};
use oblikovati_viewport::{ViewportEvent, ViewportInput, ViewportModifiers};

pub(super) fn click_wayland(world: &mut ApplicationWorld, position: [i32; 2]) {
    world.pump(vec![ViewportEvent::Input(ViewportInput::Motion {
        position,
        modifiers: ViewportModifiers::default(),
    })]);
    world.click(position);
}

pub(super) fn click_text_wayland(world: &mut ApplicationWorld, label: &str) {
    let pos = pointer_pixels(world.run(label).center());
    click_wayland(world, pos);
}

pub(super) fn double_click_wayland(world: &mut ApplicationWorld, position: [i32; 2]) {
    world.pump(vec![ViewportEvent::Input(ViewportInput::Motion {
        position,
        modifiers: ViewportModifiers::default(),
    })]);
    world.double_click(position);
}

pub(super) fn right_click_wayland(world: &mut ApplicationWorld, position: [i32; 2]) {
    world.pump(vec![ViewportEvent::Input(ViewportInput::Motion {
        position,
        modifiers: ViewportModifiers::default(),
    })]);
    world.right_click(position);
}

pub(super) fn click_label_in_window(world: &mut ApplicationWorld, window: &str, label: &str) {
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
    let point = pointer_pixels(run.center());
    click_wayland(world, point);
}

pub(super) fn double_click_browser_entry(world: &mut ApplicationWorld, label: &str) {
    let (pos, size) =
        window_geometry("Model").unwrap_or_else(|| panic!("Model browser: expected open"));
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
                "browser entry {label:?}: expected in Model browser; rendered: {:?}",
                world.text()
            )
        });
    double_click_wayland(world, pointer_pixels(run.center()));
    world.pump(Vec::new());
}

pub(super) fn active_drawing(world: &mut ApplicationWorld) -> (u64, DrawingDocument) {
    let state = world.app().owner.gui_command_state().expect("gui state");
    let id = state.document.expect("active drawing document");
    let drawing = state
        .drawing_documents
        .get(&id)
        .cloned()
        .expect("active drawing content");
    (id, drawing)
}

pub(super) fn active_projection(world: &mut ApplicationWorld) -> GuiDrawingProjection {
    let state = world.app().owner.gui_command_state().expect("gui state");
    let id = state.document.expect("active drawing document");
    state
        .drawing_projections
        .get(&id)
        .cloned()
        .unwrap_or_default()
}

pub(super) fn sheet_mm_to_pixels(world: &mut ApplicationWorld, sheet_mm: [f64; 2]) -> [i32; 2] {
    let (_, drawing) = active_drawing(world);
    let dims = drawing.sheets()[drawing.active_sheet()]
        .dimensions_mm()
        .expect("sheet dimensions");
    let [left, top, right, bottom] = world.viewport_bounds();
    let scale = world.app().window.native.view.backing_scale();
    let margin = 12. * scale;
    let avail = [
        ((right - left) as f32 - 2. * margin).max(1.),
        ((bottom - top) as f32 - 2. * margin).max(1.),
    ];
    let ratio = dims[0] / dims[1];
    let width = f64::from(avail[0]).min(f64::from(avail[1]) * ratio) as f32;
    let height = (f64::from(width) / ratio) as f32;
    let min_x = left as f32 + ((right - left) as f32 - width) * 0.5;
    let min_y = top as f32 + ((bottom - top) as f32 - height) * 0.5;
    [
        (min_x + (sheet_mm[0] / dims[0]) as f32 * width) as i32,
        (min_y + height - (sheet_mm[1] / dims[1]) as f32 * height) as i32,
    ]
}

pub(super) fn nth_base_view(
    world: &mut ApplicationWorld,
    index: usize,
) -> DrawingBaseViewDefinition {
    let (_, drawing) = active_drawing(world);
    drawing.sheets()[drawing.active_sheet()]
        .views
        .iter()
        .filter(|v| v.kind == DRAWING_VIEW_BASE)
        .nth(index)
        .cloned()
        .unwrap_or_else(|| panic!("base view #{index}: expected placed"))
}

pub(super) fn section_views(world: &mut ApplicationWorld) -> Vec<DrawingBaseViewDefinition> {
    let (_, drawing) = active_drawing(world);
    drawing.sheets()[drawing.active_sheet()]
        .views
        .iter()
        .filter(|v| v.kind == DRAWING_VIEW_SECTION)
        .cloned()
        .collect()
}

pub(super) fn view_center_pixels(world: &mut ApplicationWorld, view_name: &str) -> [i32; 2] {
    let (_, drawing) = active_drawing(world);
    let view = drawing.sheets()[drawing.active_sheet()]
        .views
        .iter()
        .find(|v| v.name == view_name)
        .unwrap_or_else(|| panic!("view {view_name:?}: expected placed"));
    let proj = active_projection(world);
    let center_mm = proj
        .view_bounds_mm
        .get(&view.name)
        .map(|[a, b]| [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5])
        .unwrap_or([view.center_x_mm, view.center_y_mm]);
    sheet_mm_to_pixels(world, center_mm)
}

pub(super) fn start_section_and_draw_line_continue(world: &mut ApplicationWorld) {
    click_text_wayland(world, "Section");
    world.pump(Vec::new());
    let base = nth_base_view(world, 0);
    let base_px = view_center_pixels(world, &base.name);
    click_wayland(world, base_px);
    world.pump(Vec::new());
    let p0 = sheet_mm_to_pixels(world, [base.center_x_mm, base.center_y_mm - 28.0]);
    let p1 = sheet_mm_to_pixels(world, [base.center_x_mm, base.center_y_mm + 28.0]);
    click_wayland(world, p0);
    world.pump(Vec::new());
    click_wayland(world, p1);
    world.pump(Vec::new());
    right_click_wayland(world, p1);
    world.pump(Vec::new());
    click_text_wayland(world, "Continue");
    world.pump(Vec::new());
}

pub(super) fn place_section_right_of_parent(world: &mut ApplicationWorld) {
    let base = nth_base_view(world, 0);
    let loc_px = sheet_mm_to_pixels(world, [base.center_x_mm + 115.0, base.center_y_mm]);
    click_wayland(world, loc_px);
    world.pump(Vec::new());
}

pub(super) fn right_click_first_cutting_line(world: &mut ApplicationWorld) {
    let base = nth_base_view(world, 0);
    let sec = section_views(world)
        .into_iter()
        .next()
        .expect("expected placed section view");
    let spec = sec.section.as_ref().expect("expected section spec");
    let p0 = spec.line_points_mm[0];
    let p1 = spec.line_points_mm[spec.line_points_mm.len() - 1];
    let mid_mm = [
        base.center_x_mm + 0.5 * (p0[0] + p1[0]),
        base.center_y_mm + 0.5 * (p0[1] + p1[1]),
    ];
    let px = sheet_mm_to_pixels(world, mid_mm);
    right_click_wayland(world, px);
    world.pump(Vec::new());
}

pub(super) fn open_combo_in_window(world: &mut ApplicationWorld, window: &str, label: &str) {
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
        .unwrap_or_else(|| panic!("combo {label:?}: expected in window {window:?}"));
    // Click slightly to the left of the combo label (inside the combo box itself).
    let click_pt = pointer_pixels([(run.minimum[0] - 24.0).max(pos[0] + 10.0), run.center()[1]]);
    click_wayland(world, click_pt);
    world.pump(Vec::new());
}
