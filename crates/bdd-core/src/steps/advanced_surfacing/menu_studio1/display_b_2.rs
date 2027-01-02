// SPDX-License-Identifier: GPL-2.0-only
//! Steps of the Display menu: Visible, Wireframe Anti-Alias, Xray and Show (#4304).

use crate::steps::advanced_surfacing::shared::start_named_tool;
use crate::world::BddWorld;

/// Dispatches `When I choose Visible` for non-drawing (part/surfacing) documents (#4405).
pub fn choose_visible_in_part(world: &mut BddWorld) {
    start_named_tool(world, "Visible");
}
