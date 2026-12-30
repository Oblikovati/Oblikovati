// SPDX-License-Identifier: GPL-2.0-only
//! An extrusion that ends at the next face of a selected body (#4432).

use super::{
    extrude_ops::{DIRECTION, accept_new, body_ends_at, change_boolean, open_with_sketch},
    extrusion_regions::region_center,
};
use crate::{
    steps::{
        expect,
        part::{panel, preview_view, solid_pick},
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

const EXTENT: &str = "Extent";
/// The name of the terminator selector in the panel.
const TERMINATOR: &str = "End Body";
/// The radius of the circle (cm).
const RADIUS_CM: f64 = 0.3;
/// The distance of the sketch from the block (cm).
const GAP_CM: f64 = 1.2;

#[given("the block's near face completely spans the projected circle")]
fn given_near_face_covers_the_circle(world: &mut BddWorld) {
    let [low, high] = solid_pick::body_box(world, 0);
    let center = region_center(world, 1, 0);
    for axis in 0..2 {
        let covers = low[axis] < center[axis] - RADIUS_CM && center[axis] + RADIUS_CM < high[axis];
        assert!(
            covers,
            "axis {axis}: circle at {center:?}, block from {low:?} to {high:?}"
        );
    }
}

#[given("the extrusion direction points from the sketch plane toward that solid")]
fn given_direction_toward_the_block(world: &mut BddWorld) {
    panel::reveal(world, DIRECTION);
    expect::radio_chosen(world, "Default");
    let [low, _] = solid_pick::body_box(world, 0);
    // The sketch is below the block, and its normal points up.
    assert!(low[2].abs() < 1.0e-6, "bottom of the block: {low:?}"); // tol:metric
}

#[when("the user selects To Next and chooses the target solid in the Terminator selector")]
fn when_end_at_next_face_of_the_block(world: &mut BddWorld) {
    change_boolean(world, "New Solid");
    panel::choose(world, EXTENT, "To Next");
    panel::pick_bodies(world, TERMINATOR, &[0]);
}

/// The preview is only an area on the screen, thus make the solid, measure it, and take it back.
#[then("the preview stops at the first eligible face of that solid in the chosen direction")]
fn then_preview_ends_at_the_near_face(world: &mut BddWorld) {
    preview_view::shown_on_a_side(world);
    accept_new(world);
    body_ends_at(world, 1, -GAP_CM, 0.0);
    let client = world.client().expect("wire client");
    client.transactions().undo().expect("transactions.undo");
    expect::solid_count(world, 1);
    open_with_sketch(world, "Sketch2");
    when_end_at_next_face_of_the_block(world);
}

#[when("the user reverses direction away from the only target solid")]
fn when_turn_away_from_the_block(world: &mut BddWorld) {
    panel::choose(world, DIRECTION, "Flipped");
}

#[then("the command has no valid terminator in the new direction and OK is disabled")]
fn then_no_terminator_behind(world: &mut BddWorld) {
    expect::widget_enabled(world, &["OK"], false);
    preview_view::absent(world);
}
