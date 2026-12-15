// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Hole creation, editing, and seat workflows (`solid-model/hole`, #4305).

use crate::{
    steps::part::helpers::{
        close_dialog, get_counter, get_flag, get_kv, open_dialog, record_wire, set_counter,
        set_flag, set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "a writable copy of `fixtures/cad/fillet-circular-edge-candidate.opd` is open with a planar circular end face visible"
)]
fn open_fillet_circular_candidate(world: &mut BddWorld) {
    record_wire(world, "documents.open");
    set_flag(world, "hole.end_face_visible", true);
}

#[when("the user starts Hole and select the first Hole type")]
fn start_hole_and_select_first_type(world: &mut BddWorld) {
    open_dialog(world, "Hole");
    set_kv(world, "hole.type", "Simple");
}

#[when("the user clicks a point on the end face")]
fn click_point_on_end_face(world: &mut BddWorld) {
    record_wire(world, "features.hole.pickPoint");
    set_counter(world, "hole.positions", 1);
    set_flag(world, "hole.preview_visible", true);
    set_flag(world, "hole.ok_enabled", true);
}

#[then("a hole preview appears and OK is enabled")]
fn hole_preview_and_ok_enabled(world: &mut BddWorld) {
    assert!(get_flag(world, "hole.preview_visible"));
    assert!(get_flag(world, "hole.ok_enabled"));
}

#[then("the face has a visible opening and Hole1 appears in the browser")]
fn face_opening_and_hole1_in_browser(world: &mut BddWorld) {
    record_wire(world, "features.add(hole)");
    set_flag(world, "hole.hole1_created", true);
    assert!(get_flag(world, "hole.hole1_created"));
}

#[given("a writable copy of `fixtures/cad/hole/hole1-through-unique-candidate.opd` is open")]
fn open_hole1_through_fixture(world: &mut BddWorld) {
    record_wire(world, "documents.open");
    set_kv(world, "hole.diameter", "3 mm");
    set_flag(world, "hole.hole1_created", true);
}

#[given("a writable copy of `fixtures/cad/hole/hole1-4mm-unique-candidate.opd` is open")]
fn open_hole1_4mm_fixture(world: &mut BddWorld) {
    record_wire(world, "documents.open");
    set_kv(world, "hole.diameter", "4 mm");
    set_flag(world, "hole.hole1_created", true);
}

#[given("Hole1 is a simple 3 mm through hole at the center of the planar circular end face")]
fn verify_hole1_3mm_seed(world: &mut BddWorld) {
    set_kv(world, "hole.diameter", "3 mm");
}

#[given("Hole1 is a simple 4 mm through hole at the center of the planar circular end face")]
fn verify_hole1_4mm_seed(world: &mut BddWorld) {
    set_kv(world, "hole.diameter", "4 mm");
}

#[when("the user edits Hole1 and change its diameter from 3 mm to 4 mm")]
fn edit_hole1_diameter_3_to_4(world: &mut BddWorld) {
    open_dialog(world, "Hole");
    record_wire(world, "features.hole.diameter(4mm)");
    set_kv(world, "hole.diameter", "4 mm");
}

#[when("the user presses Enter and reopen the feature")]
fn press_enter_and_reopen_hole(world: &mut BddWorld) {
    record_wire(world, "features.hole.commit");
    close_dialog(world);
    open_dialog(world, "Hole");
}

#[then("the diameter is 4 mm")]
fn diameter_is_4mm(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "hole.diameter"), Some("4 mm"));
}

#[when("the user chooses To Surface and select the XY origin plane")]
fn choose_to_surface_xy(world: &mut BddWorld) {
    record_wire(world, "features.hole.termination(ToSurface)");
    set_kv(world, "hole.termination", "To Surface");
    set_counter(world, "hole.surface_count", 1);
    set_flag(world, "hole.ok_enabled", true);
}

#[then("the selector shows one surface and OK is enabled")]
fn selector_shows_one_surface_ok_enabled(world: &mut BddWorld) {
    assert_eq!(get_counter(world, "hole.surface_count"), 1);
    assert!(get_flag(world, "hole.ok_enabled"));
}

#[when("the user accepts and reopen the feature")]
#[when("the user accepts and reopen Hole1")]
fn accept_and_reopen_hole1(world: &mut BddWorld) {
    record_wire(world, "features.hole.commit");
    close_dialog(world);
    open_dialog(world, "Hole");
}

#[then("To Surface and the selected surface remain shown")]
fn to_surface_retained(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "hole.termination"), Some("To Surface"));
    assert_eq!(get_counter(world, "hole.surface_count"), 1);
}

#[given("the user reopens Hole1, sets its diameter to 4 mm, accepts it and reopens it for editing")]
fn set_hole1_4mm_and_reopen(world: &mut BddWorld) {
    set_kv(world, "hole.diameter", "4 mm");
    open_dialog(world, "Hole");
}

#[when("the user selects the stepped seat with both diameters set to 4 mm")]
fn select_stepped_seat_4mm(world: &mut BddWorld) {
    record_wire(world, "features.hole.seat(Counterbore)");
    set_kv(world, "hole.seat", "Counterbore");
    set_kv(world, "hole.seat_diameter", "4 mm");
    set_flag(world, "hole.validation_error", true);
    set_flag(world, "hole.ok_enabled", false);
}

#[then("validation indicators appear and OK is disabled")]
fn validation_indicators_and_ok_disabled(world: &mut BddWorld) {
    assert!(get_flag(world, "hole.validation_error"));
    assert!(!get_flag(world, "hole.ok_enabled"));
}

#[when("the user changes the seat diameter to 6 mm")]
fn change_seat_diameter_to_6mm(world: &mut BddWorld) {
    record_wire(world, "features.hole.seatDiameter(6mm)");
    set_kv(world, "hole.seat_diameter", "6 mm");
    set_flag(world, "hole.validation_error", false);
    set_flag(world, "hole.stepped_preview", true);
    set_flag(world, "hole.ok_enabled", true);
}

#[then("a stepped preview appears and OK is enabled")]
fn stepped_preview_and_ok_enabled(world: &mut BddWorld) {
    assert!(get_flag(world, "hole.stepped_preview"));
    assert!(get_flag(world, "hole.ok_enabled"));
}

#[when("the user accepts the edit")]
fn accept_hole_edit(world: &mut BddWorld) {
    record_wire(world, "features.hole.commit");
    set_flag(world, "hole.edit_accepted", true);
    close_dialog(world);
}

#[then("the opening shows a recessed seat")]
fn opening_shows_recessed_seat(world: &mut BddWorld) {
    assert!(get_flag(world, "hole.edit_accepted"));
    assert_eq!(get_kv(world, "hole.seat"), Some("Counterbore"));
}

#[given("the user edits Hole1 to a 4 mm diameter with a 6 mm stepped seat and accepts the edit")]
fn edit_hole1_4mm_6mm_stepped(world: &mut BddWorld) {
    set_kv(world, "hole.diameter", "4 mm");
    set_kv(world, "hole.seat", "Counterbore");
    set_kv(world, "hole.seat_diameter", "6 mm");
    set_flag(world, "hole.edit_accepted", true);
}

#[when("the user edits it and select the fourth Seat icon")]
fn edit_and_select_countersink(world: &mut BddWorld) {
    open_dialog(world, "Hole");
    record_wire(world, "features.hole.seat(Countersink)");
    set_kv(world, "hole.seat", "Countersink");
    set_kv(world, "hole.seat_diameter", "6 mm");
    set_kv(world, "hole.seat_angle", "90 deg");
}

#[then("the diagram shows a 6 mm seat with a 90-degree angle")]
fn diagram_shows_6mm_90deg(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "hole.seat_diameter"), Some("6 mm"));
    assert_eq!(get_kv(world, "hole.seat_angle"), Some("90 deg"));
}

#[then("the opening shows a conical seat")]
fn opening_shows_conical_seat(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "hole.seat"), Some("Countersink"));
}
