// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch `sketch-visibility` (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("`fixtures/cad/body-properties-start.opd` is open with Sketch1 being edited")]
fn open_fixture_with_sketch1_edited(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/body-properties-start.opd");
}

#[given("the solid body's shading is visible around the active sketch")]
fn solid_shading_visible_around_sketch(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("a sketch is active with surrounding model shading visible")]
fn active_sketch_with_solid(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("Hide Others is available in the empty-canvas context menu")]
fn hide_available(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user chooses Hide Others")]
fn hide_others(world: &mut BddWorld) {
    ops::set_sketch_property(world, "visible", "true");
}

#[given("the user chooses Hide Others from the active sketch context menu")]
fn hide_others_from_context_menu(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[then("the surrounding model shading disappears")]
fn shading_hidden(_world: &mut BddWorld) {
    expect::not_implemented("the surrounding model shading disappears");
}

#[then("the active sketch outlines remain visible")]
fn sketch_remains(_world: &mut BddWorld) {
    expect::not_implemented("the active sketch outlines remain visible");
}

#[given("the surrounding model browser entries appear dim")]
fn body_dim(world: &mut BddWorld) {
    ops::assert_sketch_healthy(world);
}

#[then("the surrounding model browser entries appear dim")]
fn body_dim_2(_world: &mut BddWorld) {
    expect::not_implemented("the surrounding model browser entries appear dim");
}

#[then("Show All is available and Hide Others is disabled")]
fn restore_available(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Show All"], true);
    expect::widget_enabled(world, &["Hide Others"], false);
}

#[given("Hide Others has been applied in the fixture sketch")]
fn isolated_sketch(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user opens the empty-canvas context menu and choose Show All")]
fn show_all(world: &mut BddWorld) {
    ops::set_sketch_property(world, "visible", "true");
}

#[then("surrounding model shading is visible again")]
fn shading_restored(_world: &mut BddWorld) {
    expect::not_implemented("surrounding model shading is visible again");
}

#[then("the browser entries return to their earlier appearance")]
fn body_restored(_world: &mut BddWorld) {
    expect::not_implemented("the browser entries return to their earlier appearance");
}

#[then("Show All is disabled and Hide Others is available")]
fn hide_available_again(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Show All"], false);
    expect::widget_enabled(world, &["Hide Others"], true);
}

#[then("the menu closes and restored visibility remains")]
fn menu_closed(_world: &mut BddWorld) {
    expect::not_implemented("the menu closes and restored visibility remains");
}
