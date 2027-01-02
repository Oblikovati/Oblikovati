// SPDX-License-Identifier: GPL-2.0-only
//! The universal manipulator (#4304). The application has no manipulator, thus its steps fail at
//! the first control that is absent (#4405).

use super::known_patch::{assert_each_cv, flat_patch, turned};
use crate::{
    steps::{
        advanced_surfacing::tool_windows::{fill_field, open_tool},
        expect,
    },
    world::BddWorld,
};
use cucumber::{then, when};

const RING: &str = "Rotate Z";
const SPOT: [f64; 3] = [0.0; 3];

/// Pull the ring about Z with its value field, which the manipulator shows during a drag.
fn turn_ring(world: &mut BddWorld, degrees: f64) {
    open_tool(world, "Transform");
    let pressed = world.click_widget(RING);
    pressed.unwrap_or_else(|e| panic!("the ring {RING:?} of the manipulator: {e}"));
    fill_field(world, RING, &format!("{degrees} deg"));
}

#[when("I activate Transform and drag the rotation ring about Z")]
fn when_activate_transform_drag_z_ring(world: &mut BddWorld) {
    turn_ring(world, 30.0);
}

#[then("the surface rotates about Z and the manipulator reports the angle")]
fn then_ring_turned_and_reported(world: &mut BddWorld) {
    expect::text_shown(world, &["30"]);
    assert_each_cv(world, |start| turned(start, 30.0));
}

/// The scenario has no start text for its object, thus this step makes it.
#[when(regex = r"^I drag the Z ring (\d+(?:\.\d+)?) degrees$")]
fn when_drag_z_ring_deg(world: &mut BddWorld, degrees: f64) {
    flat_patch(world, 4, 2.0, SPOT);
    turn_ring(world, degrees);
}

#[then(regex = r"^the picked object rotates (\d+(?:\.\d+)?) degrees about Z$")]
fn then_object_rotates(world: &mut BddWorld, degrees: f64) {
    assert_each_cv(world, |start| turned(start, degrees));
}
