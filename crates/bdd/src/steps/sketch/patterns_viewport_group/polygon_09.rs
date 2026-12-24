// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Polygon (part 9) (#4306).

use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::then;

#[then("the three-sided profile returns")]
fn then_three_sided_returns(_world: &mut BddWorld) {
    expect::not_implemented("the three-sided profile returns");
}
