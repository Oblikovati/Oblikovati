// SPDX-License-Identifier: GPL-2.0-only
//! The sheet-metal setup of the scenarios that project a flat pattern into a sketch.
//!
//! The application shows the buttons of the Sheet Metal tab, but it has no sheet-metal features
//! yet, thus the buttons are disabled and these steps fail (#4429).

use super::shared::click_ui;
use crate::steps::expect;
use crate::world::BddWorld;

/// Open the Sheet Metal tab and start its tool `name`.
fn start(world: &mut BddWorld, name: &str) {
    click_ui(world, "Sheet Metal");
    expect::widget_enabled(world, &[name], true);
    click_ui(world, name);
}

/// Make the base from the profile of the open part.
///
/// # Example
/// `sheet_metal_tool::create_base(world);`
pub(super) fn create_base(world: &mut BddWorld) {
    start(world, "Face");
    expect::panel_open(world, &["Face"], true);
    click_ui(world, "OK");
    expect::browser_rows(world, &["Face1"], true);
    expect::solid_count(world, 1);
}

/// Add the flange along the long edge of the base.
///
/// # Example
/// `sheet_metal_tool::add_flange(world);`
pub(super) fn add_flange(world: &mut BddWorld) {
    start(world, "Flange");
    expect::panel_open(world, &["Flange"], true);
    click_ui(world, "OK");
    expect::browser_rows(world, &["Flange1"], true);
}

/// Unfold the part, and go back to the folded model.
///
/// # Example
/// `sheet_metal_tool::create_flat_pattern(world);`
pub(super) fn create_flat_pattern(world: &mut BddWorld) {
    start(world, "Flat Pattern");
    expect::browser_rows(world, &["Flat Pattern", "Folded Model"], true);
    let folded = world.double_click_widget("Folded Model");
    folded.unwrap_or_else(|cause| panic!("return to the folded model: {cause}"));
}
