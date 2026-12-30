// SPDX-License-Identifier: GPL-2.0-only
//! The Dimension tool on circles and arcs in the live window (#4430): the choice of the size, the
//! preview at the pointer, the value editor, and the notice for a repeated size.

use crate::steps::expect;
use crate::steps::sketch::dimensions_group::annotation;
use crate::world::BddWorld;

/// Press Escape until no tool is active.
///
/// # Example
/// `round_tool::leave(world)`
pub fn leave(world: &mut BddWorld) {
    let is_ready = |world: &BddWorld| {
        let status = world.client().expect("wire client").status().text();
        status.expect("status.text").text.contains("Ready")
    };
    for _ in 0..3 {
        if is_ready(world) {
            return;
        }
        annotation::escape(world, 1);
    }
    expect::status(world, &["Ready"]);
}
