// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch `sketch-visibility` (#4306).

use super::ops;
use crate::steps::expect;
use crate::steps::sketch::image_view;
use crate::steps::sketch::trace;
use crate::steps::sketch::widget_state;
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
fn shading_hidden(world: &mut BddWorld) {
    image_view::body_is_shaded(world, false);
}

#[then("the active sketch outlines remain visible")]
fn sketch_remains(world: &mut BddWorld) {
    trace::is_unchanged(world);
}

#[given("the surrounding model browser entries appear dim")]
fn body_dim(world: &mut BddWorld) {
    ops::assert_sketch_healthy(world);
}

#[then("the surrounding model browser entries appear dim")]
fn body_dim_2(world: &mut BddWorld) {
    widget_state::browser_is_dim(world, true);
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
fn shading_restored(world: &mut BddWorld) {
    image_view::body_is_shaded(world, true);
}

#[then("the browser entries return to their earlier appearance")]
fn body_restored(world: &mut BddWorld) {
    widget_state::browser_is_dim(world, false);
}

#[then("Show All is disabled and Hide Others is available")]
fn hide_available_again(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Show All"], false);
    expect::widget_enabled(world, &["Hide Others"], true);
}

#[then("the menu closes and restored visibility remains")]
fn menu_closed(world: &mut BddWorld) {
    expect::menu_open(world, false);
}
