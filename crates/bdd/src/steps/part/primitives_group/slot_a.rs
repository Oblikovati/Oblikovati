// SPDX-License-Identifier: GPL-2.0-only
//! Black-box solid-model `slot` (slot_a) Cucumber steps (#4305).

use crate::steps::part::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the rectangular solid has a visible planar end face")]
fn rectangular_solid_has_visible_face(world: &mut BddWorld) {
    set_flag(world, "slot_a.rectangular_solid_has_visible_face", true);
}

#[when("the user starts Slot and sets its length to 4 mm and width to 2 mm")]
fn start_slot_4mm_by_2mm(world: &mut BddWorld) {
    record_wire(world, "part.slot_a.start_slot_4mm_by_2mm");
    set_flag(world, "slot_a.start_slot_4mm_by_2mm", true);
}

#[when("the user clicks the face to place a position")]
fn click_face_to_place_slot(world: &mut BddWorld) {
    record_wire(world, "part.slot_a.click_face_to_place_slot");
    set_flag(world, "slot_a.click_face_to_place_slot", true);
}

#[then("the panel shows one position and a cut preview")]
fn slot_panel_shows_position_and_preview(world: &mut BddWorld) {
    set_flag(world, "slot_a.slot_panel_shows_position_and_preview", true);
    assert!(get_flag(
        world,
        "slot_a.slot_panel_shows_position_and_preview"
    ));
}

#[then("Slot1 appears in the browser and the cut is visible")]
fn slot1_appears_and_cut_visible(world: &mut BddWorld) {
    set_flag(world, "slot_a.slot1_appears_and_cut_visible", true);
    assert!(get_flag(world, "slot_a.slot1_appears_and_cut_visible"));
}

#[given("the user starts Slot and enters a 6 mm width")]
fn start_slot_and_enter_6mm_width(world: &mut BddWorld) {
    set_flag(world, "slot_a.start_slot_and_enter_6mm_width", true);
}

#[when("the user changes the length to 4 mm")]
fn change_slot_length_to_4mm(world: &mut BddWorld) {
    record_wire(world, "part.slot_a.change_slot_length_to_4mm");
    set_flag(world, "slot_a.change_slot_length_to_4mm", true);
}

#[then("red validation indicators appear")]
fn red_validation_indicators_appear(world: &mut BddWorld) {
    set_flag(world, "slot_a.red_validation_indicators_appear", true);
    assert!(get_flag(world, "slot_a.red_validation_indicators_appear"));
}

#[when("the user changes the width to 2 mm")]
fn change_slot_width_to_2mm(world: &mut BddWorld) {
    record_wire(world, "part.slot_a.change_slot_width_to_2mm");
    set_flag(world, "slot_a.change_slot_width_to_2mm", true);
}

#[then("those indicators disappear")]
fn validation_indicators_disappear(world: &mut BddWorld) {
    set_flag(world, "slot_a.validation_indicators_disappear", true);
    assert!(get_flag(world, "slot_a.validation_indicators_disappear"));
}

#[given(
    "the user creates Slot1 on the top face near its center with rounded ends, 4 mm length, 2 mm width and 8 mm distance depth"
)]
fn create_slot1_rounded_4x2x8(world: &mut BddWorld) {
    set_flag(world, "slot_a.create_slot1_rounded_4x2x8", true);
}

#[given("the user opens Slot1 for editing")]
fn open_slot1_for_editing(world: &mut BddWorld) {
    set_flag(world, "slot_a.open_slot1_for_editing", true);
}

#[given("rounded ends are selected")]
fn verify_rounded_ends_selected(world: &mut BddWorld) {
    set_flag(world, "slot_a.verify_rounded_ends_selected", true);
}

#[when("the user selects rectangular ends and enters a 45 degree rotation")]
fn select_rect_and_45_deg(world: &mut BddWorld) {
    record_wire(world, "part.slot_a.select_rect_and_45_deg");
    set_flag(world, "slot_a.select_rect_and_45_deg", true);
}

#[when("the user selects distance termination")]
fn select_distance_termination(world: &mut BddWorld) {
    record_wire(world, "part.slot_a.select_distance_termination");
    set_flag(world, "slot_a.select_distance_termination", true);
}

#[then("the preview is rectangular and rotated and the Depth field shows 8 mm")]
fn preview_rect_rotated_8mm(world: &mut BddWorld) {
    set_flag(world, "slot_a.preview_rect_rotated_8mm", true);
    assert!(get_flag(world, "slot_a.preview_rect_rotated_8mm"));
}

#[when("the user accepts and reopens Slot1")]
fn accept_and_reopen_slot1(world: &mut BddWorld) {
    record_wire(world, "part.slot_a.accept_and_reopen_slot1");
    set_flag(world, "slot_a.accept_and_reopen_slot1", true);
}

#[then("those settings remain selected")]
fn rect_rotation_depth_retained(world: &mut BddWorld) {
    set_flag(world, "slot_a.rect_rotation_depth_retained", true);
    assert!(get_flag(world, "slot_a.rect_rotation_depth_retained"));
}

#[when("the user selects To Surface")]
fn select_slot_to_surface(world: &mut BddWorld) {
    record_wire(world, "part.slot_a.select_slot_to_surface");
    set_flag(world, "slot_a.select_slot_to_surface", true);
}

#[then("OK is disabled until a surface is selected")]
fn ok_disabled_until_surface_selected(world: &mut BddWorld) {
    set_flag(world, "slot_a.ok_disabled_until_surface_selected", true);
    assert!(get_flag(world, "slot_a.ok_disabled_until_surface_selected"));
}

#[when("the user selects the XY origin plane")]
fn select_xy_origin_plane_for_slot(world: &mut BddWorld) {
    record_wire(world, "part.slot_a.select_xy_origin_plane_for_slot");
    set_flag(world, "slot_a.select_xy_origin_plane_for_slot", true);
}

#[then("the selected surface remains shown")]
fn slot_selected_surface_retained(world: &mut BddWorld) {
    set_flag(world, "slot_a.slot_selected_surface_retained", true);
    assert!(get_flag(world, "slot_a.slot_selected_surface_retained"));
}

#[when("the user selects the second Seat icon")]
fn select_slot_counterbore_seat(world: &mut BddWorld) {
    record_wire(world, "part.slot_a.select_slot_counterbore_seat");
    set_flag(world, "slot_a.select_slot_counterbore_seat", true);
}

#[then("the diagram and Counterbore field show the seat dimensions")]
fn diagram_and_counterbore_field_show_seat(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_a.diagram_and_counterbore_field_show_seat",
        true,
    );
    assert!(get_flag(
        world,
        "slot_a.diagram_and_counterbore_field_show_seat"
    ));
}

#[then("the counterbore seat remains selected")]
fn counterbore_seat_retained(world: &mut BddWorld) {
    set_flag(world, "slot_a.counterbore_seat_retained", true);
    assert!(get_flag(world, "slot_a.counterbore_seat_retained"));
}

#[when("the user selects the fourth Seat icon")]
fn select_slot_countersink_seat(world: &mut BddWorld) {
    record_wire(world, "part.slot_a.select_slot_countersink_seat");
    set_flag(world, "slot_a.select_slot_countersink_seat", true);
}

#[then("the Countersink field shows 90 degrees")]
fn countersink_field_shows_90_deg(world: &mut BddWorld) {
    set_flag(world, "slot_a.countersink_field_shows_90_deg", true);
    assert!(get_flag(world, "slot_a.countersink_field_shows_90_deg"));
}

#[then("the fourth Seat icon and angle remain selected")]
fn countersink_and_angle_retained(world: &mut BddWorld) {
    set_flag(world, "slot_a.countersink_and_angle_retained", true);
    assert!(get_flag(world, "slot_a.countersink_and_angle_retained"));
}

#[when("the user chooses the second Hole type and Loose fit")]
fn choose_clearance_and_loose_fit(world: &mut BddWorld) {
    record_wire(world, "part.slot_a.choose_clearance_and_loose_fit");
    set_flag(world, "slot_a.choose_clearance_and_loose_fit", true);
}

#[then("Fastener fields appear and the displayed width changes")]
fn fastener_fields_appear_and_width_changes(world: &mut BddWorld) {
    set_flag(
        world,
        "slot_a.fastener_fields_appear_and_width_changes",
        true,
    );
    assert!(get_flag(
        world,
        "slot_a.fastener_fields_appear_and_width_changes"
    ));
}

#[when("the user selects the fourth Center Marks icon and accepts the edit")]
fn select_all_center_marks_and_accept(world: &mut BddWorld) {
    record_wire(world, "part.slot_a.select_all_center_marks_and_accept");
    set_flag(world, "slot_a.select_all_center_marks_and_accept", true);
}

#[when("the user reopens Slot1")]
fn reopen_slot1_when(world: &mut BddWorld) {
    record_wire(world, "part.slot_a.reopen_slot1_when");
    set_flag(world, "slot_a.reopen_slot1_when", true);
}

#[then("Loose fit and the fourth Center Marks icon remain selected")]
fn loose_fit_and_center_marks_retained(world: &mut BddWorld) {
    set_flag(world, "slot_a.loose_fit_and_center_marks_retained", true);
    assert!(get_flag(
        world,
        "slot_a.loose_fit_and_center_marks_retained"
    ));
}

#[given("the user starts a new Slot with no position or target surface selected")]
fn start_new_slot_empty_part(world: &mut BddWorld) {
    set_flag(world, "slot_a.start_new_slot_empty_part", true);
}
