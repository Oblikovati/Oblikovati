// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon-panel-visibility` part H (#4307).

use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::then;

#[then("Create and Modify remain visible")]
fn create_modify_visible(world: &mut BddWorld) {
    expect::text_shown(world, &["Create", "Modify"]);
}

#[then("the other compact group buttons remain visible")]
fn other_compact_groups(world: &mut BddWorld) {
    expect::text_shown(world, &["Create"]);
}

#[then("Navigate is unchecked in Show Panels")]
fn navigate_unchecked_in_menu(world: &mut BddWorld) {
    expect::widget_checked(world, &["Navigate"], false);
}
