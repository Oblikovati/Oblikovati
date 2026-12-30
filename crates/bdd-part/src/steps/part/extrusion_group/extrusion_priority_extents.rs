// SPDX-License-Identifier: GPL-2.0-only
//! Extrusions with an end at a face for one side or for the two sides (#4305, #4432).

use super::extrude_ops::{
    DIRECTION, accept_new, change_boolean, ends_at, keep_volume, one_solid, open_drawn, pick_face,
    volume_before,
};
use crate::{
    steps::{
        expect,
        part::{
            drawn_part::{
                Y, Z, arc, base_sketch, circle, extrude, faces_of_kind, level_sketch, line,
                rectangle, region, sketch_on,
            },
            panel,
            patterns_work_group::ops::body_volume_cm3,
            preview_view,
            shared_fixtures::new_part,
        },
        shell::workspace_viewport_group::common::set_view_orientation,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::types::{ISO_TOP_LEFT_VIEW_ORIENTATION, ISO_TOP_RIGHT_VIEW_ORIENTATION};
use serde_json::json;
use std::f64::consts::PI;

/// The radius of the two walls of the opening (mm).
const WALL_RADIUS: f64 = 12.0;
/// Half of the angle of each wall, seen from the axis.
const HALF_ANGLE: f64 = PI / 6.0;
/// The profile between the walls, across the axis and along it (mm). A narrow profile meets a
/// curved wall at almost one distance.
const STRIP: [f64; 2] = [0.4, 4.0];
/// The share that the scenario gives for the volume.
const STATED_SHARE: f64 = 1.0e-4; // tol:volume
/// The cylinder that ends the extrusion, and half of the width and height of the profile (cm).
const ROUND_CM: f64 = 2.0;
const HALF_PROFILE_CM: [f64; 2] = [0.5, 0.4];
/// The distance of the sketch from the axis of the cylinder (cm).
const FAR_CM: f64 = 4.0;

#[given("a solid whose two opposite sides are cylindrical faces about the same axis")]
fn given_solid_two_opposite_cylindrical_faces(world: &mut BddWorld) {
    new_part(world);
    let sketch = base_sketch(world);
    rectangle(world, sketch, [-20.0, -20.0, 20.0, 20.0]);
    let (x, y) = (
        WALL_RADIUS * HALF_ANGLE.cos(),
        WALL_RADIUS * HALF_ANGLE.sin(),
    );
    arc(world, sketch, [0.0, 0.0], [[x, -y], [x, y]]);
    arc(world, sketch, [0.0, 0.0], [[-x, y], [-x, -y]]);
    line(world, sketch, [[x, y], [-x, y]]);
    line(world, sketch, [[-x, -y], [x, -y]]);
    // Two sectors of the circle, and the two triangles between them.
    let opening = 2.0 * WALL_RADIUS.powi(2) * HALF_ANGLE + 2.0 * x * y;
    let frame = region(world, sketch, (1600.0 - opening) / 100.0);
    extrude(
        world,
        sketch,
        json!({ "profileIndex": frame, "distance": "8 mm" }),
    );
    keep_volume(world);
}

#[given("a sketch on the plane midway between them contains a closed profile")]
fn given_sketch_midway_between_cylinders(world: &mut BddWorld) {
    let sketch = sketch_on(world, [0.0, 0.0, 4.0], Y, Z);
    let [wide, high] = STRIP.map(|size| size / 2.0);
    rectangle(world, sketch, [-wide, -high, wide, high]);
    world.sketch.active_sketch_index = Some(sketch);
}

#[when(
    "the user starts Extrude, sets Direction to Asymmetric, and chooses the To termination for both Distance A and Distance B"
)]
fn when_start_asymmetric_to_to(world: &mut BddWorld) {
    open_drawn(world);
    change_boolean(world, "Join");
    panel::choose(world, DIRECTION, "Asymmetric");
    panel::choose(world, "Extent", "To Face");
    panel::choose(world, "Extent B", "To Face");
}

#[when("the user selects one cylindrical face for each distance")]
fn when_select_both_cylindrical_faces(world: &mut BddWorld) {
    let mut walls = faces_of_kind(world, 0, "cylinder");
    assert_eq!(walls.len(), 2, "walls of the opening");
    let is_right =
        |key: &String| crate::steps::part::solid_pick::face_middle(world, 0, key)[0] > 0.0;
    walls.sort_by_key(|key| !is_right(key));
    // The camera must be on the other side of the opening to see a wall.
    set_view_orientation(world, ISO_TOP_LEFT_VIEW_ORIENTATION);
    pick_face(world, "End Face", &walls[0]);
    set_view_orientation(world, ISO_TOP_RIGHT_VIEW_ORIENTATION);
    pick_face(world, "End Face B", &walls[1]);
}

#[then("the preview extends the profile from the sketch plane to each selected face")]
fn then_assert_asymmetric_to_to_preview(world: &mut BddWorld) {
    preview_view::shown_on_a_side(world);
    expect::widget_enabled(world, &["OK"], true);
}

#[then(
    "accepting creates a Join whose volume equals the profile area times the two distances to the faces, within 0.01 percent"
)]
fn then_accept_asymmetric_to_to_and_check_volume(world: &mut BddWorld) {
    accept_new(world);
    expect::solid_count(world, 1);
    let added = body_volume_cm3(world, 0) - volume_before(world);
    let expected = STRIP[0] * STRIP[1] * 2.0 * WALL_RADIUS / 1000.0;
    assert!(
        (added - expected).abs() < STATED_SHARE * expected,
        "added volume: expected {expected} cm3, got {added} cm3"
    );
}

#[given(
    "a solid with a planar face and a sketch whose closed profile lies between the face and the sketch plane"
)]
fn given_solid_planar_face_and_sketch(world: &mut BddWorld) {
    new_part(world);
    let block = level_sketch(world, 20.0);
    rectangle(world, block, [-15.0, -15.0, 15.0, 15.0]);
    extrude(world, block, json!({ "distance": "10 mm" }));
    let profile = base_sketch(world);
    circle(world, profile, [0.0, 0.0], 5.0);
    world.sketch.active_sketch_index = Some(profile);
    keep_volume(world);
}

#[when("the user starts Extrude with Distance A set to To and the planar face selected")]
fn when_start_extrude_to_planar_face(world: &mut BddWorld) {
    open_drawn(world);
    change_boolean(world, "Join");
    panel::choose(world, "Extent", "To Face");
    let lower = panel::face_toward(world, [0.0, 0.0, -1.0]);
    pick_face(world, "End Face", &lower);
}

#[when("the user sets Distance B to a blind 4 mm in the opposite direction")]
fn when_set_distance_b_blind_4mm(world: &mut BddWorld) {
    panel::choose(world, DIRECTION, "Asymmetric");
    panel::choose(world, "Extent B", "Distance");
    panel::enter(world, "Distance B", "4 mm");
}

#[then("the preview extends to the face in one direction and 4 mm in the other")]
fn then_assert_to_and_blind_4mm_preview(world: &mut BddWorld) {
    preview_view::shown_on_a_side(world);
    expect::widget_enabled(world, &["OK"], true);
}

#[then("accepting creates one feature that reports healthy")]
fn then_accept_one_healthy_feature(world: &mut BddWorld) {
    accept_new(world);
    ends_at(world, -0.4, 3.0);
    one_solid(world, volume_before(world) + PI * 0.25 * 2.4);
}

#[given("a solid with a cylindrical outer face and a sketch whose profile faces the cylinder axis")]
fn given_solid_cylindrical_outer_face(world: &mut BddWorld) {
    new_part(world);
    let round = base_sketch(world);
    circle(world, round, [0.0, 0.0], ROUND_CM * 10.0);
    extrude(world, round, json!({ "distance": "20 mm" }));
    let profile = sketch_on(world, [FAR_CM * 10.0, 0.0, 10.0], Z, Y);
    let [wide, high] = HALF_PROFILE_CM.map(|size| size * 10.0);
    // The first axis of the sketch is the axis of the cylinder.
    rectangle(world, profile, [-high, -wide, high, wide]);
    world.sketch.active_sketch_index = Some(profile);
    keep_volume(world);
}

#[when("the user starts Extrude and chooses To with the cylindrical face selected")]
fn when_extrude_to_cylindrical_face(world: &mut BddWorld) {
    open_drawn(world);
    change_boolean(world, "Join");
    panel::choose(world, "Extent", "To Face");
    let walls = faces_of_kind(world, 0, "cylinder");
    pick_face(world, "End Face", &walls[0]);
}

#[then("the preview ends on the cylinder surface, so the end face of the extrusion is curved")]
fn then_assert_cylindrical_to_preview(world: &mut BddWorld) {
    preview_view::shown_on_a_side(world);
    expect::widget_enabled(world, &["OK"], true);
}

#[then("accepting creates a Join whose added volume is bounded by the cylinder")]
fn then_accept_cylindrical_to_join(world: &mut BddWorld) {
    accept_new(world);
    let [half, high] = HALF_PROFILE_CM;
    // The area below the circle, from one side of the profile to the other.
    let straight = half * (ROUND_CM.powi(2) - half.powi(2)).sqrt();
    let under_circle = straight + ROUND_CM.powi(2) * (half / ROUND_CM).asin();
    let added = 2.0 * high * (2.0 * half * FAR_CM - under_circle);
    one_solid(world, volume_before(world) + added);
}
