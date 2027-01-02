// SPDX-License-Identifier: GPL-2.0-only
//! Black-box solid-model `slot` (slot_a) Cucumber steps (#4305).

use crate::steps::expect;
use crate::{
    steps::part::{
        panel,
        patterns_work_group::ops::top_planar_face,
        shared::{assert_widget_disabled, ensure_live_solid_box},
        solid_pick,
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
    panel::open(world, "Modify.Slot", "Slot");
    panel::enter(world, "Length", "4 mm");
    panel::enter(world, "Width", "2 mm");
}

#[when("the user clicks the face to place a position")]
fn click_face_to_place_slot(world: &mut BddWorld) {
    let top = top_planar_face(world, 0);
    solid_pick::click_face(world, 0, &top.key);
}

#[then("the panel shows one position and a cut preview")]
fn slot_panel_shows_position_and_preview(world: &mut BddWorld) {
    expect::text_shown(world, &["1"]);
    crate::steps::part::preview_view::shown_on_a_side(world);
}

#[then("Slot1 appears in the browser and the cut is visible")]
fn slot1_appears_and_cut_visible(world: &mut BddWorld) {
    expect::browser_rows(world, &["Slot1"], true);
    crate::steps::part::panel::healthy(world, "Slot1");
}

#[given("the user starts Slot and enters a 6 mm width")]
fn start_slot_and_enter_6mm_width(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    panel::open(world, "Modify.Slot", "Slot");
    let top = top_planar_face(world, 0);
    solid_pick::click_face(world, 0, &top.key);
    panel::enter(world, "Width", "6 mm");
}

#[when("the user changes the length to 4 mm")]
fn change_slot_length_to_4mm(world: &mut BddWorld) {
    panel::enter(world, "Length", "4 mm");
}

#[then("red validation indicators appear")]
fn red_validation_indicators_appear(world: &mut BddWorld) {
    expect::widget_enabled(world, &["OK"], false);
}

#[when("the user changes the width to 2 mm")]
fn change_slot_width_to_2mm(world: &mut BddWorld) {
    panel::enter(world, "Width", "2 mm");
}

#[then("those indicators disappear")]
fn validation_indicators_disappear(world: &mut BddWorld) {
    expect::widget_enabled(world, &["OK"], true);
}

#[given(
    "the user creates Slot1 on the top face near its center with rounded ends, 4 mm length, 2 mm width and 8 mm distance depth"
)]
fn create_slot1_rounded_4x2x8(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    panel::open(world, "Modify.Slot", "Slot");
    let top = top_planar_face(world, 0);
    solid_pick::click_face(world, 0, &top.key);
    panel::enter(world, "Length", "4 mm");
    panel::enter(world, "Width", "2 mm");
    panel::choose(world, "Termination", "Distance");
    panel::enter(world, "Depth", "8 mm");
    panel::accept(world, "Slot");
    panel::healthy(world, "Slot1");
}

#[given("the user opens Slot1 for editing")]
fn open_slot1_for_editing(world: &mut BddWorld) {
    panel::reopen(world, "Slot1", "Slot");
}

#[given("rounded ends are selected")]
fn verify_rounded_ends_selected(world: &mut BddWorld) {
    expect::field_value(world, "Shape", "Rounded");
}

#[when("the user selects rectangular ends and enters a 45 degree rotation")]
fn select_rect_and_45_deg(world: &mut BddWorld) {
    panel::choose(world, "Shape", "Rectangular");
    panel::enter(world, "Rotation", "45 deg");
}

#[when("the user selects distance termination")]
fn select_distance_termination(world: &mut BddWorld) {
    panel::choose(world, "Termination", "Distance");
}

#[then("the preview is rectangular and rotated and the Depth field shows 8 mm")]
fn preview_rect_rotated_8mm(world: &mut BddWorld) {
    panel::reveal(world, "Depth");
    expect::text_shown(world, &["8"]);
    crate::steps::part::preview_view::shown_on_a_side(world);
}

#[when("the user accepts and reopens Slot1")]
fn accept_and_reopen_slot1(world: &mut BddWorld) {
    panel::accept(world, "Slot");
    panel::reopen(world, "Slot1", "Slot");
}

#[then("those settings remain selected")]
fn rect_rotation_depth_retained(world: &mut BddWorld) {
    expect::field_value(world, "Shape", "Rectangular");
    expect::field_value(world, "Rotation", "45 deg");
    panel::reveal(world, "Depth");
    expect::field_value(world, "Depth", "8 mm");
}

#[when("the user selects To Surface")]
fn select_slot_to_surface(world: &mut BddWorld) {
    panel::choose(world, "Termination", "To Surface");
}

#[then("OK is disabled until a surface is selected")]
fn ok_disabled_until_surface_selected(world: &mut BddWorld) {
    assert_widget_disabled(world, "OK");
}

#[when("the user selects the XY origin plane")]
fn select_xy_origin_plane_for_slot(world: &mut BddWorld) {
    panel::pick_row(world, "Termination Surface", "XY Plane");
}

#[then("the selected surface remains shown")]
fn slot_selected_surface_retained(world: &mut BddWorld) {
    expect::panel_open(world, &["Slot"], true);
    expect::widget_enabled(world, &["OK"], true);
}

#[when("the user selects the second Seat icon")]
fn select_slot_counterbore_seat(world: &mut BddWorld) {
    panel::reveal(world, "Counterbore");
    panel::press(world, "Counterbore", "radio button");
}

#[then("the diagram and Counterbore field show the seat dimensions")]
fn diagram_and_counterbore_field_show_seat(world: &mut BddWorld) {
    expect::text_shown(world, &["Counterbore"]);
}

#[then("the counterbore seat remains selected")]
fn counterbore_seat_retained(world: &mut BddWorld) {
    panel::reveal(world, "Counterbore");
    expect::text_shown(world, &["Counterbore"]);
}

#[when("the user selects the fourth Seat icon")]
fn select_slot_countersink_seat(world: &mut BddWorld) {
    panel::reveal(world, "Countersink");
    panel::press(world, "Countersink", "radio button");
}

#[then("the Countersink field shows 90 degrees")]
fn countersink_field_shows_90_deg(world: &mut BddWorld) {
    panel::reveal(world, "Countersink Angle");
    expect::text_shown(world, &["Countersink", "90"]);
}

#[then("the fourth Seat icon and angle remain selected")]
fn countersink_and_angle_retained(world: &mut BddWorld) {
    panel::reveal(world, "Countersink Angle");
    expect::text_shown(world, &["Countersink", "90"]);
}

#[when("the user chooses the second Hole type and Loose fit")]
fn choose_clearance_and_loose_fit(world: &mut BddWorld) {
    panel::reveal(world, "Clearance");
    panel::press(world, "Clearance", "radio button");
    panel::choose(world, "Fit", "Loose");
}

#[then("Fastener fields appear and the displayed width changes")]
fn fastener_fields_appear_and_width_changes(world: &mut BddWorld) {
    expect::text_shown(world, &["Fastener", "2.6 mm"]);
}

#[when("the user selects the fourth Center Marks icon and accepts the edit")]
fn select_all_center_marks_and_accept(world: &mut BddWorld) {
    panel::reveal(world, "All");
    panel::press(world, "All", "radio button");
    panel::accept(world, "Slot");
}

#[when("the user reopens Slot1")]
fn reopen_slot1_when(world: &mut BddWorld) {
    panel::reopen(world, "Slot1", "Slot");
}

#[then("Loose fit and the fourth Center Marks icon remain selected")]
fn loose_fit_and_center_marks_retained(world: &mut BddWorld) {
    expect::field_value(world, "Fit", "Loose");
    panel::reveal(world, "All");
    expect::widget_checked(world, &["All"], true);
}

#[given("the user starts a new Slot with no position or target surface selected")]
fn start_new_slot_empty_part(world: &mut BddWorld) {
    panel::open(world, "Modify.Slot", "Slot");
}
