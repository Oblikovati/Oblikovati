// SPDX-License-Identifier: GPL-2.0-only
//! The sketches of a view, made and selected with the mouse (#4434).

use super::{
    helpers::{list_views, refresh_drawing_state, sheet_mm_to_screen},
    view_ui::{browser_row, start_view_command, view_corners_mm},
};
use crate::{steps::expect, world::BddWorld};

/// The name of the first sketch on a sheet.
pub(crate) const FIRST_SKETCH: &str = "Sketch1";
pub(crate) const START_SKETCH: &str = "Start Sketch";
const FINISH: &str = "Finish Sketch";

/// Click a place of a view, as parts of its width and of its height.
pub(crate) fn click_in_view(world: &mut BddWorld, view: &str, parts: [f64; 2]) {
    let [low, high] = view_corners_mm(world, view);
    let at = [0, 1].map(|k| low[k] + parts[k] * (high[k] - low[k]));
    let at = sheet_mm_to_screen(world, at);
    let clicked = world.click_at(at);
    clicked.unwrap_or_else(|cause| panic!("click in view {view:?} at {at:?}: {cause}"));
}

/// Start a sketch, and select its view on the sheet.
pub(crate) fn start_sketch_on(world: &mut BddWorld, view: &str) {
    start_view_command(world, START_SKETCH);
    expect::status(world, &["Select a view for the sketch"]);
    click_in_view(world, view, [0.5, 0.5]);
    sketch_is_open(world, view);
}

/// The environment of the sketch asks for a shape.
pub(crate) fn sketch_is_open(world: &BddWorld, view: &str) {
    expect::status(world, &[&format!("of view {view}: select Line, Circle")]);
}

/// Draw one shape between two places of the view.
pub(crate) fn draw(world: &mut BddWorld, view: &str, shape: &str, ends: [[f64; 2]; 2]) {
    let prompts: [&str; 2] = match shape {
        "Circle" => [
            "Select the center of the circle",
            "Select a point on the circle",
        ],
        _ => [
            "Select the start point of the line",
            "Select the end point of the line",
        ],
    };
    start_view_command(world, shape);
    for (prompt, at) in prompts.into_iter().zip(ends) {
        expect::status(world, &[prompt]);
        click_in_view(world, view, at);
    }
    expect::status(world, &[prompts[0]]);
}

pub(crate) fn finish(world: &mut BddWorld) {
    start_view_command(world, FINISH);
    refresh_drawing_state(world);
}

/// Make a sketch with one shape, from its start to its end.
pub(crate) fn make_sketch(world: &mut BddWorld, view: &str, shape: &str, ends: [[f64; 2]; 2]) {
    start_sketch_on(world, view);
    draw(world, view, shape, ends);
    finish(world);
    expect::status(world, &[&format!("Finished {FIRST_SKETCH} of view {view}")]);
}

/// Click the row of an item in the browser.
pub(crate) fn select_row(world: &mut BddWorld, name: &str) {
    let row = browser_row(world, name).center().expect("a row");
    world.click_at(row).expect("click the row");
}

pub(crate) fn right_click_row(world: &mut BddWorld, name: &str) {
    let row = browser_row(world, name).center().expect("a row");
    world.right_click_at(row).expect("right-click the row");
}

/// How many views the active sheet has with a crop.
pub(crate) fn cropped_views(world: &BddWorld) -> usize {
    let views = list_views(world);
    views.iter().filter(|view| view.crop_count > 0).count()
}
