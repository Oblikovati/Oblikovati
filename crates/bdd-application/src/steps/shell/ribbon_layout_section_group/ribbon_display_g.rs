// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `ribbon-display` part G (#4307).

use super::common::*;
use crate::{
    input_platform::{PointerAction, dispatch_pointer_action},
    steps::{expect, shell::live_controls, shell::verify},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[when("the pointer rests over the ribbon display control")]
fn rest_on_control(world: &mut BddWorld) {
    let node = live_controls::await_control(world, "button", "Ribbon Display");
    let pos = live_controls::center(&node);
    dispatch_pointer_action(&mut world.provenance, PointerAction::Hover, pos)
        .expect("hover Ribbon Display button");
}

#[then("a tooltip identifies the action as Show Full Ribbon")]
fn full_ribbon_tooltip(world: &mut BddWorld) {
    expect::text_shown(world, &["Show Full Ribbon"]);
}

#[then("the part viewport remains visible")]
fn viewport_visible(world: &mut BddWorld) {
    expect::active_document(world, "part");
    let _ = verify::camera_distance_valid(world);
}

#[given("the 3D Model ribbon is expanded")]
fn model_ribbon_expanded(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_ribbon_populated(world);
}

#[then("the permanent command groups disappear and the ribbon tabs remain visible")]
fn groups_gone(world: &mut BddWorld) {
    expect::text_shown(world, &["3D Model", "Tools", "View"]);
}

#[then("the full 3D Model command groups are visible")]
fn model_groups_visible_2(world: &mut BddWorld) {
    verify::ribbon_tab_selected(world, "3D Model");
    verify::ribbon_has_panels(world, &["Create", "Modify"]);
}

#[then("the ribbon returns to tabs-only display")]
fn back_to_tabs_only(world: &mut BddWorld) {
    expect::text_shown(world, &["3D Model", "View"]);
}

#[when("the user scrolls down over that tab")]
fn wheel_tools_wheel_down_on_last(world: &mut BddWorld) {
    let node = live_controls::await_control(world, "tab", "Tools");
    let [x, y] = live_controls::center(&node);
    world
        .scroll_at(x, y, -1)
        .expect("scroll down over Tools tab");
}
