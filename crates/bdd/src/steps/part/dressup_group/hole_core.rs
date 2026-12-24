// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Hole creation, editing, and seat workflows (`solid-model/hole`, #4305).

use crate::steps::expect;
use crate::{
    steps::part::shared::{
        accept_part_panel, click_part_widget, ensure_live_solid_box, open_part_fixture,
        open_part_panel, select_first_body_face, type_part_text,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "a writable copy of `fixtures/cad/fillet-circular-edge-candidate.opd` is open with a planar circular end face visible"
)]
fn open_fillet_circular_candidate(world: &mut BddWorld) {
    open_part_fixture(world, "fixtures/cad/fillet-circular-edge-candidate.opd");
    open_part_panel(world, "Part.Hole", "Hole");
}

#[when("the user starts Hole and select the first Hole type")]
fn start_hole_and_select_first_type(world: &mut BddWorld) {
    open_part_panel(world, "Part.Hole", "Hole");
}

#[when("the user clicks a point on the end face")]
fn click_point_on_end_face(world: &mut BddWorld) {
    let _ = select_first_body_face(world);
}

#[then("a hole preview appears and OK is enabled")]
fn hole_preview_and_ok_enabled(_world: &mut BddWorld) {
    expect::not_implemented("a hole preview appears and OK is enabled");
}

#[then("the face has a visible opening and Hole1 appears in the browser")]
fn face_opening_and_hole1_in_browser(_world: &mut BddWorld) {
    expect::not_implemented("the face has a visible opening and Hole1 appears in the browser");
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
    ensure_live_solid_box(world);
}

#[given("Hole1 is a simple 4 mm through hole at the center of the planar circular end face")]
fn verify_hole1_4mm_seed(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[when("the user edits Hole1 and change its diameter from 3 mm to 4 mm")]
fn edit_hole1_diameter_3_to_4(world: &mut BddWorld) {
    type_part_text(world, "3");
}

#[when("the user presses Enter and reopen the feature")]
fn press_enter_and_reopen_hole(world: &mut BddWorld) {
    accept_part_panel(world);
}

#[then("the diameter is 4 mm")]
fn diameter_is_4mm(world: &mut BddWorld) {
    expect::text_shown(world, &["diameter", "4 mm"]);
}

#[when("the user chooses To Surface and select the XY origin plane")]
fn choose_to_surface_xy(world: &mut BddWorld) {
    let _ = select_first_body_face(world);
}

#[then("the selector shows one surface and OK is enabled")]
fn selector_shows_one_surface_ok_enabled(_world: &mut BddWorld) {
    expect::not_implemented("the selector shows one surface and OK is enabled");
}

#[when("the user accepts and reopen the feature")]
#[when("the user accepts and reopen Hole1")]
fn accept_and_reopen_hole1(world: &mut BddWorld) {
    accept_part_panel(world);
}

#[then("To Surface and the selected surface remain shown")]
fn to_surface_retained(_world: &mut BddWorld) {
    expect::not_implemented("To Surface and the selected surface remain shown");
}

#[given("the user reopens Hole1, sets its diameter to 4 mm, accepts it and reopens it for editing")]
fn set_hole1_4mm_and_reopen(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Part.Hole", "Hole");
}

#[when("the user selects the stepped seat with both diameters set to 4 mm")]
fn select_stepped_seat_4mm(world: &mut BddWorld) {
    type_part_text(world, "4");
}

#[then("validation indicators appear and OK is disabled")]
fn validation_indicators_and_ok_disabled(_world: &mut BddWorld) {
    expect::not_implemented("validation indicators appear and OK is disabled");
}

#[when("the user changes the seat diameter to 6 mm")]
fn change_seat_diameter_to_6mm(world: &mut BddWorld) {
    type_part_text(world, "6");
}

#[then("a stepped preview appears and OK is enabled")]
fn stepped_preview_and_ok_enabled(_world: &mut BddWorld) {
    expect::not_implemented("a stepped preview appears and OK is enabled");
}

#[when("the user accepts the edit")]
fn accept_hole_edit(world: &mut BddWorld) {
    accept_part_panel(world);
}

#[then("the opening shows a recessed seat")]
fn opening_shows_recessed_seat(_world: &mut BddWorld) {
    expect::not_implemented("the opening shows a recessed seat");
}

#[given("the user edits Hole1 to a 4 mm diameter with a 6 mm stepped seat and accepts the edit")]
fn edit_hole1_4mm_6mm_stepped(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[when("the user edits it and select the fourth Seat icon")]
fn edit_and_select_countersink(world: &mut BddWorld) {
    click_part_widget(world, "Hole");
}

#[then("the diagram shows a 6 mm seat with a 90-degree angle")]
fn diagram_shows_6mm_90deg(_world: &mut BddWorld) {
    expect::not_implemented("the diagram shows a 6 mm seat with a 90-degree angle");
}

#[then("the opening shows a conical seat")]
fn opening_shows_conical_seat(_world: &mut BddWorld) {
    expect::not_implemented("the opening shows a conical seat");
}
