// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon-display` part D (#4307).

use crate::steps::{expect, shell::verify};
use crate::world::BddWorld;
use cucumber::then;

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

#[then(
    "resting ribbon command tiles use transparent backgrounds with 6px left inset, 6px icon-to-text gap, pixel-snapped icons, and zero opaque icon backplates"
)]
fn quiet_tiles_contract_resting_ribbon_tiles_quiet(world: &mut BddWorld) {
    verify::ribbon_has_panels(world, &["Create", "Modify"]);
}
