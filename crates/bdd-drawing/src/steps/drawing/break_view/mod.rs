// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/drawing/break-view/break-view.feature` (#4434).

mod create_steps;
mod manage_steps;

use crate::{
    steps::{
        drawing::{
            frame_probe::upright_line_part,
            helpers::sheet_mm_to_screen,
            view_ui::{marks, middle, start_view_command, view_corners_mm, view_on_screen},
        },
        expect,
    },
    world::BddWorld,
};

const PANEL: &str = "Break";
const GUIDE: &str = "Break Guide";
const PROPAGATE: &str = "Propagate to parent view";

/// The box is the last field of a panel that is longer than its window, thus the user scrolls to it
/// (#4405).
fn expect_propagation(world: &mut BddWorld, checked: bool) {
    oblikovati_bdd_core::steps::part::panel_scroll::reveal(world, PROPAGATE);
    expect::widget_checked(world, &[PROPAGATE], checked);
}
const SELECT_VIEW: &str = "Select a view or view sketch";
const SELECT_START: &str = "Select the start point of material to be removed";
const SELECT_END: &str = "Select the end point of material to be removed";
/// The two ends of the removed part, as parts of the length of the view.
const ENDS: [f64; 2] = [0.33, 0.67];
/// The ink on the side of the box of a break line. The teeth of the first style touch it many
/// times, and the one symbol of the second style only at one place.
const JAGGED_INK: f64 = 0.2;

/// Start Break, and select a view on the sheet.
fn open_form(world: &mut BddWorld, view: &str) {
    start_view_command(world, "Break");
    expect::status(world, &[SELECT_VIEW]);
    select_view(world, view);
}

fn select_view(world: &mut BddWorld, view: &str) {
    click_view(world, view);
    expect::panel_open(world, &[PANEL], true);
}

fn click_view(world: &mut BddWorld, view: &str) {
    let at = middle(view_on_screen(world, view));
    let clicked = world.click_at(at);
    clicked.unwrap_or_else(|cause| panic!("click the view {view:?}: {cause}"));
    world.drawing.selected_view = Some(view.to_owned());
}

/// The view that the user selected last for a break.
fn target(world: &BddWorld) -> String {
    let view = world.drawing.selected_view.clone();
    view.expect("a view that the user selected for a break")
}

/// The place on the screen at a part of the length of the selected view, on the axis that the break
/// shortens.
fn place_along(world: &BddWorld, axis: usize, part: f64) -> [i16; 2] {
    let [low, high] = view_corners_mm(world, &target(world));
    let mut at = [0, 1].map(|k| 0.5 * (low[k] + high[k]));
    at[axis] = low[axis] + part * (high[axis] - low[axis]);
    sheet_mm_to_screen(world, at)
}

fn click_end(world: &mut BddWorld, axis: usize, part: f64) {
    let at = place_along(world, axis, part);
    let clicked = world.click_at(at);
    clicked.unwrap_or_else(|cause| panic!("click the end of a break at {at:?}: {cause}"));
}

/// The length of a view on the sheet along one axis.
fn length_mm(world: &BddWorld, view: &str, axis: usize) -> f64 {
    let [low, high] = view_corners_mm(world, view);
    high[axis] - low[axis]
}

/// The marks with a name show jagged lines, or lines with one symbol.
fn assert_jagged(world: &mut BddWorld, name: &str, jagged: bool) {
    for [x, y, _, height] in marks(world, name) {
        let part = upright_line_part(world, [x, y], y + height);
        assert_eq!(
            part > JAGGED_INK,
            jagged,
            "{name} at {x}, {y}: ink on {part:.2} of its side, jagged lines have {JAGGED_INK}"
        );
    }
}
