// SPDX-License-Identifier: GPL-2.0-only
//! The Line command in the live window (#4430). Each step uses the ribbon, the mouse, and the
//! keys, and then compares the lines of the sketch and the texts of the view.

use crate::steps::expect;
use crate::steps::sketch::pick;
use crate::steps::sketch::pick::Target;
use crate::steps::sketch::primitives_group::rect_shape::{lines, note_lines, note_shape};
use crate::steps::sketch::primitives_group::rect_tool::EMPTY_VIEW;
use crate::steps::sketch::shared::open_ribbon_tool;
use crate::world::BddWorld;

pub const TOOL: &str = "Line";

pub const ASKS_START: &str = "Select start of line or enter coordinates";

pub const ASKS_END: &str = "Select end of line";

/// Start Line from the ribbon, and remember the lines that are there.
///
/// # Example
/// `line_draw::start(world)`
pub fn start(world: &mut BddWorld) {
    if lines(world).is_empty() {
        pick::look_at_area(world, [0.0; 2], EMPTY_VIEW);
    }
    note_lines(world);
    note_shape(world);
    // A command that waits for its first pick is started already, and "Line" is also the title of
    // its panel: a second click would fold that panel.
    if !waits_for_start(world) {
        open_ribbon_tool(world, "Sketch", TOOL);
    }
    expect::status(world, &[ASKS_START]);
}

pub fn waits_for_start(world: &BddWorld) -> bool {
    let status = world.client().expect("wire client").status().text();
    status.expect("status.text").text == ASKS_START
}

/// Start Line at the place where a line of the fixture starts on another line.
///
/// # Example
/// `start_line_at_junction(world)`
pub fn start_line_at_junction(world: &mut BddWorld) {
    start(world);
    pick::click(world, Target::Junction);
    expect::status(world, &[ASKS_END]);
}
