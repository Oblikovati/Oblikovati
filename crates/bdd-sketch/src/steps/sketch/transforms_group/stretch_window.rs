// SPDX-License-Identifier: GPL-2.0-only
//! The place and the settings of the Precise Input window of Stretch (#4430).

use super::shift_precise::{self, FADE, PIN};
use crate::{a11y::A11yNode, wait::wait_for, world::BddWorld};
use std::time::Duration;

const WINDOW: &str = "Precise Input";
/// The movement of the Precise Input window in the scenarios, in pixels.
const WINDOW_DRAG: [i16; 2] = [200, 100];
/// The title bar is this far below the upper side of the window, in pixels.
const TITLE_DOWN: i16 = 10;
const MOVED_PIXELS: i16 = 3;
const WINDOW_TIME: Duration = Duration::from_secs(3);
const REMEMBERED: &str = "remembered_settings_button";
const SETTINGS: &str = "Options";

/// Both settings of the Precise Input window are off.
///
/// # Example
/// `stretch_window::settings_are_off(world)`
pub(super) fn settings_are_off(world: &mut BddWorld) {
    for row in [PIN, FADE] {
        shift_precise::row_is(world, row, false);
    }
}

fn window_bounds(world: &BddWorld) -> [i16; 4] {
    let nodes = world.query_widgets().expect("query widgets");
    let is_window = |node: &&A11yNode| node.role == "dialog" && node.name == WINDOW;
    let bounds = nodes.iter().find(is_window).and_then(|node| node.bounds);
    bounds.expect("the place of Precise Input")
}

/// Drag the Precise Input window with its title bar, and see it at the new place.
///
/// # Example
/// `stretch_window::drag_window(world)`
pub(super) fn drag_window(world: &mut BddWorld) {
    let [left, top, width, _] = window_bounds(world);
    let from = [left + width / 2, top + TITLE_DOWN];
    let to = [from[0] + WINDOW_DRAG[0], from[1] + WINDOW_DRAG[1]];
    world
        .drag_between(from, to, 10)
        .expect("drag Precise Input");
    let wanted = [left + WINDOW_DRAG[0], top + WINDOW_DRAG[1]];
    window_is_at(world, wanted);
    note_place(world, WINDOW, wanted);
}

/// The window is where the last drag put it.
///
/// # Example
/// `stretch_window::window_is_at_drag(world)`
pub(super) fn window_is_at_drag(world: &BddWorld) {
    window_is_at(world, noted_place(world, WINDOW));
}

fn window_is_at(world: &BddWorld, wanted: [i16; 2]) {
    let is_near = |a: i16, b: i16| (a - b).abs() <= MOVED_PIXELS;
    let settled = wait_for(WINDOW_TIME, || {
        let [left, top, ..] = window_bounds(world);
        (is_near(left, wanted[0]) && is_near(top, wanted[1])).then_some(())
    });
    assert!(
        settled.is_some(),
        "Precise Input: expected it at {wanted:?}, got {:?}",
        window_bounds(world)
    );
}

fn note_place(world: &mut BddWorld, name: &str, place: [i16; 2]) {
    let text = serde_json::to_string(&place).expect("a place as JSON");
    world.sketch.kv.insert(name.into(), text);
}

fn noted_place(world: &BddWorld, name: &str) -> [i16; 2] {
    let text = world.sketch.kv.get(name);
    let text = text.unwrap_or_else(|| panic!("{name:?}: expected an earlier step that notes it"));
    serde_json::from_str(text).expect("a place as JSON")
}

/// Remember where the button for the settings of the window is.
///
/// # Example
/// `stretch_window::remember_settings_button(world)`
pub(super) fn remember_settings_button(world: &mut BddWorld) {
    let [left, top, width, height] = window_bounds(world);
    let nodes = world.query_widgets().expect("query widgets");
    let is_inside =
        |[x, y]: [i16; 2]| (left..=left + width).contains(&x) && (top..=top + height).contains(&y);
    let mut buttons = nodes
        .iter()
        .filter(|node| node.name == SETTINGS && node.role == "button");
    let place = buttons.find_map(|node| node.center().filter(|at| is_inside(*at)));
    note_place(
        world,
        REMEMBERED,
        place.expect("the button for the settings"),
    );
}

/// Click the remembered place, which the window does not cover now.
///
/// # Example
/// `stretch_window::click_remembered_place(world)`
pub(super) fn click_remembered_place(world: &mut BddWorld) {
    let [left, top, width, height] = window_bounds(world);
    let place = noted_place(world, REMEMBERED);
    let is_covered =
        (left..=left + width).contains(&place[0]) && (top..=top + height).contains(&place[1]);
    assert!(!is_covered, "{place:?}: expected it beside Precise Input");
    world.click_at(place).expect("click the remembered place");
}
