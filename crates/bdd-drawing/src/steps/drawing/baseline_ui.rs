// SPDX-License-Identifier: GPL-2.0-only
//! Baseline dimensions with the mouse: the edges of a view, the place of the lines, and the
//! members as the sheet shows them. The two baseline features use it.

use super::{
    helpers::{
        assert_widget_absent, click_menu_item_live, list_dimensions, refresh_drawing_state,
        right_click_until_widget, sheet_mm_to_screen,
    },
    state_polling::poll_state,
    view_ui::{parent_view, view_corners_mm, wait_for_marks},
};
use crate::{steps::expect, world::BddWorld};
use oblikovati_api::wire::{DrawingDimensionInfo, ViewCurvesArgs};

pub(super) const SELECT: &str = "Select model or sketch geometry";
pub(super) const LOCATE: &str = "Select a dimension location";
pub(super) const SELECT_MORE: &str = "Select additional model or sketch geometry";
/// The distance from the view to the first line, and the step to the next one.
const GAP_MM: f64 = 20.0;
const STEP_MM: f64 = 8.0;
/// An edge whose ends differ less than this in a direction is straight in the other one.
const STRAIGHT_MM: f64 = 0.02;
const LONG_MM: f64 = 2.0;

type Edge = [[f64; 2]; 2];

/// The side of the view that has the lines of the dimensions.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Side {
    Right,
    Below,
}

fn edges(world: &BddWorld) -> Vec<Edge> {
    let view = parent_view(world).name;
    let args = ViewCurvesArgs { view: view.clone() };
    let client = world.client().expect("wire client");
    let curves = client.drawing_views().curves(&args);
    let curves = curves.unwrap_or_else(|cause| panic!("curves of {view:?}: {cause}"));
    let segments = curves.segments.unwrap_or_default().into_iter();
    segments
        .map(|it| [[it.ax, it.ay], [it.bx, it.by]])
        .collect()
}

fn span([a, b]: &Edge, k: usize) -> f64 {
    (a[k] - b[k]).abs()
}

pub(super) fn center([a, b]: Edge) -> [f64; 2] {
    [0, 1].map(|k| 0.5 * (a[k] + b[k]))
}

fn straight_edges(world: &BddWorld, along: usize) -> Vec<Edge> {
    let is_straight =
        |edge: &Edge| span(edge, 1 - along) < STRAIGHT_MM && span(edge, along) > LONG_MM;
    let mut found: Vec<_> = edges(world).into_iter().filter(is_straight).collect();
    found.sort_by(|a, b| a[0][1 - along].total_cmp(&b[0][1 - along]));
    assert!(
        found.len() > 1,
        "expected two straight edges, got {found:?}"
    );
    found
}

pub(super) fn left_edge(world: &BddWorld) -> Edge {
    straight_edges(world, 1)[0]
}

pub(super) fn right_edge(world: &BddWorld) -> Edge {
    let edges = straight_edges(world, 1);
    edges[edges.len() - 1]
}

pub(super) fn top_edge(world: &BddWorld) -> Edge {
    let edges = straight_edges(world, 0);
    edges[edges.len() - 1]
}

/// The first and the last chord of the circles of the view, from left to right.
pub(super) fn circle_chords(world: &BddWorld) -> [Edge; 2] {
    let is_curved = |edge: &Edge| [0, 1].iter().all(|k| span(edge, *k) > STRAIGHT_MM);
    let mut chords: Vec<_> = edges(world).into_iter().filter(is_curved).collect();
    chords.sort_by(|a, b| center(*a)[0].total_cmp(&center(*b)[0]));
    let [first, .., last] = chords.as_slice() else {
        panic!("expected circular edges in the view, got {chords:?}");
    };
    [*first, *last]
}

pub(super) fn click_mm(world: &mut BddWorld, at_mm: [f64; 2]) {
    let at = sheet_mm_to_screen(world, at_mm);
    let clicked = world.click_at(at);
    clicked.unwrap_or_else(|cause| panic!("click the sheet at {at_mm:?}: {cause}"));
}

pub(super) fn click_edge(world: &mut BddWorld, edge: Edge) {
    click_mm(world, center(edge));
}

pub(super) fn assert_selected(world: &BddWorld, count: usize) {
    let _ = wait_for_marks(world, "Selected Geometry", count);
}

/// A point at a distance to the right of the view, in the middle of its height.
pub(super) fn right_of_view(world: &BddWorld, gap_mm: f64) -> [f64; 2] {
    let [low, high] = view_corners_mm(world, &parent_view(world).name);
    [high[0] + gap_mm, 0.5 * (low[1] + high[1])]
}

/// The place of the first line on a side of the view.
fn line_place(world: &BddWorld, side: Side) -> [f64; 2] {
    let [low, high] = view_corners_mm(world, &parent_view(world).name);
    match side {
        Side::Right => right_of_view(world, GAP_MM),
        Side::Below => [0.5 * (low[0] + high[0]), low[1] - GAP_MM],
    }
}

/// Select a row of the menu of the running command. The menu opens away from the view.
pub(super) fn choose_in_command_menu(world: &mut BddWorld, row: &str) {
    let [x, y] = line_place(world, Side::Right);
    let at = sheet_mm_to_screen(world, [x + 3.0 * GAP_MM, y]);
    right_click_until_widget(world, at, row);
    click_menu_item_live(world, row);
}

/// Close a menu with a click beside it: Escape closes only a submenu.
pub(super) fn close_menu(world: &mut BddWorld, row: &str) {
    let at = sheet_mm_to_screen(world, line_place(world, Side::Below));
    let clicked = world.click_at(at);
    clicked.unwrap_or_else(|cause| panic!("click beside the menu at {at:?}: {cause}"));
    assert_widget_absent(world, row);
}

pub(super) fn point_at_place(world: &mut BddWorld, side: Side) {
    let at = sheet_mm_to_screen(world, line_place(world, side));
    let moved = world.hover_at(at);
    moved.unwrap_or_else(|cause| panic!("move the pointer to {at:?}: {cause}"));
}

pub(super) fn click_place(world: &mut BddWorld, side: Side) {
    let at = sheet_mm_to_screen(world, line_place(world, side));
    let clicked = world.click_at(at);
    clicked.unwrap_or_else(|cause| panic!("click the place {at:?}: {cause}"));
    refresh_drawing_state(world);
}

/// Continue, the place of the lines, and Done.
pub(super) fn place_and_end(world: &mut BddWorld, side: Side) {
    choose_in_command_menu(world, "Continue");
    expect::status(world, &[LOCATE]);
    click_place(world, side);
    expect::status(world, &[SELECT_MORE]);
    choose_in_command_menu(world, "Done");
    expect::status(world, &["Ready"]);
}

/// The dimensions of the sheet from the shortest to the longest one.
pub(super) fn members(world: &BddWorld, count: usize) -> Vec<DrawingDimensionInfo> {
    let mut found = poll_state(world, list_dimensions, |dims| dims.len() == count);
    assert_eq!(found.len(), count, "dimensions of the sheet: {found:?}");
    found.sort_by(|a, b| a.value_mm.total_cmp(&b.value_mm));
    found
}

/// The screen place of the text of a member; row 0 is the shortest one.
pub(super) fn member_text(world: &BddWorld, side: Side, row: usize) -> [i16; 2] {
    let dims = list_dimensions(world);
    let mut lengths: Vec<f64> = dims.iter().map(|dim| dim.value_mm).collect();
    lengths.sort_by(f64::total_cmp);
    let middle = 0.5 * lengths[row] * parent_view(world).scale;
    let [a, b] = left_edge(world);
    let origin = if a[1] < b[1] { a } else { b };
    let away = STEP_MM * row as f64;
    let [x, y] = line_place(world, side);
    let text = match side {
        Side::Right => [x + away, origin[1] + middle],
        Side::Below => [origin[0] + middle, y - away],
    };
    sheet_mm_to_screen(world, text)
}

pub(super) fn is_reference(dimension: &DrawingDimensionInfo) -> bool {
    dimension.text.starts_with('(') && dimension.text.ends_with(')')
}
