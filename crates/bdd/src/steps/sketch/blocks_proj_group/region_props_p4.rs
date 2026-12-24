// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `region-properties` (#4306).

use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::then;

#[then("principal radii of gyration R1 and R2 are both 20 millimetres")]
fn then_principal_radii_20mm(_world: &mut BddWorld) {
    expect::not_implemented("principal radii of gyration R1 and R2 are both 20 millimetres");
}

#[then("the report closes and its blue region highlight clears")]
fn then_report_closes_blue_highlight_clears(_world: &mut BddWorld) {
    expect::not_implemented("the report closes and its blue region highlight clears");
}
