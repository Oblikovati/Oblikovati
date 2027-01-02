// SPDX-License-Identifier: GPL-2.0-only
//! The four rectangle commands in the live window (#4430). Each step uses the ribbon, the mouse,
//! and the keys, and then compares the lines of the sketch and the texts of the view.

use crate::steps::sketch::dimensions_group::round_tool;
use crate::world::BddWorld;

/// An empty sketch gets a view of this size, in centimeters.
pub const EMPTY_VIEW: f64 = 3.0;

/// Press Escape until no command is active.
///
/// # Example
/// `rect_tool::leave(world)`
pub fn leave(world: &mut BddWorld) {
    round_tool::leave(world);
}
