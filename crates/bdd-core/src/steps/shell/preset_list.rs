// SPDX-License-Identifier: GPL-2.0-only
//! The list of presets. Format Text and Simplify each have one with this name.

use super::live_controls::{await_menu_row, click};
use crate::world::BddWorld;
use cucumber::when;

const PRESET: &str = "Preset";
/// Each list of presets has this row.
const NO_PRESET: &str = "No Preset";

/// Open the list of presets in the window that is in front.
///
/// # Example
/// `preset_list::open(world)`
#[when("the user opens the preset list")]
pub fn open(world: &mut BddWorld) {
    click(world, "list item", PRESET);
    await_menu_row(world, NO_PRESET);
}
