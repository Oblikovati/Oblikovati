// SPDX-License-Identifier: GPL-2.0-only
//! The options for a face where an extrusion starts or ends: Extend Face and Alternate Solution
//! (#4432).

use super::extrude_ops::{
    DIRECTION, TITLE, accept_new, body_ends_at, change_boolean, open_with_sketch, pick_face,
};
use crate::{
    steps::{
        expect,
        part::{
            drawn_part, panel,
            patterns_work_group::ops::{PlanarFace, body_count, body_volume_cm3, planar_faces},
            preview_view,
            shared::open_part_fixture,
            solid_pick,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use std::f64::consts::PI;

const EXTEND: &str = "Extend Face";
const ALTERNATE: &str = "Alternate Solution";
const START: &str = "Start Plane";
const END: &str = "End Face";
/// The heights of the sketches and of Work Plane1 (cm).
const SKETCH_CM: f64 = -1.2;
const PLANE_CM: f64 = 1.0;
/// The circle of Sketch3 beside the block (cm).
const DISC_CM: f64 = 0.3;
/// The rod starts at X = -10 mm and has a radius of 2 mm. The cylinder has its axis at X = 20 mm
/// and a radius of 6 mm.
const ROD_START_CM: f64 = -1.0;
const ROD_CM: f64 = 0.2;
const POST_CM: [f64; 2] = [2.0, 0.6];

#[given("a fresh copy of `fixtures/cad/extrusion/face-extension-candidate.opd` is open")]
fn given_open_face_extension(world: &mut BddWorld) {
    open_part_fixture(world, "fixtures/cad/extrusion/face-extension-candidate.opd");
}

#[given("a fresh copy of `fixtures/cad/extrusion/curved-termination-candidate.opd` is open")]
fn given_open_curved_termination(world: &mut BddWorld) {
    let part = "fixtures/cad/extrusion/curved-termination-candidate.opd";
    open_part_fixture(world, part);
}

#[given("a fresh copy of `fixtures/cad/extrusion/curved-planar-target-candidate.opd` is open")]
fn given_open_curved_and_planar(world: &mut BddWorld) {
    let part = "fixtures/cad/extrusion/curved-planar-target-candidate.opd";
    open_part_fixture(world, part);
}

#[given("the user makes Sketch2 visible and starts Extrude with its rectangular profile selected")]
#[given("the user makes Sketch2 visible and starts Extrude with its circular profile selected")]
fn given_start_from_second_sketch(world: &mut BddWorld) {
    expect::browser_rows(world, &["Sketch2"], true);
    open_with_sketch(world, "Sketch2");
}

#[given("the user selects New Solid as the operation")]
fn given_new_solid(world: &mut BddWorld) {
    change_boolean(world, "New Solid");
}

#[given("the user selects New Solid as the operation and makes Work Plane1 visible")]
fn given_new_solid_and_plane(world: &mut BddWorld) {
    change_boolean(world, "New Solid");
    expect::browser_rows(world, &["Work Plane1"], true);
}

#[given("the user selects New Solid and points the extrusion in the +X direction")]
fn given_new_solid_toward_x(world: &mut BddWorld) {
    change_boolean(world, "New Solid");
    toward_the_bodies(world);
}

/// The normal of the sketch points to the bodies.
fn toward_the_bodies(world: &mut BddWorld) {
    panel::reveal(world, DIRECTION);
    expect::radio_chosen(world, "Default");
    let [low, _] = solid_pick::body_box(world, 0);
    assert!(low[0] > ROD_START_CM, "bodies beside the sketch: {low:?}");
}

#[given("the block's Z=0 face is laterally offset from the projected profile")]
fn given_block_beside_the_profile(world: &mut BddWorld) {
    let [low, high] = solid_pick::body_box(world, 0);
    assert!(low[2].abs() < 1.0e-6, "bottom of the block: {low:?}"); // tol:metric
    assert!(high[0] < 0.5, "block beside X = 5 mm: {high:?}");
}

#[given("Work Plane1 at Z=10 mm is available as the parallel To reference")]
fn given_parallel_plane(world: &mut BddWorld) {
    // The accepted solid proves the height of the plane.
    expect::browser_rows(world, &["Work Plane1"], true);
}

#[given(
    "the extrusion direction is +X, perpendicular to the cylinder axis, so the profile crosses its wall twice"
)]
fn given_rod_crosses_the_cylinder(world: &mut BddWorld) {
    toward_the_bodies(world);
}

#[given(
    "the extrusion direction points toward the block's Z=0 face, which covers only part of the projected circle"
)]
fn given_disc_toward_the_block(world: &mut BddWorld) {
    panel::reveal(world, DIRECTION);
    expect::radio_chosen(world, "Default");
    let [low, high] = solid_pick::body_box(world, 0);
    let is_half_covered = low[2].abs() < 1.0e-6 && high[0].abs() < DISC_CM; // tol:metric
    assert!(is_half_covered, "block from {low:?} to {high:?}");
}

fn bottom_of_block(world: &BddWorld) -> String {
    panel::face_toward(world, [0.0, 0.0, -1.0])
}

#[when("the user selects the From face and the To plane")]
fn when_between_face_and_plane(world: &mut BddWorld) {
    panel::choose(world, "From", "Reference");
    let face = bottom_of_block(world);
    pick_face(world, START, &face);
    panel::choose(world, "Extent", "To Face");
    panel::pick_row(world, END, "Work Plane1");
    panel::field_holds(world, END, "1/1");
}

#[then("the option to extend the face is active")]
fn then_extension_is_active(world: &mut BddWorld) {
    panel::reveal(world, EXTEND);
    expect::widget_checked(world, &[EXTEND], true);
    expect::widget_enabled(world, &[EXTEND], true);
}

/// The preview is only an area on the screen, thus make the solid, measure it, and take it back.
#[then("the preview can use the extended face as its boundary")]
fn then_preview_starts_at_the_extended_face(world: &mut BddWorld) {
    preview_view::shown_on_a_side(world);
    accept_new(world);
    body_ends_at(world, 1, 0.0, PLANE_CM);
    take_back(world, 1);
    given_start_from_second_sketch(world);
    given_new_solid(world);
    when_between_face_and_plane(world);
}

fn take_back(world: &BddWorld, solids: usize) {
    let client = world.client().expect("wire client");
    client.transactions().undo().expect("transactions.undo");
    expect::solid_count(world, solids);
}

#[when("the user turns off face extension")]
fn when_turn_off_extension(world: &mut BddWorld) {
    set(world, EXTEND, false);
}

/// Click the check box when it does not have the wanted state.
fn set(world: &mut BddWorld, option: &str, on: bool) {
    panel::reveal(world, option);
    let nodes = world.query_widgets().expect("query AccessKit widgets");
    let node = nodes.iter().find(|node| node.name == option);
    let node = node.unwrap_or_else(|| panic!("{option:?}: expected a check box in the panel"));
    if node.checked != on {
        panel::press(world, option, "check box");
    }
    expect::widget_checked(world, &[option], on);
}

#[then("the preview no longer uses the extended boundary")]
fn then_no_extended_boundary(world: &mut BddWorld) {
    // The face does not touch the profile, thus without the extension there is no start.
    preview_view::absent(world);
}

fn cylinder_wall(world: &BddWorld) -> (usize, String) {
    let walls = (0..body_count(world)).find_map(|body| {
        let wall = drawn_part::faces_of_kind(world, body, "cylinder").into_iter();
        wall.map(|key| (body, key)).next()
    });
    walls.expect("a body with a round wall")
}

fn end_at(world: &mut BddWorld, (body, face): (usize, String)) {
    panel::choose(world, "Extent", "To Face");
    panel::press(world, END, "button");
    solid_pick::click_face(world, body, &face);
    panel::field_holds(world, END, "1/1");
}

#[given("the user selects the cylindrical side as To and enables Alternate Solution")]
#[when("the user selects the cylinder face as To and enables Alternate Solution")]
fn end_at_cylinder(world: &mut BddWorld) {
    let wall = cylinder_wall(world);
    end_at(world, wall);
    set(world, ALTERNATE, true);
}

/// The length of the rod in its middle, from its volume: the wall is round, thus the end of the
/// rod is a part of a cylinder. The wall is y² / 2R deep at the distance y from
/// the axis, and the mean of y² over the rod is r² / 4, thus the mean depth is r² / 8R.
fn rod_ends_at(world: &mut BddWorld, side: f64) {
    preview_view::shown_on_a_side(world);
    accept_new(world);
    let volume = body_volume_cm3(world, 1);
    let [axis, radius] = POST_CM;
    let sag = ROD_CM.powi(2) / (8.0 * radius);
    let length = axis + side * (radius - sag) - ROD_START_CM;
    let expected = PI * ROD_CM.powi(2) * length;
    assert!(
        (volume / expected - 1.0).abs() < 1.0e-3, // tol:volume
        "rod: expected {expected} cm3 for {length} cm, got {volume} cm3"
    );
    take_back(world, 1);
    given_start_from_second_sketch(world);
    given_new_solid(world);
    end_at_cylinder(world);
}

#[then("the preview terminates on the nearer side of the cylindrical face")]
fn then_ends_at_the_nearer_side(world: &mut BddWorld) {
    rod_ends_at(world, -1.0);
}

#[when("the user clears Alternate Solution")]
fn when_clear_alternate(world: &mut BddWorld) {
    set(world, ALTERNATE, false);
}

#[then("the preview terminates on the farther side")]
fn then_ends_at_the_farther_side(world: &mut BddWorld) {
    rod_ends_at(world, 1.0);
}

#[when("the user replaces To with the block's planar face at X=30 mm")]
fn when_end_at_planar_face(world: &mut BddWorld) {
    let is_it = |face: &PlanarFace| {
        face.normal[0].abs() > 0.999 && (face.offset * face.normal[0] - 3.0).abs() < 1.0e-6 // tol:metric
    };
    let faces = (0..body_count(world)).find_map(|body| {
        let mut faces = planar_faces(world, body).into_iter();
        faces.find(is_it).map(|face| (body, face.key))
    });
    end_at(world, faces.expect("a flat face at X = 30 mm"));
}

#[then("Alternate Solution is hidden")]
fn then_no_alternate(world: &mut BddWorld) {
    panel::reveal(world, EXTEND);
    expect::text_absent(world, &[ALTERNATE]);
    preview_view::shown_on_a_side(world);
}

#[when("the user selects the face as To and enables face extension")]
fn when_end_at_extended_face(world: &mut BddWorld) {
    panel::choose(world, "Extent", "To Face");
    let face = bottom_of_block(world);
    pick_face(world, END, &face);
    set(world, EXTEND, true);
}

#[then("the complete profile terminates on the plane of that face")]
fn then_disc_ends_at_the_plane(world: &mut BddWorld) {
    change_boolean(world, "New Solid");
    preview_view::shown_on_a_side(world);
    panel::accept(world, TITLE);
    body_ends_at(world, 1, SKETCH_CM, 0.0);
}

#[then("the preview is not clipped to the original face boundary")]
fn then_disc_is_complete(world: &mut BddWorld) {
    let expected = PI * DISC_CM.powi(2) * -SKETCH_CM;
    let volume = body_volume_cm3(world, 1);
    assert!(
        (volume / expected - 1.0).abs() < 1.0e-6, // tol:volume
        "disc: expected {expected} cm3, got {volume} cm3"
    );
}
