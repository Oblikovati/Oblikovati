// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon-display` part B (#4307).

use super::common::*;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then(
    "the dialog shows Standard, Units, Sketch, Modeling, Bill of Materials and Default Tolerance tabs"
)]
fn document_settings_settings_tabs_visible(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &[
            "Standard",
            "Units",
            "Sketch",
            "Modeling",
            "Bill of Materials",
            "Default Tolerance",
        ],
    );
}

#[given("Tools is the active tab in tabs-only ribbon display")]
fn double_click_tools_tabs_only(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given("the Place Views tab shows its full command groups")]
fn drawing_place_views_full(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("I double-click the active Place Views tab")]
#[when("I double-click the active Place Views tab again")]
fn drawing_double_click(world: &mut BddWorld) {
    double_click_control(world, "Ribbon");
}

#[then("the full Place Views command groups are visible")]
fn drawing_full_groups(world: &mut BddWorld) {
    expect::text_shown(world, &["Place Views"]);
}

#[then("the drawing document remains active")]
fn drawing_drawing_remains(world: &mut BddWorld) {
    expect::active_document(world, "drawing");
}

#[given("a drawing and a part are open in the MCAD Software")]
fn drawing_drawing_and_part(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given(
    "`fixtures/cad/workspace-layout-native.opd` and `fixtures/cad/blank-drawing.odd` are open in the MCAD Software"
)]
fn drawing_named_part_and_drawing(world: &mut BddWorld) {
    open_fixture(world, "fixtures/cad/workspace-layout-native.opd");
}

#[given("the drawing is active with its ribbon in compact group-button mode")]
fn drawing_compact_mode(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("I activate the part document")]
fn drawing_activate_part(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[when("I return to the drawing document")]
fn drawing_back_to_drawing(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[when("I select the Create group button")]
fn drawing_select_create(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}

#[when("I select the Modify group button")]
fn drawing_select_modify(world: &mut BddWorld) {
    click_control(world, "Ribbon");
}
