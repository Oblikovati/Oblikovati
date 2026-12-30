// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Hole creation, editing, and seat workflows (`solid-model/hole`, #4305).

use super::hole_ops::{
    DIAMETER, END, HOLE, SEAT_DIAMETER, STOP, TITLE, accept, accept_and_reopen, can_accept,
    cannot_accept, conical_seat_cm3, cylinder_cm3, depth_below_end, kept_volume, reopen,
    stepped_seat, stepped_seat_cm3, through_hole, widen_to_four,
};
use crate::{
    steps::{
        expect,
        part::{
            panel,
            patterns_work_group::ops::{body_volume_cm3, circular_end_face},
            shared::{open_part_fixture, tap_part_key},
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "a writable copy of `fixtures/cad/fillet-circular-edge-candidate.opd` is open with a planar circular end face visible"
)]
fn open_fillet_circular_candidate(world: &mut BddWorld) {
    open_part_fixture(world, "fixtures/cad/fillet-circular-edge-candidate.opd");
    world.part.last_volume_cm3 = Some(body_volume_cm3(world, 0));
}

#[when("the user starts Hole and select the first Hole type")]
fn start_hole_and_select_first_type(world: &mut BddWorld) {
    panel::open(world, "Modify.Hole", TITLE);
    panel::press(world, "Simple", "radio button");
}

#[when("the user clicks a point on the end face")]
fn click_point_on_end_face(world: &mut BddWorld) {
    let end = circular_end_face(world);
    panel::pick_faces(world, "Positions", &[end.key]);
}

#[then("a hole preview appears and OK is enabled")]
fn hole_preview_and_ok_enabled(world: &mut BddWorld) {
    can_accept(world);
}

#[then("the face has a visible opening and Hole1 appears in the browser")]
fn face_opening_and_hole1_in_browser(world: &mut BddWorld) {
    expect::browser_rows(world, &[HOLE], true);
    panel::healthy(world, HOLE);
    let removed = cylinder_cm3(0.6, depth_below_end(world));
    panel::volume_near(world, kept_volume(world) - removed);
}

#[given("a writable copy of `fixtures/cad/hole/hole1-through-unique-candidate.opd` is open")]
fn open_hole1_through_fixture(world: &mut BddWorld) {
    open_part_fixture(
        world,
        "fixtures/cad/hole/hole1-through-unique-candidate.opd",
    );
}

#[given("a writable copy of `fixtures/cad/hole/hole1-4mm-unique-candidate.opd` is open")]
fn open_hole1_4mm_fixture(world: &mut BddWorld) {
    open_part_fixture(world, "fixtures/cad/hole/hole1-4mm-unique-candidate.opd");
}

#[given("Hole1 is a simple 3 mm through hole at the center of the planar circular end face")]
fn verify_hole1_3mm_seed(world: &mut BddWorld) {
    through_hole(world, "3 mm");
}

#[given("Hole1 is a simple 4 mm through hole at the center of the planar circular end face")]
fn verify_hole1_4mm_seed(world: &mut BddWorld) {
    through_hole(world, "4 mm");
}

#[when("the user edits Hole1 and change its diameter from 3 mm to 4 mm")]
fn edit_hole1_diameter_3_to_4(world: &mut BddWorld) {
    reopen(world);
    panel::field_holds(world, DIAMETER, "3 mm");
    panel::enter(world, DIAMETER, "4 mm");
}

#[when("the user presses Enter and reopen the feature")]
fn press_enter_and_reopen_hole(world: &mut BddWorld) {
    tap_part_key(world, "Return");
    expect::panel_open(world, &["Edit Hole"], false);
    panel::healthy(world, HOLE);
    reopen(world);
}

#[then("the diameter is 4 mm")]
fn diameter_is_4mm(world: &mut BddWorld) {
    panel::field_holds(world, DIAMETER, "4 mm");
}

#[when("the user chooses To Surface and select the XY origin plane")]
fn choose_to_surface_xy(world: &mut BddWorld) {
    panel::choose(world, END, "To Surface");
    panel::pick_row(world, STOP, "XY Plane");
}

#[then("the selector shows one surface and OK is enabled")]
fn selector_shows_one_surface_ok_enabled(world: &mut BddWorld) {
    panel::field_holds(world, STOP, "1/1");
    expect::widget_enabled(world, &["OK"], true);
}

#[when("the user accepts and reopen the feature")]
#[when("the user accepts and reopen Hole1")]
fn accept_and_reopen_hole1(world: &mut BddWorld) {
    accept_and_reopen(world);
}

#[then("To Surface and the selected surface remain shown")]
fn to_surface_retained(world: &mut BddWorld) {
    panel::field_holds(world, END, "To Surface");
    panel::field_holds(world, STOP, "1/1");
}

#[given("the user reopens Hole1, sets its diameter to 4 mm, accepts it and reopens it for editing")]
fn set_hole1_4mm_and_reopen(world: &mut BddWorld) {
    widen_to_four(world);
    reopen(world);
}

#[when("the user selects the stepped seat with both diameters set to 4 mm")]
fn select_stepped_seat_4mm(world: &mut BddWorld) {
    panel::field_holds(world, DIAMETER, "4 mm");
    stepped_seat(world, "4 mm");
}

#[then("validation indicators appear and OK is disabled")]
fn validation_indicators_and_ok_disabled(world: &mut BddWorld) {
    expect::red_text(world, SEAT_DIAMETER);
    cannot_accept(world, "expected more than the hole diameter 4 mm");
}

#[when("the user changes the seat diameter to 6 mm")]
fn change_seat_diameter_to_6mm(world: &mut BddWorld) {
    panel::enter(world, SEAT_DIAMETER, "6 mm");
}

#[then("a stepped preview appears and OK is enabled")]
fn stepped_preview_and_ok_enabled(world: &mut BddWorld) {
    can_accept(world);
}

#[when("the user accepts the edit")]
fn accept_hole_edit(world: &mut BddWorld) {
    accept(world);
}

#[then("the opening shows a recessed seat")]
fn opening_shows_recessed_seat(world: &mut BddWorld) {
    panel::volume_near(world, kept_volume(world) - stepped_seat_cm3());
}

#[given("the user edits Hole1 to a 4 mm diameter with a 6 mm stepped seat and accepts the edit")]
fn edit_hole1_4mm_6mm_stepped(world: &mut BddWorld) {
    widen_to_four(world);
    reopen(world);
    stepped_seat(world, "6 mm");
    accept(world);
}

#[when("the user edits it and select the fourth Seat icon")]
fn edit_and_select_countersink(world: &mut BddWorld) {
    reopen(world);
    panel::press(world, "Countersink", "radio button");
}

#[then("the diagram shows a 6 mm seat with a 90-degree angle")]
fn diagram_shows_6mm_90deg(world: &mut BddWorld) {
    panel::field_holds(world, SEAT_DIAMETER, "6 mm");
    panel::field_holds(world, "Countersink Angle", "90 deg");
}

#[then("the opening shows a conical seat")]
fn opening_shows_conical_seat(world: &mut BddWorld) {
    panel::volume_near(world, kept_volume(world) - conical_seat_cm3());
}
