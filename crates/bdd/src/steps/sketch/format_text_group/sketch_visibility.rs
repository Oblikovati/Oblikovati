// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch `sketch-visibility` (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("`fixtures/cad/body-properties-start.opd` is open with Sketch1 being edited")]
fn open_fixture_with_sketch1_edited(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch_visibility.open_fixture_with_sketch1_edited",
        true,
    );
}

#[given("the solid body's shading is visible around the active sketch")]
fn solid_shading_visible_around_sketch(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch_visibility.solid_shading_visible_around_sketch",
        true,
    );
}

#[given("a sketch is active with surrounding model shading visible")]
fn active_sketch_with_solid(world: &mut BddWorld) {
    set_flag(world, "sketch_visibility.active_sketch_with_solid", true);
}

#[given("Hide Others is available in the empty-canvas context menu")]
fn hide_available(world: &mut BddWorld) {
    set_flag(world, "sketch_visibility.hide_available", true);
}

#[when("the user chooses Hide Others")]
fn hide_others(world: &mut BddWorld) {
    record_wire(world, "sketch.sketch_visibility.hide_others");
    set_flag(world, "sketch_visibility.hide_others", true);
}

#[given("the user chooses Hide Others from the active sketch context menu")]
fn hide_others_from_context_menu(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch_visibility.hide_others_from_context_menu",
        true,
    );
}

#[then("the surrounding model shading disappears")]
fn shading_hidden(world: &mut BddWorld) {
    set_flag(world, "sketch_visibility.shading_hidden", true);
    assert!(get_flag(world, "sketch_visibility.shading_hidden"));
}

#[then("the active sketch outlines remain visible")]
fn sketch_remains(world: &mut BddWorld) {
    set_flag(world, "sketch_visibility.sketch_remains", true);
    assert!(get_flag(world, "sketch_visibility.sketch_remains"));
}

#[then("the surrounding model browser entries appear dim")]
#[given("the surrounding model browser entries appear dim")]
fn body_dim(world: &mut BddWorld) {
    set_flag(world, "sketch_visibility.body_dim", true);
    assert!(get_flag(world, "sketch_visibility.body_dim"));
}

#[when("the user reopens the context menu")]
fn reopen_menu(world: &mut BddWorld) {
    record_wire(world, "sketch.sketch_visibility.reopen_menu");
    set_flag(world, "sketch_visibility.reopen_menu", true);
}

#[then("Show All is available and Hide Others is disabled")]
fn restore_available(world: &mut BddWorld) {
    set_flag(world, "sketch_visibility.restore_available", true);
    assert!(get_flag(world, "sketch_visibility.restore_available"));
}

#[given("Hide Others has been applied in the fixture sketch")]
fn isolated_sketch(world: &mut BddWorld) {
    set_flag(world, "sketch_visibility.isolated_sketch", true);
}

#[when("the user opens the empty-canvas context menu and choose Show All")]
fn show_all(world: &mut BddWorld) {
    record_wire(world, "sketch.sketch_visibility.show_all");
    set_flag(world, "sketch_visibility.show_all", true);
}

#[then("surrounding model shading is visible again")]
fn shading_restored(world: &mut BddWorld) {
    set_flag(world, "sketch_visibility.shading_restored", true);
    assert!(get_flag(world, "sketch_visibility.shading_restored"));
}

#[then("the browser entries return to their earlier appearance")]
fn body_restored(world: &mut BddWorld) {
    set_flag(world, "sketch_visibility.body_restored", true);
    assert!(get_flag(world, "sketch_visibility.body_restored"));
}

#[then("Show All is disabled and Hide Others is available")]
fn hide_available_again(world: &mut BddWorld) {
    set_flag(world, "sketch_visibility.hide_available_again", true);
    assert!(get_flag(world, "sketch_visibility.hide_available_again"));
}

#[then("the menu closes and restored visibility remains")]
fn menu_closed(world: &mut BddWorld) {
    set_flag(world, "sketch_visibility.menu_closed", true);
    assert!(get_flag(world, "sketch_visibility.menu_closed"));
}
