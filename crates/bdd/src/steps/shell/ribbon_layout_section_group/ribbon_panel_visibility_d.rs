// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon-panel-visibility` part D (#4307).

use super::common::*;
use crate::world::BddWorld;
use cucumber::when;

#[when("the user clicks Shell in the main Modify panel")]
fn shell_selector_start_shell(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}
