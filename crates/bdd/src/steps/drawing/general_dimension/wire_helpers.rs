// SPDX-License-Identifier: GPL-2.0-only
//! Shared black-box wire and live-canvas helpers for the `general_dimension` drawing BDD suite.

use crate::steps::drawing::helpers::{click_menu_item_live, sheet_mm_to_screen};
use crate::{
    steps::drawing::helpers::{
        click_widget_live, ensure_base_view, record_wire, refresh_drawing_state, wait_for_widget,
    },
    world::BddWorld,
};
use oblikovati_api::wire::{
    AddLinearDimensionArgs, AddRadialDimensionArgs, DeleteDimensionArgs, ViewCurvesArgs,
};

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

pub(super) fn place_linear_dim_wire(world: &mut BddWorld, dim_type: &str, name: &str) {
    let view = active_view(world);
    record_wire(world, "drawingDimensions.addLinear");
    let (x1, y1, x2, y2, offset_mm) = linear_dim_fixture_points(dim_type);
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

fn delete_all_dimensions(world: &mut BddWorld) {
    let existing = crate::steps::drawing::helpers::list_dimensions(world);
    let client = world.client().expect("wire client");
    for dim in existing {
        client
            .drawing_dimensions()
            .delete(&DeleteDimensionArgs { name: dim.name })
            .expect("drawingDimensions.delete should succeed");
    }
}

pub(super) fn replace_linear_dim_with_span_mm(world: &mut BddWorld, span_mm: f64) {
    delete_all_dimensions(world);
    let view = active_view(world);
    let (cx, half) = (LINEAR_DIM_TEXT_MM[0], span_mm * 0.5);
    record_wire(world, "drawingDimensions.addLinear");
    let args = AddLinearDimensionArgs {
        name: "PrecisionDim1".into(),
        view_name: view,
        type_: "horizontal".into(),
        x1: cx - half,
        y1: 85.0,
        x2: cx + half,
        y2: 85.0,
        offset_mm: -30.0,
    };
    let client = world.client().expect("wire client");
    client
        .drawing_dimensions()
        .add_linear(&args)
        .expect("drawingDimensions.addLinear should succeed");
    refresh_drawing_state(world);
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
