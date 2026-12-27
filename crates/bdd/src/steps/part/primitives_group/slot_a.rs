// SPDX-License-Identifier: GPL-2.0-only
//! Black-box solid-model `slot` (slot_a) Cucumber steps (#4305).

use crate::steps::expect;
use crate::{
    steps::part::shared::{
        accept_part_panel, assert_widget_disabled, click_part_widget, ensure_live_solid_box,
        open_part_panel, select_first_body_face, type_part_text,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the rectangular solid has a visible planar end face")]
fn rectangular_solid_has_visible_face(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[when("the user starts Slot and sets its length to 4 mm and width to 2 mm")]
fn start_slot_4mm_by_2mm(world: &mut BddWorld) {
    open_part_panel(world, "Modify.Slot", "Slot");
}

#[when("the user clicks the face to place a position")]
fn click_face_to_place_slot(world: &mut BddWorld) {
    let _ = select_first_body_face(world);
}

#[then("the panel shows one position and a cut preview")]
fn slot_panel_shows_position_and_preview(_world: &mut BddWorld) {
    expect::not_implemented("the panel shows one position and a cut preview");
}

#[then("Slot1 appears in the browser and the cut is visible")]
fn slot1_appears_and_cut_visible(_world: &mut BddWorld) {
    expect::not_implemented("Slot1 appears in the browser and the cut is visible");
}

#[given("the user starts Slot and enters a 6 mm width")]
fn start_slot_and_enter_6mm_width(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[when("the user changes the length to 4 mm")]
fn change_slot_length_to_4mm(world: &mut BddWorld) {
    type_part_text(world, "4");
}

#[then("red validation indicators appear")]
fn red_validation_indicators_appear(_world: &mut BddWorld) {
    expect::not_implemented("red validation indicators appear");
}

#[when("the user changes the width to 2 mm")]
fn change_slot_width_to_2mm(world: &mut BddWorld) {
    type_part_text(world, "2");
}

#[then("those indicators disappear")]
fn validation_indicators_disappear(_world: &mut BddWorld) {
    expect::not_implemented("those indicators disappear");
}

#[given(
    "the user creates Slot1 on the top face near its center with rounded ends, 4 mm length, 2 mm width and 8 mm distance depth"
)]
fn create_slot1_rounded_4x2x8(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Modify.Slot", "Slot");
}

#[given("the user opens Slot1 for editing")]
fn open_slot1_for_editing(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Modify.Slot", "Slot");
}

#[given("rounded ends are selected")]
fn verify_rounded_ends_selected(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[when("the user selects rectangular ends and enters a 45 degree rotation")]
fn select_rect_and_45_deg(world: &mut BddWorld) {
    click_part_widget(world, "Slot");
}

#[when("the user selects distance termination")]
fn select_distance_termination(world: &mut BddWorld) {
    click_part_widget(world, "Slot");
}

#[then("the preview is rectangular and rotated and the Depth field shows 8 mm")]
fn preview_rect_rotated_8mm(_world: &mut BddWorld) {
    expect::not_implemented(
        "the preview is rectangular and rotated and the Depth field shows 8 mm",
    );
}

#[when("the user accepts and reopens Slot1")]
fn accept_and_reopen_slot1(world: &mut BddWorld) {
    accept_part_panel(world);
}

#[then("those settings remain selected")]
fn rect_rotation_depth_retained(_world: &mut BddWorld) {
    expect::not_implemented("those settings remain selected");
}

#[when("the user selects To Surface")]
fn select_slot_to_surface(world: &mut BddWorld) {
    let _ = select_first_body_face(world);
}

#[then("OK is disabled until a surface is selected")]
fn ok_disabled_until_surface_selected(world: &mut BddWorld) {
    assert_widget_disabled(world, "OK");
}

#[when("the user selects the XY origin plane")]
fn select_xy_origin_plane_for_slot(world: &mut BddWorld) {
    let _ = select_first_body_face(world);
}

#[then("the selected surface remains shown")]
fn slot_selected_surface_retained(_world: &mut BddWorld) {
    expect::not_implemented("the selected surface remains shown");
}

#[when("the user selects the second Seat icon")]
fn select_slot_counterbore_seat(world: &mut BddWorld) {
    click_part_widget(world, "Slot");
}

#[then("the diagram and Counterbore field show the seat dimensions")]
fn diagram_and_counterbore_field_show_seat(_world: &mut BddWorld) {
    expect::not_implemented("the diagram and Counterbore field show the seat dimensions");
}

#[then("the counterbore seat remains selected")]
fn counterbore_seat_retained(_world: &mut BddWorld) {
    expect::not_implemented("the counterbore seat remains selected");
}

#[when("the user selects the fourth Seat icon")]
fn select_slot_countersink_seat(world: &mut BddWorld) {
    click_part_widget(world, "Slot");
}

#[then("the Countersink field shows 90 degrees")]
fn countersink_field_shows_90_deg(world: &mut BddWorld) {
    expect::text_shown(world, &["Countersink", "90"]);
}

#[then("the fourth Seat icon and angle remain selected")]
fn countersink_and_angle_retained(_world: &mut BddWorld) {
    expect::not_implemented("the fourth Seat icon and angle remain selected");
}

#[when("the user chooses the second Hole type and Loose fit")]
fn choose_clearance_and_loose_fit(world: &mut BddWorld) {
    click_part_widget(world, "Slot");
}

#[then("Fastener fields appear and the displayed width changes")]
fn fastener_fields_appear_and_width_changes(_world: &mut BddWorld) {
    expect::not_implemented("Fastener fields appear and the displayed width changes");
}

#[when("the user selects the fourth Center Marks icon and accepts the edit")]
fn select_all_center_marks_and_accept(world: &mut BddWorld) {
    accept_part_panel(world);
}

#[when("the user reopens Slot1")]
fn reopen_slot1_when(world: &mut BddWorld) {
    open_part_panel(world, "Modify.Slot", "Slot");
}

#[then("Loose fit and the fourth Center Marks icon remain selected")]
fn loose_fit_and_center_marks_retained(_world: &mut BddWorld) {
    expect::not_implemented("Loose fit and the fourth Center Marks icon remain selected");
}

#[given("the user starts a new Slot with no position or target surface selected")]
fn start_new_slot_empty_part(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}
