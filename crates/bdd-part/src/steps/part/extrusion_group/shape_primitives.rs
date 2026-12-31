// SPDX-License-Identifier: GPL-2.0-only
//! Box and Cylinder of the Primitives panel: the plane and each point is a real click (#4432).

use super::extrude_ops::TITLE;
use crate::{
    steps::{
        camera_view::Space,
        expect,
        part::{panel, preview_view, solid_pick},
    },
    wait::wait_for,
    world::BddWorld,
};
use cucumber::{given, then, when};
use std::time::Duration;

const SHAPES: [&str; 4] = ["Box", "Cylinder", "Sphere", "Torus"];
/// The view can turn to the plane of a new sketch.
const VIEW_TIME: Duration = Duration::from_secs(10);
/// The center of the shape, and a corner or a point of the circle (cm).
const FOOTPRINT: [Space; 2] = [[0.0; 3], [1.0, 0.6, 0.0]];

#[given("the Primitives panel is visible")]
fn given_primitives_panel(world: &mut BddWorld) {
    // The row changes the setting to its other state, thus a kept window hides the panel in the
    // next scenario (#4405).
    world.shell.isolated_profile = true;
    // A new profile hides this panel, thus the user shows it with the menu of the ribbon.
    let title = world.right_click_widget("Create panel");
    title.expect("the menu of the ribbon");
    for row in ["Show Panels", "Primitives"] {
        world.click_widget(row).expect("click the row of the menu");
    }
    expect::widget_enabled(world, &SHAPES, true);
}

#[when("the user starts Box and defines the rectangular footprint on an origin plane")]
fn when_box_is_drawn(world: &mut BddWorld) {
    draw(world, "Box", ("line", 4));
}

#[when("the user starts Cylinder and defines the circular footprint on an origin plane")]
fn when_cylinder_is_drawn(world: &mut BddWorld) {
    draw(world, "Cylinder", ("circle", 1));
}

fn draw(world: &mut BddWorld, shape: &str, (kind, count): (&str, usize)) {
    world.click_widget(shape).expect("click the primitive");
    expect::status(world, &["Select a plane or a planar face"]);
    let plane = panel::feature_row(world, "XY Plane");
    world.click_at(plane).expect("click the plane");
    expect::widget_enabled(world, &["Finish Sketch"], true);
    wait_for_still_view(world);
    for place in FOOTPRINT {
        solid_pick::click_space(world, place);
    }
    expect::panel_open(world, &[TITLE], true);
    expect::sketch_has(world, kind, count);
}

/// A click before the view stops goes to a different place of the plane.
fn wait_for_still_view(world: &BddWorld) {
    let mut last = None;
    let is_still = wait_for(VIEW_TIME, || {
        let client = world.client().expect("wire client");
        let now = Some(client.view().camera().expect("view.camera"));
        (std::mem::replace(&mut last, now.clone()) == now).then_some(())
    });
    assert!(
        is_still.is_some(),
        "view: expected it to stop, got {last:?}"
    );
}

#[then("the extrusion Properties panel offers solid output and distance controls")]
fn then_solid_and_distance_are_offered(world: &mut BddWorld) {
    panel::field_holds(world, "Profiles", "1");
    panel::field_holds(world, "Distance", "10 mm");
    panel::choice_is(world, "Boolean", "Join");
    preview_view::shown(world);
}

/// Extrude on a profile has this control, but a primitive is always a solid.
#[then("the surface output control is unavailable")]
fn then_no_surface_output(world: &mut BddWorld) {
    expect::text_absent(world, &["Surface Output"]);
}
