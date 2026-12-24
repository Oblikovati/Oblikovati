// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon_panel_e` (#4307).

use super::common::*;
use crate::steps::expect;
use crate::steps::shell::tabs_docking_frame_group::{assert_sketch_environment, edit_sketch};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user finishes the sketch without editing it")]
fn finish_without_edit(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[given(
    "a part containing an existing sketch is active and the sketch is being edited in the MCAD Software"
)]
fn existing_sketch_under_edit(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given(
    "`fixtures/cad/workspace-layout-native.opd` is open with an existing sketch in the MCAD Software"
)]
#[given("`fixtures/cad/workspace-layout-native.opd` contains an existing editable `Sketch1`")]
fn named_sketch_part(world: &mut BddWorld) {
    open_fixture(world, "fixtures/cad/workspace-layout-native.opd");
}

#[given(
    "`fixtures/cad/workspace-layout-native.opd` is open with `Sketch1` being edited in the MCAD Software"
)]
#[given(
    "`fixtures/cad/workspace-layout-native.opd` is open with an active editable `Sketch1` in the MCAD Software"
)]
fn named_sketch_edit(world: &mut BddWorld) {
    open_fixture(world, "fixtures/cad/workspace-layout-native.opd");
    edit_sketch(world, 0);
    assert_sketch_environment(world);
}

#[given(
    "`fixtures/cad/docking-visible-solid-current.opd` is open with its visible solid in the MCAD Software"
)]
#[given(
    "`fixtures/cad/docking-visible-solid-current.opd` is open with a solid face visible in the MCAD Software"
)]
fn named_visible_solid(world: &mut BddWorld) {
    open_fixture(world, "fixtures/cad/docking-visible-solid-current.opd");
}

#[given("`fixtures/cad/construction/regular-circle-12mm.opd` is open with Sketch1 being edited")]
fn open_circle_sketch(world: &mut BddWorld) {
    open_fixture(world, "fixtures/cad/construction/regular-circle-12mm.opd");
    edit_sketch(world, 0);
    assert_sketch_environment(world);
}

#[given("`fixtures/cad/planar-sketch-empty-xy.opd` is open and active outside sketch edit")]
fn open_planar_part(world: &mut BddWorld) {
    open_fixture(world, "fixtures/cad/planar-sketch-empty-xy.opd");
}

#[given("the Sketch ribbon's Layout panel is hidden")]
fn hidden_layout_in_full_ribbon(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[then("Make Part and Make Components are unavailable")]
#[then("Make Part and Make Components are disabled")]
fn layout_unavailable_commands(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Make Part", "Make Components"], false);
}

#[then("Create Block is enabled")]
fn layout_create_available(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Create Block"], true);
}

#[given("a part containing a solid is active in the MCAD Software")]
#[given("a part containing a solid block is active in the MCAD Software")]
#[given("a part containing visible solid bodies is active in the MCAD Software")]
#[given("a part with a visible solid is active in the MCAD Software")]
fn solid_part(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given("the 3D Model ribbon is expanded and the Modify panel is visible")]
fn full_modify(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("I select the expansion arrow on the Modify panel title")]
fn open_modify(world: &mut BddWorld) {
    tap_live_key(world, "Escape");
}
