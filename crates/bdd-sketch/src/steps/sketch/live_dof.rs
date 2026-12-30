// SPDX-License-Identifier: GPL-2.0-only
//! The start of a scenario with a known number of open dimensions (#4306).

use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::given;

#[given(expr = "`{word}` is open with Sketch1 active and {int} dimensions needed")]
fn given_sketch_open_with_dof(world: &mut BddWorld, relative: String, expected: i64) {
    let sketch = super::shared::open_sketch_fixture(world, &relative);
    world.sketch.active_sketch_index = Some(sketch);
    world.sketch.last_dof = Some(expected);
    expect::dimensions_needed(world, expected);
}
