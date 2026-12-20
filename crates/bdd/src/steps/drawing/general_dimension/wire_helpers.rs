// SPDX-License-Identifier: GPL-2.0-only
//! Shared black-box wire and live-canvas helpers for the `general_dimension` drawing BDD suite.

use crate::steps::drawing::{
    helpers::{
        assert_widget_absent, click_menu_item_live, click_widget_live, ensure_base_view,
        list_views, record_wire, refresh_drawing_state, sheet_mm_to_screen,
        wait_for_dialog_button_enabled, wait_for_widget,
    },
    state_polling::{poll_state, poll_state_until},
};
use crate::world::BddWorld;
use oblikovati_api::wire::{
    AddLinearDimensionArgs, AddRadialDimensionArgs, DeleteDimensionArgs, ViewCurvesArgs,
};
use std::time::Duration;

pub(super) const LINEAR_DIM_TEXT_MM: [f64; 2] = [120.0, 55.0];
pub(super) const RADIAL_DIM_TEXT_MM: [f64; 2] = [248.0, 128.0];

pub(super) fn active_view(world: &mut BddWorld) -> String {
    if let Some(v) = world.drawing.selected_view.clone() {
        return v;
    }
    if let Some(v) = world.drawing.view_names.first().cloned() {
        return v;
    }
    ensure_base_view(world, "TopView", 120.0, 120.0)
}

fn view_segments(world: &mut BddWorld, view: &str) -> Vec<([f64; 2], [f64; 2])> {
    world
        .client()
        .expect("wire client")
        .drawing_views()
        .curves(&ViewCurvesArgs { view: view.into() })
        .expect("drawingViews.curves")
        .segments
        .unwrap_or_default()
        .into_iter()
        .map(|s| ([s.ax, s.ay], [s.bx, s.by]))
        .collect()
}

pub(super) fn pick_edge_screen(world: &mut BddWorld, kind: &str) -> [i16; 2] {
    let view = active_view(world);
    let segs = view_segments(world, &view);
    let picked = segs
        .iter()
        .filter(|s| matches_edge_kind(s, kind))
        .max_by(|a, b| seg_len(a).total_cmp(&seg_len(b)))
        .or_else(|| segs.first())
        .unwrap_or_else(|| panic!("no {kind} edge found in view {view}"));
    let mid = [
        (picked.0[0] + picked.1[0]) * 0.5,
        (picked.0[1] + picked.1[1]) * 0.5,
    ];
    sheet_mm_to_screen(world, mid)
}

fn matches_edge_kind(s: &([f64; 2], [f64; 2]), kind: &str) -> bool {
    let dx = (s.0[0] - s.1[0]).abs();
    let dy = (s.0[1] - s.1[1]).abs();
    match kind {
        "horizontal" => dy < 0.05 && dx > 2.0,
        "vertical" => dx < 0.05 && dy > 2.0,
        "curved" => dx > 0.02 && dy > 0.02,
        _ => true,
    }
}

fn seg_len(s: &([f64; 2], [f64; 2])) -> f64 {
    (s.0[0] - s.1[0]).hypot(s.0[1] - s.1[1])
}

pub(super) fn view_center_screen(world: &mut BddWorld, view: &str) -> [i16; 2] {
    let segs = view_segments(world, view);
    let (mut min_x, mut min_y) = (f64::INFINITY, f64::INFINITY);
    let (mut max_x, mut max_y) = (f64::NEG_INFINITY, f64::NEG_INFINITY);
    for (a, b) in segs {
        min_x = min_x.min(a[0]).min(b[0]);
        min_y = min_y.min(a[1]).min(b[1]);
        max_x = max_x.max(a[0]).max(b[0]);
        max_y = max_y.max(a[1]).max(b[1]);
    }
    let center = if min_x.is_finite() {
        [(min_x + max_x) * 0.5, (min_y + max_y) * 0.5]
    } else {
        [240.0, 120.0]
    };
    sheet_mm_to_screen(world, center)
}

pub(super) fn click_dialog_button(world: &mut BddWorld, name: &str) {
    crate::steps::drawing::helpers::click_dialog_button_live(world, name);
}

/// Click `button` up to 4 times until `dialog` disappears from the accessibility tree (#4301).
fn dismiss_dialog_with_button(world: &mut BddWorld, dialog: &str, button: &str) -> bool {
    let wait = Duration::from_millis(1500);
    for _ in 0..4 {
        if world.find_widget(dialog).is_ok() {
            click_dialog_button(world, button);
        }
        if poll_state_until(world, wait, |w| w.find_widget(dialog).is_err(), |ok| *ok) {
            return true;
        }
    }
    false
}

/// Focus `"Open Model"`'s file input, type `path`, and confirm until `"Open Model"` closes (#4301).
pub(super) fn choose_model_in_open_dialog(world: &mut BddWorld, path: &str) {
    let _ = click_widget_live(world, "File name");
    world.type_text(path).expect("type model fixture path");
    let _ = wait_for_dialog_button_enabled(world, "Open", true);
    assert!(
        dismiss_dialog_with_button(world, "Open Model", "Open"),
        "confirming \"Open\" in \"Open Model\" for {path:?} never closed the dialog"
    );
}

/// Confirm `"Drawing View"` with retries until it closes and at least `min_views` exist (#4301).
pub(super) fn confirm_drawing_view_and_wait(world: &mut BddWorld, min_views: usize) {
    let _ = wait_for_dialog_button_enabled(world, "OK", true);
    assert!(
        dismiss_dialog_with_button(world, "Drawing View", "OK"),
        "confirming \"OK\" in \"Drawing View\" never closed the dialog"
    );
    assert_widget_absent(world, "Drawing View");
    let views = poll_state(world, list_views, |v| v.len() >= min_views);
    assert!(
        views.len() >= min_views,
        "expected >= {min_views} drawing views after confirming Drawing View, got {}",
        views.len()
    );
    refresh_drawing_state(world);
}

pub(super) fn select_combo_option(world: &mut BddWorld, combo: &str, option: &str) {
    let _ = click_widget_live(world, combo);
    let _ = wait_for_widget(world, option);
    click_menu_item_live(world, option);
    std::thread::sleep(std::time::Duration::from_millis(80));
}

pub(super) fn click_checkbox_live(world: &mut BddWorld, name: &str) {
    crate::steps::drawing::helpers::click_dialog_checkbox_live(world, name);
}

pub(super) fn double_click_until_dialog(world: &mut BddWorld, pos: [i16; 2], dialog: &str) {
    for _ in 0..4 {
        world.double_click_at(pos).expect("double-click dimension");
        let deadline = std::time::Instant::now() + std::time::Duration::from_millis(600);
        while std::time::Instant::now() < deadline {
            if world.find_widget(dialog).is_ok() {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
    }
    let _ = wait_for_widget(world, dialog);
}

pub(super) fn click_edge_twice(world: &mut BddWorld, pos: [i16; 2]) {
    world.click_at(pos).expect("click drawing edge");
    std::thread::sleep(std::time::Duration::from_millis(60));
}

/// Sheet endpoints `(x1, y1, x2, y2)` and offset of the fixture edge a linear dimension measures:
/// the right vertical edge for `vertical`, the bottom edge otherwise.
fn linear_dim_fixture_points(dim_type: &str) -> (f64, f64, f64, f64, f64) {
    if dim_type == "vertical" {
        (145.0, 105.0, 145.0, 135.0, 20.0)
    } else {
        (100.0, 85.0, 140.0, 85.0, -30.0)
    }
}

fn add_linear_dim_wire(
    world: &mut BddWorld,
    name: &str,
    dim_type: &str,
    pts: (f64, f64, f64, f64, f64),
) {
    let view = active_view(world);
    record_wire(world, "drawingDimensions.addLinear");
    let (x1, y1, x2, y2, offset_mm) = pts;
    world
        .client()
        .expect("wire client")
        .drawing_dimensions()
        .add_linear(&AddLinearDimensionArgs {
            name: name.into(),
            view_name: view,
            type_: dim_type.into(),
            x1,
            y1,
            x2,
            y2,
            offset_mm,
        })
        .expect("drawingDimensions.addLinear should succeed");
    refresh_drawing_state(world);
    world.drawing.selected_entity = Some(name.into());
}

pub(super) fn place_linear_dim_wire(world: &mut BddWorld, dim_type: &str, name: &str) {
    add_linear_dim_wire(world, name, dim_type, linear_dim_fixture_points(dim_type));
}

fn delete_all_dimensions(world: &mut BddWorld) {
    let existing = crate::steps::drawing::helpers::list_dimensions(world);
    for dim in existing {
        record_wire(world, "drawingDimensions.delete");
        world
            .client()
            .expect("wire client")
            .drawing_dimensions()
            .delete(&DeleteDimensionArgs { name: dim.name })
            .expect("drawingDimensions.delete should succeed");
    }
}

pub(super) fn replace_linear_dim_with_span_mm(world: &mut BddWorld, span_mm: f64) {
    delete_all_dimensions(world);
    let (cx, half) = (LINEAR_DIM_TEXT_MM[0], span_mm * 0.5);
    add_linear_dim_wire(
        world,
        "PrecisionDim1",
        "horizontal",
        (cx - half, 85.0, cx + half, 85.0, -30.0),
    );
}

pub(super) fn place_radial_dim_wire(world: &mut BddWorld, dim_type: &str, name: &str) {
    let view = active_view(world);
    record_wire(world, "drawingDimensions.addRadial");
    world
        .client()
        .expect("wire client")
        .drawing_dimensions()
        .add_radial(&AddRadialDimensionArgs {
            name: name.into(),
            view_name: view,
            type_: dim_type.into(),
            pick_xmm: 240.0,
            pick_ymm: 120.0,
        })
        .expect("drawingDimensions.addRadial should succeed");
    refresh_drawing_state(world);
    world.drawing.selected_entity = Some(name.into());
}
