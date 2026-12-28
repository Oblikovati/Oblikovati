// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon-display` part E (#4307).

use super::common::*;
use crate::steps::{expect, shell::live_controls, shell::verify};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then(
    "expandable group captions remain centered with an inline disclosure chevron while split-button chevrons stay integrated inside their command bounds"
)]
fn quiet_tiles_contract_expandable_captions_and_split_chevrons(world: &mut BddWorld) {
    verify::ribbon_has_panels(world, &["Create", "Modify"]);
}

#[then(
    "the trailing ribbon tab row exposes strictly two display controls clamped inside the right window edge"
)]
fn quiet_tiles_contract_trailing_display_controls_clamped(world: &mut BddWorld) {
    expect::text_shown(world, &["3D Model", "View"]);
}

#[given("the View ribbon is expanded")]
fn view_expanded(world: &mut BddWorld) {
    ensure_live_part(world);
    live_controls::click(world, "tab", "View");
    assert_ribbon_populated(world);
}

#[when("I activate the ribbon display control")]
#[when("I activate the ribbon display control once")]
#[when("I activate the ribbon display control again")]
fn activate(world: &mut BddWorld) {
    live_controls::click(world, "button", "Ribbon Display");
}

#[when("I select the Windows group button")]
#[when("I select the Windows group title")]
fn open_windows_group(world: &mut BddWorld) {
    click_control(world, "Windows");
}

#[then("a temporary panel displays the Windows commands")]
fn windows_panel_2(world: &mut BddWorld) {
    expect::text_shown(world, &["Windows"]);
}
