// SPDX-License-Identifier: GPL-2.0-only
//! Live Wayland helpers for drawing base-view BDD scenarios.
use super::super::*;
use oblikovati_api::types::{DRAWING_VIEW_BASE, DRAWING_VIEW_PROJECTED};
use oblikovati_gui::GuiDrawingProjection;
use oblikovati_model::drawing::DrawingDocument;
use oblikovati_viewport::{ViewportEvent, ViewportInput, ViewportModifiers, ViewportPhysicalKey};
use std::{fs, path::PathBuf};

/// Pump a 1-frame pointer motion before clicking so concurrent Wayland windows cannot steal focus.
pub(in super::super) fn click_wayland(world: &mut ApplicationWorld, position: [i32; 2]) {
    world.pump(vec![ViewportEvent::Input(ViewportInput::Motion {
        position,
        modifiers: ViewportModifiers::default(),
    })]);
    world.click(position);
}

pub(in super::super) fn click_text_wayland(world: &mut ApplicationWorld, label: &str) {
    let pos = pointer_pixels(world.run(label).center());
    click_wayland(world, pos);
}

pub(in super::super) fn click_label_in_window(
    world: &mut ApplicationWorld,
    window: &str,
    label: &str,
) {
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

pub(in super::super) fn double_click_wayland(world: &mut ApplicationWorld, position: [i32; 2]) {
    world.pump(vec![ViewportEvent::Input(ViewportInput::Motion {
        position,
        modifiers: ViewportModifiers::default(),
    })]);
    world.double_click(position);
}

pub(in super::super) fn right_click_wayland(world: &mut ApplicationWorld, position: [i32; 2]) {
    world.pump(vec![ViewportEvent::Input(ViewportInput::Motion {
        position,
        modifiers: ViewportModifiers::default(),
    })]);
    world.right_click(position);
}

pub(in super::super) fn type_text(world: &mut ApplicationWorld, text: &str) {
    let events: Vec<ViewportEvent> = text
        .chars()
        .map(|ch| ViewportEvent::Input(ViewportInput::Text(ch)))
        .collect();
    world.pump(events);
}

pub(in super::super) fn copy_fixture(world: &mut ApplicationWorld, relative: &str) -> PathBuf {
    let scratch = world
        .scratch
        .get_or_insert_with(|| tempfile::tempdir().expect("base-view scratch dir"));
    let source = scenario_root().join(relative);
    let file_name = source
        .file_name()
        .unwrap_or_else(|| panic!("fixture {relative:?}: expected file name"));
    let destination = scratch.path().join(file_name);
    fs::copy(&source, &destination)
        .unwrap_or_else(|err| panic!("copy {source:?} -> {destination:?}: {err}"));
    destination
}

pub(in super::super) fn active_drawing(world: &mut ApplicationWorld) -> (u64, DrawingDocument) {
    let state = world.app().owner.gui_command_state().expect("gui state");
    let id = state.document.expect("active drawing document");
    let drawing = state
        .drawing_documents
        .get(&id)
        .cloned()
        .expect("active drawing content");
    (id, drawing)
}

pub(in super::super) fn active_projection(world: &mut ApplicationWorld) -> GuiDrawingProjection {
    let state = world.app().owner.gui_command_state().expect("gui state");
    let id = state.document.expect("active drawing document");
    state
        .drawing_projections
        .get(&id)
        .cloned()
        .unwrap_or_default()
}

pub(in super::super) fn sheet_mm_to_pixels(
    world: &mut ApplicationWorld,
    sheet_mm: [f64; 2],
) -> [i32; 2] {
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

pub(in super::super) fn base_view_center_pixels(world: &mut ApplicationWorld) -> [i32; 2] {
    let (_, drawing) = active_drawing(world);
    let sheet = &drawing.sheets()[drawing.active_sheet()];
    let base = sheet
        .views
        .iter()
        .find(|v| v.kind == DRAWING_VIEW_BASE)
        .expect("placed base view");
    let proj = active_projection(world);
    let center_mm = proj
        .view_bounds_mm
        .get(&base.name)
        .map(|[a, b]| [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5])
        .unwrap_or([base.center_x_mm, base.center_y_mm]);
    sheet_mm_to_pixels(world, center_mm)
}

pub(in super::super) fn start_base_view_and_browse(world: &mut ApplicationWorld) {
    click_text_wayland(world, "Base View");
    let path = world
        .saved_path
        .clone()
        .expect("saved native model path")
        .to_string_lossy()
        .into_owned();
    click_label_in_window(world, "Drawing View", "Browse...");
    world.pump(Vec::new());
    let label = world.run("File name");
    let name_pos = pointer_pixels([label.maximum[0] + 60., label.center()[1]]);
    click_wayland(world, name_pos);
    world.key(ViewportPhysicalKey::A, true);
    type_text(world, &path);
    click_label_in_window(world, "Open Model", "Open");
    world.pump(Vec::new());
}

pub(in super::super) fn select_combo_item(
    world: &mut ApplicationWorld,
    window: &str,
    current_label: &str,
    choice: &str,
) {
    click_label_in_window(world, window, current_label);
    click_text_wayland(world, choice);
    world.pump(Vec::new());
}

pub(in super::super) fn place_projected_below(world: &mut ApplicationWorld) {
    let proj = active_projection(world);
    let [bmin, bmax] = proj.preview_bounds_mm.expect("base view preview bounds");
    let target_mm = [(bmin[0] + bmax[0]) * 0.5, (bmin[1] - 45.).max(25.)];
    let target_px = sheet_mm_to_pixels(world, target_mm);
    click_wayland(world, target_px);
    world.pump(Vec::new());
}

pub(in super::super) fn bounds_span_mm(bounds: [[f64; 2]; 2]) -> f64 {
    (bounds[1][0] - bounds[0][0]).hypot(bounds[1][1] - bounds[0][1])
}

pub(in super::super) fn count_views(world: &mut ApplicationWorld) -> (usize, usize) {
    let (_, drawing) = active_drawing(world);
    let sheet = &drawing.sheets()[drawing.active_sheet()];
    let base = sheet
        .views
        .iter()
        .filter(|v| v.kind == DRAWING_VIEW_BASE)
        .count();
    let proj = sheet
        .views
        .iter()
        .filter(|v| v.kind == DRAWING_VIEW_PROJECTED)
        .count();
    (base, proj)
}
