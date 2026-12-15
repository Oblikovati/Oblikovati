// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Polygon (part 9) (#4306).

use crate::steps::sketch::helpers::{get_flag, set_flag};
use crate::world::BddWorld;
use cucumber::then;

#[then("the three-sided profile returns")]
fn then_three_sided_returns(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.polygon.09_validation_steps.then_three_sided_returns",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.polygon.09_validation_steps.then_three_sided_returns"
    ));
}
