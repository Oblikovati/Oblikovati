// SPDX-License-Identifier: GPL-2.0-only
//! Extrusions with an end at a body, a flipped cut, some regions, and a symmetric taper
//! (#4305, #4432).

use super::extrude_ops::{
    DIRECTION, TAPER, accept_new, body_ends_at, change_boolean, ends_at, frustum_cm3, keep_volume,
    newest_feature, one_solid, open_drawn, reopen, volume_before,
};
use crate::{
    steps::{
        expect,
        part::{
            drawn_part::{base_sketch, circle, extrude, level_sketch, rectangle},
            panel,
            patterns_work_group::ops::{body_volume_cm3, model_tree},
            preview_view,
            shared_fixtures::new_part,
            solid_pick,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use serde_json::json;
use std::f64::consts::PI;

/// The block, the square in it, and the depth of the flipped cut (cm).
const BLOCK_CM: [f64; 3] = [4.0, 4.0, 2.0];
const SQUARE_CM: [f64; 2] = [2.0, 2.0];
const DEPTH_CM: f64 = 1.0;
/// The outer loop, and the inner loops at 10 mm to the left and to the right (cm).
const OUTER_CM: [f64; 2] = [4.0, 3.0];
const LEFT_RADIUS_CM: f64 = 0.5;
const RIGHT_RADIUS_CM: f64 = 0.4;
/// The profile of the symmetric extrusion (cm).
const PLATE_CM: [f64; 2] = [3.0, 2.0];

/// A rectangle about the origin; the sizes are in cm.
fn centered(world: &BddWorld, sketch: i64, [wide, high]: [f64; 2]) {
    let (x, y) = (wide * 5.0, high * 5.0);
    rectangle(world, sketch, [-x, -y, x, y]);
}

#[given("a part with two bodies and a sketch profile that points from one body toward the other")]
fn given_part_with_two_bodies_and_sketch(world: &mut BddWorld) {
    new_part(world);
    for height in [0.0, 30.0] {
        let sketch = level_sketch(world, height);
        centered(world, sketch, [2.0, 2.0]);
        extrude(
            world,
            sketch,
            json!({ "distance": "10 mm", "operation": "new" }),
        );
    }
    let profile = level_sketch(world, 10.0);
    circle(world, profile, [0.0, 0.0], 4.0);
    world.sketch.active_sketch_index = Some(profile);
}

#[when("the user starts Extrude and chooses the To body termination with the second body selected")]
fn when_extrude_up_to_second_body(world: &mut BddWorld) {
    open_drawn(world);
    change_boolean(world, "New Solid");
    panel::choose(world, "Extent", "To Body");
    panel::pick_bodies(world, "End Body", &[1]);
}

#[then("the preview ends on the surface of the selected body")]
fn then_assert_up_to_body_preview(world: &mut BddWorld) {
    preview_view::shown_on_a_side(world);
    expect::widget_enabled(world, &["OK"], true);
}

#[then("accepting creates the feature and the model reports healthy")]
fn then_accept_up_to_body_and_check_healthy(world: &mut BddWorld) {
    accept_new(world);
    expect::solid_count(world, 3);
    body_ends_at(world, 2, 1.0, 3.0);
    panel::same_volume(body_volume_cm3(world, 2), PI * 0.16 * 2.0);
    let feature = newest_feature(world);
    reopen(world, &feature);
    panel::choice_is(world, "Extent", "To Body");
    panel::cancel_open(world);
}

#[given("a solid and a sketch with one closed profile that lies inside the solid footprint")]
fn given_solid_and_interior_profile(world: &mut BddWorld) {
    new_part(world);
    let block = base_sketch(world);
    centered(world, block, [BLOCK_CM[0], BLOCK_CM[1]]);
    extrude(world, block, json!({ "distance": "20 mm" }));
    let profile = level_sketch(world, BLOCK_CM[2] * 10.0);
    centered(world, profile, SQUARE_CM);
    world.sketch.active_sketch_index = Some(profile);
    keep_volume(world);
}

#[when(
    "the user starts a Cut extrusion, turns on Flip side to cut, and sets a 10 mm depth with a 20 degree taper"
)]
fn when_start_flip_side_cut_with_taper(world: &mut BddWorld) {
    open_drawn(world);
    change_boolean(world, "Cut");
    panel::press(world, "Flip Side to Cut", "check box");
    panel::enter(world, "Distance", "10 mm");
    panel::enter(world, TAPER, "20 deg");
}

#[then(
    "the preview removes the material outside the profile within the depth and keeps the material inside"
)]
fn then_assert_flip_side_cut_preview(world: &mut BddWorld) {
    preview_view::shown_on_a_side(world);
    expect::widget_enabled(world, &["OK"], true);
}

#[then("accepting reduces the part volume by the outside region only")]
fn then_accept_flip_side_cut_check_volume(world: &mut BddWorld) {
    accept_new(world);
    let kept = frustum_cm3(SQUARE_CM, DEPTH_CM, 20.0);
    let removed = BLOCK_CM[0] * BLOCK_CM[1] * DEPTH_CM - kept;
    one_solid(world, volume_before(world) - removed);
}

#[given("a sketch with an outer loop and two inner loops that form three closed regions")]
fn given_sketch_three_closed_regions(world: &mut BddWorld) {
    new_part(world);
    let sketch = base_sketch(world);
    centered(world, sketch, OUTER_CM);
    circle(world, sketch, [-10.0, 0.0], LEFT_RADIUS_CM * 10.0);
    circle(world, sketch, [10.0, 0.0], RIGHT_RADIUS_CM * 10.0);
}

#[when("the user starts Extrude and picks only the outer region and one inner region")]
fn when_extrude_pick_outer_and_one_inner(world: &mut BddWorld) {
    panel::open(world, "Create.Extrude", "Extrude");
    panel::make_empty(world, "Profiles");
    panel::press(world, "Profiles", "button");
    // A place near the upper border of the outer loop, and one in the left circle.
    solid_pick::click_space(world, [-1.0, 1.0, 0.0]);
    panel::field_holds(world, "Profiles", "1");
    solid_pick::click_space(world, [-1.2, 0.2, 0.0]);
}

#[then("Profiles shows 2 Profiles and the third region is not extruded")]
fn then_assert_two_profiles_third_excluded(world: &mut BddWorld) {
    panel::field_holds(world, "Profiles", "2");
    preview_view::shown_on_a_side(world);
}

#[then("accepting creates one feature, not one per region")]
fn then_accept_single_feature_for_two_profiles(world: &mut BddWorld) {
    accept_new(world);
    let count = model_tree(world).features.unwrap_or_default().len();
    assert_eq!(count, 1, "expected 1 feature for two profiles, got {count}");
    // The left circle fills its hole again; only the right one stays open.
    let area = OUTER_CM[0] * OUTER_CM[1] - PI * RIGHT_RADIUS_CM.powi(2);
    let client = world.client().expect("wire client");
    let bodies = client.body().list(&Default::default()).expect("body.list");
    let bodies = bodies.bodies.unwrap_or_default();
    let volumes = bodies.iter().map(|body| body_volume_cm3(world, body.index));
    panel::same_volume(volumes.sum(), area);
}

#[given("a sketch with one closed profile on the XY plane")]
fn given_sketch_closed_profile_on_xy(world: &mut BddWorld) {
    new_part(world);
    let sketch = base_sketch(world);
    centered(world, sketch, PLATE_CM);
    world.sketch.active_sketch_index = Some(sketch);
}

#[when(
    "the user starts Extrude, sets Direction to Symmetric with a total distance of 19.4 mm, and enters a taper of 4 degrees"
)]
fn when_start_symmetric_tapered_extrude(world: &mut BddWorld) {
    open_drawn(world);
    panel::choose(world, DIRECTION, "Symmetric");
    panel::enter(world, "Distance", "19.4 mm");
    panel::enter(world, TAPER, "4 deg");
    // A positive taper leans outward (extrusion-07), and these walls must lean inward.
    panel::press(world, "Reverse Taper", "button");
    panel::field_holds(world, TAPER, "-4 deg");
}

#[then(
    "the preview extends 9.7 mm to each side of the sketch plane with both walls leaning inward by 4 degrees"
)]
fn then_assert_symmetric_tapered_preview(world: &mut BddWorld) {
    preview_view::shown_on_a_side(world);
    expect::widget_enabled(world, &["OK"], true);
}

#[then("accepting creates one feature whose volume equals the volume of the two tapered halves")]
fn then_accept_symmetric_tapered_and_check_volume(world: &mut BddWorld) {
    accept_new(world);
    ends_at(world, -0.97, 0.97);
    one_solid(world, 2.0 * frustum_cm3(PLATE_CM, 0.97, -4.0));
}
