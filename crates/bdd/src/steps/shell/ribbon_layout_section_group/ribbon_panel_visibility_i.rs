// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon-panel-visibility` part I (#4307).

use super::common::*;
use crate::world::BddWorld;
use cucumber::given;

#[given("a part and the Home workspace are open in the MCAD Software")]
fn tools_selector_part_and_home(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given(
    "`fixtures/cad/blank-metric-part.opd` is open and the Home workspace is available in the MCAD Software"
)]
fn tools_selector_saved_part_and_home(world: &mut BddWorld) {
    open_fixture(world, "fixtures/cad/blank-metric-part.opd");
}
