// SPDX-License-Identifier: GPL-2.0-only
//! Extrusion boolean join, cut, intersect, and new-solid steps (#4305, #4424).

use super::extrude_ops::{
    BLOCK_CM3, DIRECTION, PIN_CM3, SECOND, TAPER, accept, change_boolean, ends_at, one_solid,
    open_circle_on_block, undo_and_redo,
};
use crate::{
    steps::{
        expect,
        part::{
            drawn_part, panel, patterns_work_group::ops::assert_solids, preview_view, solid_pick,
        },
        shell::browser_tree::tree,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

/// Turns of the wheel that make the pin larger than the reach of the cursor.
const PIN_ZOOM_NOTCHES: i16 = 10;

#[given(
    "a copy of `fixtures/cad/extrusion/extrusion-base-circle.opd` is open with its diameter-3 mm circle sketch on the top face"
)]
#[given(
    "a copy of `fixtures/cad/extrusion/extrusion-base-circle.opd` is open with its circular sketch on the top plane and one existing solid"
)]
#[given(
    "a copy of `fixtures/cad/extrusion/extrusion-base-circle.opd` is open with its diameter-3 mm circle sketch on the base top face"
)]
#[given(
    "a copy of `fixtures/cad/extrusion/extrusion-base-circle.opd` is open with its base solid and circular sketch on the top plane"
)]
fn given_published_circle_part(world: &mut BddWorld) {
    open_circle_on_block(world);
}

#[given("a diameter-3 circular sketch on the top face of the existing solid")]
#[given("the restored circular Sketch2 and existing Solid1")]
#[given("the diameter-3 circle on the base top face")]
#[given("the base and restored circular Sketch2")]
fn given_circle_on_solid(world: &mut BddWorld) {
    expect::browser_rows(world, &["Sketch2"], true);
    expect::solid_count(world, 1);
}

/// The values of the panel for an extrusion of 8 mm away from the solid.
fn set_eight_millimeters(world: &mut BddWorld) {
    panel::field_holds(world, DIRECTION, "Default");
    panel::enter(world, "Distance", "8 mm");
    panel::field_holds(world, TAPER, "0 deg");
}

#[when("Extrude uses Default direction, Distance A 8 mm, zero taper and Join")]
fn when_preview_joined_boss(world: &mut BddWorld) {
    set_eight_millimeters(world);
    change_boolean(world, "Join");
}

#[then("a cylindrical boss and Extrusion2 are visible")]
fn then_joined_result(world: &mut BddWorld) {
    expect::browser_rows(world, &[SECOND], true);
    one_solid(world, BLOCK_CM3 + PIN_CM3);
    ends_at(world, 0.0, 1.6);
}

#[then("the browser still shows Solid Bodies(1)")]
fn then_still_one_body(world: &mut BddWorld) {
    expect::browser_rows(world, &["Solid Bodies(1)"], true);
}

#[then("the circular sketch returns and the boss disappears")]
#[then("Sketch2 returns and the boss disappears")]
fn then_assert_original_shape(world: &mut BddWorld) {
    expect::browser_rows(world, &[SECOND], false);
    expect::browser_rows(world, &["Sketch1"], true);
    one_solid(world, BLOCK_CM3);
}

#[when("Extrude uses New Solid with Distance A 8 mm and zero taper")]
fn when_preview_separate_boss(world: &mut BddWorld) {
    set_eight_millimeters(world);
    change_boolean(world, "New Solid");
}

#[when("Body Name is replaced with b and OK is clicked")]
fn when_accept_named_solid(world: &mut BddWorld) {
    panel::enter(world, "Body Name", "b");
    accept(world, SECOND);
}

#[then("the browser shows Solid Bodies(2)")]
fn then_two_solid_bodies(world: &mut BddWorld) {
    expect::browser_rows(world, &["Solid Bodies(2)"], true);
    assert_solids(world, 2);
}

#[then("expanding it shows the original body and b")]
#[then("expanding it shows Solid1 and b")]
fn then_solid_names(world: &mut BddWorld) {
    tree::set_open(world, ["Solid Bodies", "Solid1"], true);
    expect::browser_rows(world, &["Solid1", "b"], true);
}

#[when("Extrude opens in Default direction and Cut is selected")]
fn when_choose_cut(world: &mut BddWorld) {
    panel::field_holds(world, DIRECTION, "Default");
    change_boolean(world, "Cut");
}

#[then("Direction changes to Flipped and the preview shows an opening")]
#[then("Direction changes to Flipped and a cylindrical region is previewed")]
fn then_flipped_preview(world: &mut BddWorld) {
    panel::field_holds(world, DIRECTION, "Flipped");
    preview_view::shown_on_a_side(world);
}

#[when("OK is clicked with Distance A 8 mm and zero taper")]
fn when_accept_eight_millimeter_draft(world: &mut BddWorld) {
    panel::enter(world, "Distance", "8 mm");
    panel::field_holds(world, TAPER, "0 deg");
    accept(world, SECOND);
}

#[then("Extrusion2 and the opening are retained in one solid body")]
fn then_cut_result(world: &mut BddWorld) {
    expect::browser_rows(world, &[SECOND], true);
    one_solid(world, BLOCK_CM3 - PIN_CM3);
}

#[when("Undo then Redo are invoked")]
fn when_undo_redo_boolean(world: &mut BddWorld) {
    undo_and_redo(world, |world| one_solid(world, BLOCK_CM3));
}

#[then("the opening disappears then returns")]
fn then_opening_returns(world: &mut BddWorld) {
    then_cut_result(world);
}

#[when("Intersect is selected in Extrude")]
fn when_choose_intersect(world: &mut BddWorld) {
    change_boolean(world, "Intersect");
}

#[then("the browser retains one solid body")]
fn then_one_intersected_body(world: &mut BddWorld) {
    then_still_one_body(world);
    expect::solid_count(world, 1);
}

#[then("the cylinder replaces the visible rectangular base result")]
#[then("the base returns then the cylinder returns")]
fn then_retained_cylinder(world: &mut BddWorld) {
    one_solid(world, PIN_CM3);
    ends_at(world, 0.0, 0.8);
}

#[given(
    "a copy of `fixtures/cad/extrusion/extrusion-base-circle.opd` is open and the circle has been intersected with the base solid, then restored by Redo"
)]
fn given_published_intersection_for_measure(world: &mut BddWorld) {
    open_circle_on_block(world);
    panel::choose(world, DIRECTION, "Flipped");
    change_boolean(world, "Intersect");
    when_accept_eight_millimeter_draft(world);
    given_pinned_intersection_for_measure(world);
}

#[given("the accepted Intersect result after Redo")]
fn given_pinned_intersection_for_measure(world: &mut BddWorld) {
    undo_and_redo(world, |world| one_solid(world, BLOCK_CM3));
    then_retained_cylinder(world);
}

#[when("its top face and cylindrical face are selected in Measure")]
fn when_measure_intersection_faces(world: &mut BddWorld) {
    // The pin has a diameter of 3 mm. In the view of the whole part its edge is within the reach of
    // the cursor at each place of the face, thus a user zooms in before the click.
    let [lowest, highest] = solid_pick::body_box(world, 0);
    let middle = std::array::from_fn(|i| (lowest[i] + highest[i]) / 2.0);
    solid_pick::zoom_in_on(world, middle, PIN_ZOOM_NOTCHES);
    panel::open(world, "Inspect.Measure", "Measure");
    solid_pick::click_face(world, 0, &panel::face_toward(world, [0.0, 0.0, 1.0]));
}

#[then("the top face area is 7.069 square mm")]
fn then_circular_cap_area(world: &mut BddWorld) {
    expect::text_shown(world, &["7.069"]);
}

#[then("the cylindrical face diameter is 3.000 mm and radius 1.500 mm")]
fn then_cylindrical_face_dimensions(world: &mut BddWorld) {
    let walls = drawn_part::faces_of_kind(world, 0, "cylinder");
    solid_pick::click_face(world, 0, &walls[0]);
    expect::text_shown(world, &["3.000", "1.500"]);
}
