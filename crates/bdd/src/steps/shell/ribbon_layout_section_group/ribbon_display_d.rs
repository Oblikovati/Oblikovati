// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon-display` part D (#4307).

use super::common::*;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user selects Done in the Measure panel")]
fn measure_finish_measure(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("Minimize to Panel Titles, Minimize to Panel Buttons and Cycle Through All are listed")]
fn mode_policy_other_policies_listed(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &[
            "Minimize to Panel Titles",
            "Minimize to Panel Buttons",
            "Cycle Through All",
        ],
    );
}

#[given("a part document is open in the MCAD Software at a wide desktop width")]
fn quiet_tiles_contract_part_open_wide(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[then(
    "resting ribbon command tiles use transparent backgrounds with 6px left inset, 6px icon-to-text gap, pixel-snapped icons, and zero opaque icon backplates"
)]
fn quiet_tiles_contract_resting_ribbon_tiles_quiet(_world: &mut BddWorld) {
    expect::not_implemented(
        "resting ribbon command tiles use transparent backgrounds with 6px left inset, 6px icon-to-text gap, pixel-snapped icons, and zero opaque icon backplates",
    );
}
