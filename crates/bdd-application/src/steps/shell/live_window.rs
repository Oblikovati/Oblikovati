// SPDX-License-Identifier: GPL-2.0-only
//! The state of the main window, and the gestures on its application bar (#4429).

use super::live_controls::{center, control, eventually};
use crate::world::BddWorld;

/// The application bar is empty between the title and the search button.
const BESIDE_SEARCH: i16 = 60;

/// The button in the corner tells the state: "Restore" is there only in a maximized window.
///
/// # Example
/// `expect_maximized(world, true)`
pub(crate) fn expect_maximized(world: &BddWorld, maximized: bool) {
    let name = if maximized { "Restore" } else { "Maximize" };
    eventually("state of the main window", || {
        control(world, "button", name).map(drop)
    });
}

/// A point of the application bar that has no control.
pub(crate) fn empty_bar(world: &BddWorld) -> [i16; 2] {
    let search = eventually("application bar", || {
        control(world, "button", "Search Commands")
    });
    let [x, y] = center(&search);
    [x - BESIDE_SEARCH, y]
}

/// Double-click the empty part of the application bar.
///
/// # Example
/// `double_click_bar(world); expect_maximized(world, true)`
pub(crate) fn double_click_bar(world: &mut BddWorld) {
    let place = empty_bar(world);
    world
        .double_click_at(place)
        .expect("double-click the application bar");
}
