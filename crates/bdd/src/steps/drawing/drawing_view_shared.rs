// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/drawing/drawing-view-shared/drawing-view-shared.feature`.

use crate::{
    steps::{
        drawing::{
            helpers::list_views,
            projected_view::place_above,
            section_view::{open_section_panel, place_section},
            view_ui::{VIEW_PANEL, open_view, view_of_kind, view_on_screen},
        },
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::{DrawingCurveSegment, DrawingViewInfo, ViewCurvesArgs};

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

#[given("the user leaves the placed base view visible")]
fn leave_base_view(world: &mut BddWorld) {
    view_on_screen(world, &view_of_kind(world, "base").name);
}

#[given("the user projects a view above the base view and confirms its placement")]
fn project_above(world: &mut BddWorld) {
    place_above(world);
}

#[given(
    "the user starts Section, selects the base view, draws a straight cutting line across it, chooses Continue and places the section view to its right"
)]
fn section_to_the_right(world: &mut BddWorld) {
    open_section_panel(world);
    place_section(world);
}

#[given(expr = "the drawing sheet contains a placed {word} view")]
fn sheet_has_view(world: &mut BddWorld, kind: String) {
    view_on_screen(world, &view_of_kind(world, &kind).name);
}

#[when(expr = "I open the placed {word} view for editing")]
fn open_placed_view(world: &mut BddWorld, kind: String) {
    let view = view_of_kind(world, &kind);
    // The middle of a base view can be on the cutting line of its section.
    open_view(world, &view);
    world.drawing.selected_view = Some(view.name);
}

#[then("the Drawing View editor shows its identifier and scale")]
fn editor_shows_view(world: &mut BddWorld) {
    let name = world.drawing.selected_view.clone().expect("an open view");
    let view = list_views(world).into_iter().find(|view| view.name == name);
    let view = view.unwrap_or_else(|| panic!("view {name:?}: expected it on the sheet"));
    let identifier = if view.type_ == "section" { "A" } else { &name };
    expect::field_value(world, "View Identifier", identifier);
    expect::field_value(world, "Scale", "1:1");
}

#[then(expr = "the placed {word} view remains visible on the sheet")]
fn view_remains(world: &mut BddWorld, kind: String) {
    expect::panel_open(world, &[VIEW_PANEL], false);
    view_on_screen(world, &view_of_kind(world, &kind).name);
}
