// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `region-properties` (#4306).

use super::region_tool;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::then;

#[then("principal radii of gyration R1 and R2 are both 20 millimetres")]
fn then_principal_radii_20mm(world: &mut BddWorld) {
    region_tool::scroll_to(world, "radii of gyration");
    expect::text_shown(world, &["R1 20", "R2 20"]);
}

#[then("the report closes and its blue region highlight clears")]
fn then_report_closes_blue_highlight_clears(world: &mut BddWorld) {
    region_tool::is_closed(world);
    region_tool::clicked_is_shaded(world, false);
}
