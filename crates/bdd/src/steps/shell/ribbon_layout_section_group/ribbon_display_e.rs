// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon-display` part E (#4307).

use super::common::*;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then(
    "expandable group captions remain centered with an inline disclosure chevron while split-button chevrons stay integrated inside their command bounds"
)]
fn quiet_tiles_contract_expandable_captions_and_split_chevrons(_world: &mut BddWorld) {
    expect::not_implemented(
        "expandable group captions remain centered with an inline disclosure chevron while split-button chevrons stay integrated inside their command bounds",
    );
}

#[then(
    "the trailing ribbon tab row exposes strictly two display controls clamped inside the right window edge"
)]
fn quiet_tiles_contract_trailing_display_controls_clamped(_world: &mut BddWorld) {
    expect::not_implemented(
        "the trailing ribbon tab row exposes strictly two display controls clamped inside the right window edge",
    );
}

#[given("the View ribbon is expanded")]
fn view_expanded(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("I activate the ribbon display control")]
#[when("I activate the ribbon display control once")]
#[when("I activate the ribbon display control again")]
fn activate(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[when("I select the Windows group button")]
#[when("I select the Windows group title")]
fn open_windows_group(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("a temporary panel displays the Windows commands")]
fn windows_panel_2(world: &mut BddWorld) {
    expect::text_shown(world, &["Windows"]);
}
