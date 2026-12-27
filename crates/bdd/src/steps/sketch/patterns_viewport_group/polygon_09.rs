// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Polygon (part 9) (#4306).

use crate::steps::sketch::assertions;
use crate::world::BddWorld;
use cucumber::then;

#[then("the three-sided profile returns")]
fn then_three_sided_returns(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}
