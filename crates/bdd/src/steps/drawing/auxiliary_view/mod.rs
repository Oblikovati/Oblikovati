// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/drawing/auxiliary-view/auxiliary-view.feature` (#4434).

mod scale_steps;
mod steps;

use crate::{
    steps::{
        drawing::{
            helpers::{list_views, refresh_drawing_state, sheet_mm_to_screen},
            view_ui::{PREVIEW, middle, start_view_command, view_on_screen, wait_for_marks},
        },
        expect,
    },
    world::BddWorld,
};
use oblikovati_api::wire::{DrawingViewInfo, ViewCurvesArgs};

/// From the middle of a wide parent to the middle of the new view.
const BESIDE_MM: f64 = 90.0;
const PANEL: &str = "Auxiliary View";
const SELECT_PARENT: &str = "Select a parent view";
const SELECT_EDGE: &str = "Select a linear model edge for view orientation";
const SELECT_LOCATION: &str = "Select the view location";

/// The base view that the user placed last.
fn parent(world: &BddWorld) -> DrawingViewInfo {
    let views = list_views(world);
    let parent = views.iter().rfind(|view| view.type_ == "base");
    parent
        .cloned()
        .unwrap_or_else(|| panic!("expected a base view, got {views:?}"))
}

fn auxiliary_views(world: &BddWorld) -> Vec<DrawingViewInfo> {
    let views = list_views(world).into_iter();
    views.filter(|view| view.type_ == "auxiliary").collect()
}

fn auxiliary(world: &BddWorld) -> DrawingViewInfo {
    let last = auxiliary_views(world).pop();
    last.expect("an auxiliary view on the sheet")
}

fn click_mm(world: &mut BddWorld, at: [f64; 2]) {
    let place = sheet_mm_to_screen(world, at);
    let clicked = world.click_at(place);
    clicked.unwrap_or_else(|cause| panic!("click the sheet at {at:?}: {cause}"));
}

fn start_auxiliary(world: &mut BddWorld) {
    start_view_command(world, "Auxiliary");
    expect::status(world, &[SELECT_PARENT]);
}

fn select_parent(world: &mut BddWorld) {
    let at = middle(view_on_screen(world, &parent(world).name));
    world.click_at(at).expect("click the parent view");
    expect::status(world, &[SELECT_EDGE]);
}

/// Click the middle of the longest upright edge: the new view is then beside its parent.
fn select_edge(world: &mut BddWorld) {
    let view = parent(world).name;
    let client = world.client().expect("wire client");
    let curves = client.drawing_views().curves(&ViewCurvesArgs { view });
    let lines = curves.expect("drawingViews.curves").segments;
    // tol:metric — the ends of an upright edge have the same place in x.
    let upright = |it: &&oblikovati_api::wire::DrawingCurveSegment| {
        it.visible && (it.ax - it.bx).abs() < 1e-6
    };
    let lines = lines.unwrap_or_default();
    let length = |it: &oblikovati_api::wire::DrawingCurveSegment| (it.ay - it.by).abs();
    let edges = lines.iter().filter(upright);
    let edge = edges.max_by(|a, b| length(a).total_cmp(&length(b)));
    let edge = edge.expect("an upright straight edge in the parent view");
    click_mm(world, [edge.ax, 0.5 * (edge.ay + edge.by)]);
    expect::status(world, &[SELECT_LOCATION]);
}

/// Place one auxiliary view to the right of its parent.
pub(crate) fn place_beside(world: &mut BddWorld) {
    place_auxiliary(world, BESIDE_MM);
}

/// Place a view as a user does, with its middle at this distance to the right of the parent.
fn place_auxiliary(world: &mut BddWorld, distance_mm: f64) {
    let count = auxiliary_views(world).len();
    start_auxiliary(world);
    select_parent(world);
    select_edge(world);
    wait_for_marks(world, PREVIEW, 1);
    let parent = parent(world);
    click_mm(world, [parent.center_xmm + distance_mm, parent.center_ymm]);
    expect::panel_open(world, &[PANEL], false);
    refresh_drawing_state(world);
    assert_eq!(auxiliary_views(world).len(), count + 1);
}
