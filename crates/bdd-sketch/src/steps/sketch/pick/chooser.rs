// SPDX-License-Identifier: GPL-2.0-only
//! The list of the candidates at one place of the sketch (#4401).

use crate::{wait::wait_for, world::BddWorld};
pub(crate) use oblikovati_bdd_core::steps::sketch::pick::chooser::{
    CHOOSER, CHOOSER_TIME, candidate_count, choose_candidate, choose_row, chooser_closed,
    chooser_lists, chooser_open,
};

/// From the top of the list to the middle of its title, in pixels.
const TITLE_MIDDLE: i16 = 8;

/// Click the title of the open list, thus in its area but on no candidate.
///
/// # Example
/// `pick::click_chooser_area(world)`
pub(in crate::steps::sketch) fn click_chooser_area(world: &mut BddWorld) {
    let title = wait_for(CHOOSER_TIME, || {
        world.find_widget(CHOOSER).ok().and_then(|node| node.bounds)
    });
    let [x, y, width, _] =
        title.unwrap_or_else(|| panic!("{CHOOSER:?} list: expected its place on the screen"));
    let clicked = world.click_at([x + width / 2, y + TITLE_MIDDLE]);
    clicked.expect("click the area of the list");
}

/// The cue of the last click names an item of the kind `kind` of a sketch.
///
/// # Example
/// `pick::cue_is_shown(world, "Point")`
pub(in crate::steps::sketch) fn cue_is_shown(world: &BddWorld, kind: &str) {
    let wanted = format!("{kind} (Sketch");
    let find = || {
        let nodes = world.query_widgets().ok()?;
        let mut names = nodes.iter().map(|node| node.name.as_str());
        names.any(|name| name.contains(&wanted)).then_some(())
    };
    assert!(
        wait_for(CHOOSER_TIME, find).is_some(),
        "cue at the pointer: expected {wanted:?} in the view"
    );
}
