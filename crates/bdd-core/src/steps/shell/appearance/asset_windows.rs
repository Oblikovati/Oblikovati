// SPDX-License-Identifier: GPL-2.0-only
//! The Material Browser and the Appearance Browser have the same regions (#4429).

use crate::steps::shell::appearance::windows::{await_window, window};
use crate::steps::shell::live_controls::click;
use crate::steps::shell::shared::ensure_live_part;
use crate::world::BddWorld;

/// Open the browser with this title by its button.
///
/// # Example
/// `appearance::asset_windows::open(world, "Material Browser")`
pub fn open(world: &mut BddWorld, title: &str) {
    ensure_live_part(world);
    if window(world, title).is_none() {
        click(world, "button", title);
    }
    await_window(world, title);
}
