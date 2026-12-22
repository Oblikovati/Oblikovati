// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/drawing/drawing-view-shared/drawing-view-shared.feature`.

use crate::{
    steps::drawing::helpers::{
        assert_widget_absent, capture_drawing_frame, click_widget_live, ensure_base_view,
        ensure_drawing_document, list_views, record_wire, refresh_drawing_state, wait_for_widget,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::{
    AddProjectedViewArgs, DrawingCurveSegment, DrawingViewInfo, ViewCurvesArgs,
};

pub(crate) fn sheet_mm_to_screen(world: &BddWorld, x_mm: f64, y_mm: f64) -> [i16; 2] {
    crate::steps::drawing::helpers::sheet_mm_to_screen(world, [x_mm, y_mm])
}

pub(crate) fn view_bounds_mm(
    world: &BddWorld,
    view: &DrawingViewInfo,
) -> Option<([f64; 2], [f64; 2])> {
    let segs = world
        .client()
        .ok()?
        .drawing_views()
        .curves(&ViewCurvesArgs {
            view: view.name.clone(),
        })
        .ok()?
        .segments
        .unwrap_or_default();
    segment_bounds_mm(&segs)
}

/// Axis-aligned `(min, max)` sheet box of `segs`, or `None` for an empty list.
fn segment_bounds_mm(segs: &[DrawingCurveSegment]) -> Option<([f64; 2], [f64; 2])> {
    let (mut min_x, mut min_y) = (f64::INFINITY, f64::INFINITY);
    let (mut max_x, mut max_y) = (f64::NEG_INFINITY, f64::NEG_INFINITY);
    for s in segs {
        min_x = min_x.min(s.ax).min(s.bx);
        min_y = min_y.min(s.ay).min(s.by);
        max_x = max_x.max(s.ax).max(s.bx);
        max_y = max_y.max(s.ay).max(s.by);
    }
    min_x
        .is_finite()
        .then_some(([min_x, min_y], [max_x, max_y]))
}

pub(crate) fn view_center_screen(world: &BddWorld, view: &DrawingViewInfo) -> [i16; 2] {
    let [cx, cy] = view_bounds_mm(world, view)
        .map_or([view.center_xmm, view.center_ymm], |(lo, hi)| {
            [(lo[0] + hi[0]) * 0.5, (lo[1] + hi[1]) * 0.5]
        });
    sheet_mm_to_screen(world, cx, cy)
}

fn find_view_by_kind(world: &BddWorld, view_kind: &str) -> DrawingViewInfo {
    list_views(world)
        .into_iter()
        .rev()
        .find(|v| v.type_ == view_kind)
        .unwrap_or_else(|| panic!("expected placed {view_kind} view on active sheet"))
}

#[given("the user leaves the placed base view visible")]
fn leave_placed_base_view_visible(world: &mut BddWorld) {
    let base = ensure_base_view(world, "VIEW:1", 120.0, 120.0);
    world.drawing.selected_view = Some(base);
    let _ = find_view_by_kind(world, "base");
}

#[given("the user projects a view above the base view and confirms its placement")]
fn project_view_above_and_confirm(world: &mut BddWorld) {
    let base = ensure_base_view(world, "VIEW:1", 120.0, 120.0);
    record_wire(world, "drawingViews.addProjected");
    let added = world
        .client()
        .expect("wire client")
        .drawing_views()
        .add_projected(&AddProjectedViewArgs {
            name: "VIEW:2".into(),
            base_view: base,
            direction: "top".into(),
            center_xmm: 120.0,
            center_ymm: 185.0,
        })
        .expect("drawingViews.addProjected should succeed");
    refresh_drawing_state(world);
    world.drawing.selected_view = Some(added.view.name);
}

#[given(
    "the user starts Section, selects the base view, draws a straight cutting line across it, chooses Continue and places the section view to its right"
)]
fn create_section_view_to_right(world: &mut BddWorld) {
    let base = find_view_by_kind(world, "base");
    let center = view_center_screen(world, &base);
    let place = sheet_mm_to_screen(world, base.center_xmm + 120.0, base.center_ymm);
    let _ = click_widget_live(world, "Section");
    let _ = wait_for_widget(world, "Select a view or view sketch");
    world
        .click_at(center)
        .expect("select base view for section");
    draw_vertical_cutting_line(world, &base);
    world
        .right_click_at(center)
        .expect("open section line menu");
    let _ = click_widget_live(world, "Continue");
    let _ = wait_for_widget(world, "Section View");
    world.click_at(place).expect("place section view to right");
    assert_widget_absent(world, "Section View");
    refresh_drawing_state(world);
    let sec = find_view_by_kind(world, "section");
    world.drawing.selected_view = Some(sec.name);
}

/// Click the two endpoints of a vertical cutting line 30 mm above and below `base`'s centre.
fn draw_vertical_cutting_line(world: &mut BddWorld, base: &DrawingViewInfo) {
    let p1 = sheet_mm_to_screen(world, base.center_xmm, base.center_ymm - 30.0);
    let p2 = sheet_mm_to_screen(world, base.center_xmm, base.center_ymm + 30.0);
    let _ = wait_for_widget(world, "Click section line endpoints");
    world.click_at(p1).expect("first section line point");
    std::thread::sleep(std::time::Duration::from_millis(80));
    crate::steps::drawing::helpers::click_until_widget(world, p2, "choose Continue");
    let _ = wait_for_widget(world, "choose Continue");
}

#[given(expr = "the drawing sheet contains a placed {word} view")]
fn verify_sheet_contains_placed_view(world: &mut BddWorld, view_kind: String) {
    ensure_drawing_document(world);
    let view = find_view_by_kind(world, &view_kind);
    world.drawing.selected_view = Some(view.name);
}

#[when(expr = "I open the placed {word} view for editing")]
fn open_placed_view_for_editing(world: &mut BddWorld, view_kind: String) {
    let view = find_view_by_kind(world, &view_kind);
    world.drawing.selected_view = Some(view.name.clone());
    let pt = view_center_screen(world, &view);
    world
        .double_click_at(pt)
        .unwrap_or_else(|e| panic!("double-click {} on sheet at {pt:?}: {e}", view.name));
}

#[then("the Drawing View editor shows its identifier and scale")]
fn verify_editor_shows_identifier_and_scale(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Drawing View");
    let _ = wait_for_widget(world, "View Identifier");
    let _ = wait_for_widget(world, "Scale");
    let views = list_views(world);
    let target = world
        .drawing
        .selected_view
        .as_deref()
        .and_then(|name| views.iter().find(|v| v.name == name))
        .or_else(|| views.last())
        .expect("expected at least one placed view");
    assert!(
        !target.name.is_empty(),
        "expected non-empty view identifier"
    );
    assert!(target.scale > 0.0, "expected positive view scale");
}

#[then(expr = "the placed {word} view remains visible on the sheet")]
fn verify_placed_view_remains_visible(world: &mut BddWorld, view_kind: String) {
    assert_widget_absent(world, "Drawing View");
    let view = find_view_by_kind(world, &view_kind);
    assert!(
        !view.name.is_empty(),
        "expected placed {view_kind} view to remain visible"
    );
    capture_drawing_frame(world, &format!("drawing-view-shared-{view_kind}-visible"));
}
