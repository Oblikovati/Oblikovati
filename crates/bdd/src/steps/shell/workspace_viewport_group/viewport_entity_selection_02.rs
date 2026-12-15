// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `viewport_entity_selection_02` (#4307).

use crate::steps::shell::helpers::step_op;
use crate::world::BddWorld;
use cucumber::given;

#[given(
    "the MCAD Software displays fixture \"viewport-selection-solid.ipt\" in the part modeling workspace"
)]
fn given_steps_open_viewport_selection(world: &mut BddWorld) {
    step_op(
        world,
        "viewport_entity_selection",
        "steps.open_viewport_selection_fixture",
    );
}
