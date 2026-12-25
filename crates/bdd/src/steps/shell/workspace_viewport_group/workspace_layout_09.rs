// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `workspace_layout_09` (#4307).

use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::then;

#[then("the browser extends to the status area above the bottom row")]
fn then_wireframe_tabs_browser_reaches_status(_world: &mut BddWorld) {
    expect::not_implemented("the browser extends to the status area above the bottom row");
}
