// SPDX-License-Identifier: GPL-2.0-only
//! Snap to Grid and the grid options in the live window (#4430). Each change comes from a menu or
//! from a panel of the application, thus no option comes from the API.

use crate::steps::sketch::format_text_group::curve_format;
use crate::steps::sketch::pick::Target;
use crate::world::BddWorld;

/// Open the sketch menu at a free place.
///
/// # Example
/// `snap_tool::open_menu(world)`
pub fn open_menu(world: &mut BddWorld) {
    curve_format::open_menu(world, Target::Empty);
}
