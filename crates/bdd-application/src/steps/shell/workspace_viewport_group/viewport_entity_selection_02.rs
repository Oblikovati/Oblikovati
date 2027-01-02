// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `viewport_entity_selection_02` (#4307).

use super::common::*;
use crate::world::BddWorld;
use cucumber::given;

#[given(
    "the MCAD Software displays fixture \"viewport-selection-solid.ipt\" in the part modeling workspace"
)]
fn given_steps_open_viewport_selection(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_camera_valid(world);
}
