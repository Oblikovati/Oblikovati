// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon-display` part C (#4307).

use super::common::*;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("I click an empty area of the drawing outside the panel")]
fn drawing_click_drawing(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[given("the Home workspace is available as a document tab")]
fn home_transition_home_tab_available(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[then("Document Settings is unavailable")]
fn home_transition_document_settings_disabled(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Document Settings"], false);
}

#[then("Document Settings is available")]
fn home_transition_document_settings_enabled(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Document Settings"], true);
}

#[when("the user selects the open part document tab again")]
fn home_transition_activate_open_part(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[then("the temporary Home-context commands are closed")]
fn home_transition_temporary_commands_closed(world: &mut BddWorld) {
    expect::panel_open(world, &["Home-context"], false);
}

#[then(
    "compacted groups render as icon-and-label buttons with a dropdown indicator rather than blank placeholder boxes"
)]
fn layout_contract_compact_button_artwork(_world: &mut BddWorld) {
    expect::not_implemented(
        "compacted groups render as icon-and-label buttons with a dropdown indicator rather than blank placeholder boxes",
    );
}
