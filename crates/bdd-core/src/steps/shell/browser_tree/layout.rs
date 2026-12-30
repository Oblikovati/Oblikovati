// SPDX-License-Identifier: GPL-2.0-only
//! The places of the regions of the main window: ribbon, browser, view, document tabs, status area.

use crate::a11y::A11yNode;
use crate::steps::shell::live_controls::{await_control, control, nodes};
use crate::world::BddWorld;

pub type Place = [i16; 4];

pub fn place(node: &A11yNode) -> Place {
    node.bounds.expect("a node on the screen")
}

pub fn window(world: &BddWorld) -> Place {
    world.window_bounds().expect("main window")
}

/// The user changes the place, the width, or the panels of a dock. The application keeps that
/// layout, thus the next scenario must get a new window and not this one (#4429).
///
/// # Example
/// ```
/// let mut world = oblikovati_bdd_core::BddWorld::new();
/// oblikovati_bdd_core::steps::shell::browser_tree::layout::change_layout(&mut world);
/// assert!(world.shell.isolated_profile);
/// ```
pub fn change_layout(world: &mut BddWorld) {
    world.shell.isolated_profile = true;
}

/// The strip of the document tabs starts with Home, at the left side of the view.
pub fn home_tab(world: &BddWorld) -> Place {
    place(&await_control(world, "tab", "Home"))
}

/// A narrow strip scrolls to the tab of the active document, and then Home has no room.
pub fn first_document_tab(world: &BddWorld) -> Place {
    let tabs: Vec<Place> = nodes(world)
        .into_iter()
        .filter(|it| it.role == "tab")
        .filter_map(|it| it.bounds)
        .collect();
    let has_home = control(world, "tab", "Home").is_ok();
    let row = tabs.iter().map(|it| it[1]).max().filter(|_| !has_home);
    let strip = tabs.into_iter().filter(|it| Some(it[1]) == row);
    strip.min().unwrap_or_else(|| home_tab(world))
}

/// Where the panels of the ribbon end and the workspace starts.
pub fn ribbon_end(world: &BddWorld) -> i16 {
    let [_, y, _, height] = place(&await_control(world, "tool bar", "Ribbon"));
    y + height
}

/// The view is above the tabs of the documents, beside the browser when it is docked.
pub fn view_place(world: &BddWorld) -> Place {
    let [left, _, full, _] = window(world);
    let [x, bottom, ..] = first_document_tab(world);
    let top = ribbon_end(world);
    let panel = nodes(world).into_iter().find(|it| it.role == "tree item");
    let is_after = |it: &Place| it[0] > left + full / 2;
    let end = panel.and_then(|it| it.bounds).filter(is_after);
    let right = end.map_or(left + full, |it| it[0]);
    [x, top, right - x, bottom - top]
}
