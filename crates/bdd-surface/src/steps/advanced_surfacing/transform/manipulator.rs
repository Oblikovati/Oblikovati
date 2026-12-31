// SPDX-License-Identifier: GPL-2.0-only
//! The universal manipulator and Zero Transforms (#4304). The application has no manipulator and no
//! scale tool, thus these steps fail at the first control that is absent (#4405).

use super::known_patch::{assert_each_cv, cvs, flat_patch, move_surface, turn_surface, turned};
use crate::{
    steps::{
        advanced_surfacing::{
            audit::drawn_panels::{click_place, look_down_at},
            shared::start_named_tool,
            tool_picks::accept,
            tool_windows::{fill_field, open_tool},
        },
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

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

fn scale_surface(world: &mut BddWorld, factor: f64) {
    open_tool(world, "Scale Transform");
    fill_field(world, "Scale", &factor.to_string());
    accept(world);
}

#[given("a surface that has been moved, rotated and scaled")]
fn given_surface_moved_rotated_scaled(world: &mut BddWorld) {
    flat_patch(world, 4, 2.0, SPOT);
    move_surface(world, [10.0, 0.0, 0.0]);
    turn_surface(world, 90.0);
    scale_surface(world, 2.0);
}

#[given(regex = r"^an object scaled by (\d+(?:\.\d+)?)$")]
fn given_object_scaled(world: &mut BddWorld, factor: f64) {
    flat_patch(world, 4, 2.0, SPOT);
    scale_surface(world, factor);
}

#[when(regex = r"^I zero (?:its )?transforms$")]
fn when_zero_transforms(world: &mut BddWorld) {
    start_named_tool(world, "Zero Transforms");
    let (places, _) = cvs(world);
    let count = places.len() as f64;
    let middle = |axis: usize| places.iter().map(|place| place[axis]).sum::<f64>() / count;
    let middle = [middle(0), middle(1), middle(2)];
    look_down_at(world, middle);
    click_place(world, middle);
}

#[then("its transform values are reset and the geometry returns to its untransformed placement")]
fn then_transforms_reset(world: &mut BddWorld) {
    assert_each_cv(world, |start| start);
}

#[then(regex = r"^its scale is (\d+(?:\.\d+)?)$")]
fn then_scale_is(world: &mut BddWorld, factor: f64) {
    assert_each_cv(world, |start| start.map(|part| part * factor));
}
