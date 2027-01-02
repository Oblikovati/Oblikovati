// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/drawing/leader-text/leader-text.feature` (#4434).

mod menu_and_dialog_steps;
mod steps;

use super::text_ui::{FORMAT_TEXT, write_text};
use crate::{
    steps::{
        drawing::{
            helpers::{
                click_menu_item_live, list_annotations, open_ribbon_tab, refresh_drawing_state,
                right_click_until_widget, sheet_mm_to_screen,
            },
            view_ui::{click_button_of, view_of_kind},
        },
        expect,
        shell::shared::tap_live_key,
    },
    world::BddWorld,
};
use oblikovati_api::wire::{DrawingAnnotationInfo, ViewCurvesArgs};

/// The steps from a point of the edge to the first and to the second free point.
const AWAY_MM: [f64; 2] = [25.0, 30.0];
const FARTHER_MM: [f64; 2] = [55.0, 30.0];
const PROMPT: &str = "Select a location";
const NOTE: &str = "Inspect edge";

/// The middle of the highest level edge of the view.
fn edge_mm(world: &BddWorld) -> [f64; 2] {
    let view = view_of_kind(world, "base").name;
    let client = world.client().expect("wire client");
    let curves = client.drawing_views().curves(&ViewCurvesArgs { view });
    let lines = curves.expect("drawingViews.curves").segments;
    let lines = lines.unwrap_or_default().into_iter();
    // tol:metric — shorter lines are parts of curves.
    let level = lines.filter(|it| (it.ay - it.by).abs() < 1e-6 && (it.ax - it.bx).abs() > 5.0);
    let highest = level.max_by(|a, b| a.ay.total_cmp(&b.ay));
    let edge = highest.expect("a straight level edge in the view");
    [0.5 * (edge.ax + edge.bx), edge.ay]
}

fn moved([x, y]: [f64; 2], by: [f64; 2]) -> [f64; 2] {
    [x + by[0], y + by[1]]
}

fn click_mm(world: &mut BddWorld, at: [f64; 2]) {
    let place = sheet_mm_to_screen(world, at);
    let clicked = world.click_at(place);
    clicked.unwrap_or_else(|cause| panic!("click the sheet at {at:?}: {cause}"));
}

fn start_leader(world: &mut BddWorld) {
    open_ribbon_tab(world, "Annotate");
    let clicked = world.click_widget_with_role("Leader Text", "button");
    clicked.unwrap_or_else(|cause| panic!("ribbon command Leader Text: {cause}"));
    expect::status(world, &[PROMPT]);
}

/// Click the edge, `shift` millimetres beside its middle, and a free point.
fn click_edge_and_point(world: &mut BddWorld, shift: f64) {
    let edge = moved(edge_mm(world), [shift, 0.0]);
    click_mm(world, edge);
    click_mm(world, moved(edge, [AWAY_MM[0], AWAY_MM[1] + shift]));
}

fn choose_continue(world: &mut BddWorld, at: [f64; 2]) {
    let place = sheet_mm_to_screen(world, at);
    right_click_until_widget(world, place, "Continue");
    click_menu_item_live(world, "Continue");
    expect::panel_open(world, &[FORMAT_TEXT], true);
}

fn accept(world: &mut BddWorld) {
    click_button_of(world, FORMAT_TEXT, "OK");
    expect::panel_open(world, &[FORMAT_TEXT], false);
    refresh_drawing_state(world);
}

fn write_and_accept(world: &mut BddWorld, text: &str) {
    write_text(world, text);
    accept(world);
}

fn end_command(world: &mut BddWorld) {
    tap_live_key(world, "Escape");
    expect::status(world, &["Ready"]);
}

/// The leader texts of the sheet.
fn leaders(world: &BddWorld) -> Vec<DrawingAnnotationInfo> {
    let listed = list_annotations(world).into_iter();
    listed.filter(|it| it.kind == "leaderText").collect()
}

/// The sheet has one leader text with this text and this number of lines.
fn assert_leader(world: &BddWorld, text: &str, lines: i64) {
    let found = leaders(world);
    let found: Vec<_> = found
        .iter()
        .map(|it| (it.tag.as_str(), it.curve_count))
        .collect();
    assert_eq!(found, [(text, lines)], "the leader texts of the sheet");
}
