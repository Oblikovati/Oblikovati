// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Polygon (part 9) (#4306).

use super::ops;
use crate::world::BddWorld;
use cucumber::then;

#[then("the three-sided profile returns")]
fn then_three_sided_returns(world: &mut BddWorld) {
    ops::assert_entities_present(world);
}
