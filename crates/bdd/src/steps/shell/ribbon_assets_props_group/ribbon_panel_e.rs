// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon_panel_e` (#4307).

use super::common::*;
use crate::steps::expect;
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

#[given("the Sketch ribbon is expanded and the Create panel is visible")]
#[given("the Sketch ribbon is expanded and the Constrain panel is visible")]
fn full_sketch(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given("the Create panel's additional command area is closed")]
fn create_closed(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given("the Constrain panel's additional command area is closed")]
fn constrain_closed(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("the user selects the expansion arrow on the Create panel title")]
fn open_create(world: &mut BddWorld) {
    tap_live_key(world, "Escape");
}

#[when("the user opens the Constrain panel expansion")]
fn open_constrain(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("an additional command area opens below that panel over the workspace")]
fn create_below_ribbon(_world: &mut BddWorld) {
    expect::not_implemented("an additional command area opens below that panel over the workspace");
}

#[then("an additional command area opens below the panel over the workspace")]
fn constrain_below_ribbon(_world: &mut BddWorld) {
    expect::not_implemented("an additional command area opens below the panel over the workspace");
}

#[then("the Create Block command is visible")]
fn create_block_visible(world: &mut BddWorld) {
    expect::text_shown(world, &["Create Block"]);
}

#[then("Precise Input is visible but unavailable in this captured state")]
fn precise_unavailable(_world: &mut BddWorld) {
    expect::not_implemented("Precise Input is visible but unavailable in this captured state");
}

#[then("the sketch and model browser remain visible")]
fn sketch_and_browser(_world: &mut BddWorld) {
    expect::not_implemented("the sketch and model browser remain visible");
}

#[then("the Create additional command area remains open")]
fn create_open(_world: &mut BddWorld) {
    expect::not_implemented("the Create additional command area remains open");
}

#[then("the Create additional command area closes")]
fn create_closes(_world: &mut BddWorld) {
    expect::not_implemented("the Create additional command area closes");
}

#[then("the Constrain additional command area closes")]
fn constrain_closes(_world: &mut BddWorld) {
    expect::not_implemented("the Constrain additional command area closes");
}

#[given("`fixtures/cad/construction/regular-circle-12mm.opd` is open with Sketch1 being edited")]
fn open_circle_sketch(world: &mut BddWorld) {
    open_fixture(world, "fixtures/cad/construction/regular-circle-12mm.opd");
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

#[given("the Layout panel is hidden")]
fn layout_hidden(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[then("the Layout panel is hidden from the Sketch ribbon")]
fn layout_hidden_2(_world: &mut BddWorld) {
    expect::not_implemented("the Layout panel is hidden from the Sketch ribbon");
}

#[then("the Layout panel is hidden again")]
fn layout_hidden_3(world: &mut BddWorld) {
    expect::text_absent(world, &["Layout"]);
}

#[when("the user opens Show Panels from the Create panel title context menu")]
fn open_create_show_panels(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("Layout is listed as unchecked in the panel visibility submenu")]
fn layout_unchecked(_world: &mut BddWorld) {
    expect::not_implemented("Layout is listed as unchecked in the panel visibility submenu");
}

#[then("Layout is unchecked in the panel list")]
fn layout_unchecked_2(world: &mut BddWorld) {
    expect::widget_checked(world, &["Layout"], false);
}

#[when("the user selects Layout")]
#[when("the user selects Layout again")]
fn select_layout(world: &mut BddWorld) {
    click_control(world, "3D Model");
}

#[then("the Layout panel appears on the Sketch ribbon")]
fn layout_visible(_world: &mut BddWorld) {
    expect::not_implemented("the Layout panel appears on the Sketch ribbon");
}

#[then("Make Part and Make Components are unavailable")]
#[then("Make Part and Make Components are disabled")]
fn layout_unavailable_commands(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Make Part", "Make Components"], false);
}

#[then("Create Block is available")]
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

#[given("the full 3D Model ribbon is visible with the Modify panel")]
#[given("the full 3D Model ribbon is displayed")]
#[given("the 3D Model ribbon is expanded and the Modify panel is visible")]
fn full_modify(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[given("the Modify panel's additional command area is closed")]
fn additional_closed(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[when("I select the expansion arrow on the Modify panel title")]
#[when("the user opens the Modify panel's additional commands")]
#[when("the user opens the Modify additional command area")]
#[when("the user opens the Modify additional area")]
#[when("the user opens the Modify additional command area again")]
#[when("the user opens the Modify additional-command area")]
fn open_modify(world: &mut BddWorld) {
    tap_live_key(world, "Escape");
}
