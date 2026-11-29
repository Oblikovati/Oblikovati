// SPDX-License-Identifier: GPL-2.0-only
//! Live Wayland helpers for drawing detail-view BDD scenarios.
use super::super::*;
use oblikovati_api::types::{DRAWING_VIEW_BASE, DRAWING_VIEW_DETAIL};
use oblikovati_gui::GuiDrawingProjection;
use oblikovati_model::drawing::{DetailFenceShape, DrawingBaseViewDefinition, DrawingDocument};
use oblikovati_viewport::{ViewportEvent, ViewportInput, ViewportModifiers, ViewportPhysicalKey};
use std::{fs, path::PathBuf};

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

pub(super) fn type_text(world: &mut ApplicationWorld, text: &str) {
    let events: Vec<ViewportEvent> = text
        .chars()
        .map(|ch| ViewportEvent::Input(ViewportInput::Text(ch)))
        .collect();
    world.pump(events);
}

pub(super) fn copy_fixture(world: &mut ApplicationWorld, relative: &str) -> PathBuf {
    let scratch = world
        .scratch
        .get_or_insert_with(|| tempfile::tempdir().expect("detail-view scratch dir"));
    let source = scenario_root().join(relative);
    let file_name = source
        .file_name()
        .unwrap_or_else(|| panic!("fixture {relative:?}: expected file name"));
    let destination = scratch.path().join(file_name);
    fs::copy(&source, &destination)
        .unwrap_or_else(|err| panic!("copy {source:?} -> {destination:?}: {err}"));
    destination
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
    let sheet = &drawing.sheets()[drawing.active_sheet()];
    sheet
        .views
        .iter()
        .filter(|v| v.kind == DRAWING_VIEW_BASE)
        .nth(index)
        .cloned()
        .unwrap_or_else(|| panic!("base view #{index}: expected placed"))
}

pub(super) fn view_center_pixels(world: &mut ApplicationWorld, view_name: &str) -> [i32; 2] {
    let (_, drawing) = active_drawing(world);
    let sheet = &drawing.sheets()[drawing.active_sheet()];
    let view = sheet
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

pub(super) fn detail_views(world: &mut ApplicationWorld) -> Vec<DrawingBaseViewDefinition> {
    let (_, drawing) = active_drawing(world);
    drawing.sheets()[drawing.active_sheet()]
        .views
        .iter()
        .filter(|v| v.kind == DRAWING_VIEW_DETAIL)
        .cloned()
        .collect()
}

pub(super) fn select_combo_item(
    world: &mut ApplicationWorld,
    window: &str,
    current_label: &str,
    choice: &str,
) {
    click_label_in_window(world, window, current_label);
    click_text_wayland(world, choice);
    world.pump(Vec::new());
}

pub(super) fn place_top_base_view_from_fixture(
    world: &mut ApplicationWorld,
    relative: &str,
    scale_label: Option<&str>,
) {
    let path = copy_fixture(world, relative);
    world.saved_path = Some(path.clone());
    click_text_wayland(world, "Base View");
    world.pump(Vec::new());
    click_label_in_window(world, "Drawing View", "Browse...");
    world.pump(Vec::new());
    let label = world.run("File name");
    let name_pos = pointer_pixels([label.maximum[0] + 60., label.center()[1]]);
    click_wayland(world, name_pos);
    world.key(ViewportPhysicalKey::A, true);
    type_text(world, &path.to_string_lossy());
    click_label_in_window(world, "Open Model", "Open");
    world.pump(Vec::new());
    select_combo_item(world, "Drawing View", "Front", "Top");
    if let Some(scale) = scale_label {
        select_combo_item(world, "Drawing View", "1:1", scale);
    }
    click_label_in_window(world, "Drawing View", "OK");
    world.pump(Vec::new());
}

pub(super) fn create_detail_on_parent(
    world: &mut ApplicationWorld,
    parent_index: usize,
    shape: DetailFenceShape,
    scale_choice: Option<&str>,
    location_mm: [f64; 2],
) {
    let parent = nth_base_view(world, parent_index);
    let parent_px = view_center_pixels(world, &parent.name);
    click_text_wayland(world, "Detail");
    world.pump(Vec::new());
    click_wayland(world, parent_px);
    world.pump(Vec::new());
    if shape == DetailFenceShape::Rectangular {
        click_label_in_window(world, "Detail View", "Rectangular");
        world.pump(Vec::new());
    }
    if let Some(scale) = scale_choice {
        let current = oblikovati_model::drawing::format_scale(parent.scale * 2.0);
        if current != scale {
            select_combo_item(world, "Detail View", &current, scale);
        }
    }
    let center_mm = [parent.center_x_mm + 4., parent.center_y_mm + 4.];
    let end_mm = [center_mm[0] + 12., center_mm[1] + 10.];
    let center_px = sheet_mm_to_pixels(world, center_mm);
    click_wayland(world, center_px);
    world.pump(Vec::new());
    let end_px = sheet_mm_to_pixels(world, end_mm);
    click_wayland(world, end_px);
    world.pump(Vec::new());
    let loc_px = sheet_mm_to_pixels(world, location_mm);
    click_wayland(world, loc_px);
    world.pump(Vec::new());
}

pub(super) fn edit_identifier_field(world: &mut ApplicationWorld, window: &str, new_id: &str) {
    let (pos, size) =
        window_geometry(window).unwrap_or_else(|| panic!("window {window:?}: expected open"));
    let max = [pos[0] + size[0], pos[1] + size[1]];
    let label = world
        .frame
        .runs
        .iter()
        .rev()
        .find(|run| {
            let text: String = run.text.chars().filter(|ch| !ch.is_whitespace()).collect();
            text == "ViewIdentifier"
                && (0..2)
                    .all(|axis| run.center()[axis] >= pos[axis] && run.center()[axis] < max[axis])
        })
        .expect("View Identifier label");
    let field_pos = pointer_pixels([label.minimum[0] - 40., label.center()[1]]);
    click_wayland(world, field_pos);
    world.key(ViewportPhysicalKey::A, true);
    world.key(ViewportPhysicalKey::Backspace, false);
    type_text(world, new_id);
    world.pump(Vec::new());
}
