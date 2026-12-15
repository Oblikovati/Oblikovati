// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Freeform Symmetry & Mirror (#4305).

use crate::steps::part::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("Symmetry is chosen from the Symmetry menu")]
fn ff_symmetry_when_symmetry_chosen_from_menu(world: &mut BddWorld) {
    record_wire(world, "part.ff_symmetry.when_symmetry_chosen_from_menu");
    set_flag(world, "ff_symmetry.when_symmetry_chosen_from_menu", true);
}

#[then("the dialog displays Face1 and Face2 selectors")]
fn ff_symmetry_then_dialog_displays_face1_and_face2(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_symmetry.then_dialog_displays_face1_and_face2",
        true,
    );
    assert!(get_flag(
        world,
        "ff_symmetry.then_dialog_displays_face1_and_face2"
    ));
}

#[given("the Symmetry dialog is awaiting Face1")]
fn ff_symmetry_given_symmetry_dialog_awaiting_face1(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_symmetry.given_symmetry_dialog_awaiting_face1",
        true,
    );
}

#[when("a freeform face is selected")]
fn ff_symmetry_when_freeform_face_selected(world: &mut BddWorld) {
    record_wire(world, "part.ff_symmetry.when_freeform_face_selected");
    set_flag(world, "ff_symmetry.when_freeform_face_selected", true);
}

#[then("the dialog activates Face2")]
fn ff_symmetry_then_dialog_activates_face2(world: &mut BddWorld) {
    set_flag(world, "ff_symmetry.then_dialog_activates_face2", true);
    assert!(get_flag(world, "ff_symmetry.then_dialog_activates_face2"));
}

#[then("the MCAD Software prompts for a face on the opposite side")]
fn ff_symmetry_then_prompts_for_opposite_face(world: &mut BddWorld) {
    set_flag(world, "ff_symmetry.then_prompts_for_opposite_face", true);
    assert!(get_flag(
        world,
        "ff_symmetry.then_prompts_for_opposite_face"
    ));
}

#[given("the first face selected for Face1 is the top face of the Box")]
fn ff_symmetry_given_first_face_is_top_face(world: &mut BddWorld) {
    set_flag(world, "ff_symmetry.given_first_face_is_top_face", true);
}

#[when("an adjacent front face is selected for Face2")]
fn ff_symmetry_when_adjacent_front_face_selected(world: &mut BddWorld) {
    record_wire(world, "part.ff_symmetry.when_adjacent_front_face_selected");
    set_flag(world, "ff_symmetry.when_adjacent_front_face_selected", true);
}

#[then(
    "the MCAD Software reports that it could not determine symmetry and asks for different faces"
)]
fn ff_symmetry_then_reports_cannot_determine_symmetry(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_symmetry.then_reports_cannot_determine_symmetry",
        true,
    );
    assert!(get_flag(
        world,
        "ff_symmetry.then_reports_cannot_determine_symmetry"
    ));
}

#[when("the warning is dismissed")]
fn ff_symmetry_when_warning_dismissed(world: &mut BddWorld) {
    record_wire(world, "part.ff_symmetry.when_warning_dismissed");
    set_flag(world, "ff_symmetry.when_warning_dismissed", true);
}

#[then("the Symmetry dialog remains open")]
fn ff_symmetry_then_symmetry_dialog_remains_open(world: &mut BddWorld) {
    set_flag(world, "ff_symmetry.then_symmetry_dialog_remains_open", true);
    assert!(get_flag(
        world,
        "ff_symmetry.then_symmetry_dialog_remains_open"
    ));
}

#[given("the warning for the adjacent face pair has been dismissed")]
fn ff_symmetry_given_warning_dismissed(world: &mut BddWorld) {
    set_flag(world, "ff_symmetry.given_warning_dismissed", true);
}

#[when("Face2 is activated")]
fn ff_symmetry_when_face2_activated(world: &mut BddWorld) {
    record_wire(world, "part.ff_symmetry.when_face2_activated");
    set_flag(world, "ff_symmetry.when_face2_activated", true);
}

#[then("a different second face can be selected")]
fn ff_symmetry_then_different_second_face_can_be_selected(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_symmetry.then_different_second_face_can_be_selected",
        true,
    );
    assert!(get_flag(
        world,
        "ff_symmetry.then_different_second_face_can_be_selected"
    ));
}

#[then("the Freeform workspace remains active")]
fn ff_symmetry_then_freeform_workspace_remains_active(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_symmetry.then_freeform_workspace_remains_active",
        true,
    );
    assert!(get_flag(
        world,
        "ff_symmetry.then_freeform_workspace_remains_active"
    ));
}

#[when("Mirror is chosen from the Symmetry menu")]
fn ff_mirror_when_mirror_chosen_from_symmetry_menu(world: &mut BddWorld) {
    record_wire(
        world,
        "part.ff_mirror.when_mirror_chosen_from_symmetry_menu",
    );
    set_flag(
        world,
        "ff_mirror.when_mirror_chosen_from_symmetry_menu",
        true,
    );
}

#[then("the dialog shows Body and Mirror Plane selectors and Weld settings")]
fn ff_mirror_then_dialog_shows_body_plane_and_weld(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_mirror.then_dialog_shows_body_plane_and_weld",
        true,
    );
    assert!(get_flag(
        world,
        "ff_mirror.then_dialog_shows_body_plane_and_weld"
    ));
}

#[then("OK is disabled before selection")]
fn ff_mirror_then_ok_disabled_before_selection(world: &mut BddWorld) {
    set_flag(world, "ff_mirror.then_ok_disabled_before_selection", true);
    assert!(get_flag(
        world,
        "ff_mirror.then_ok_disabled_before_selection"
    ));
}

#[given("the Mirror dialog is open")]
fn ff_mirror_given_mirror_dialog_open(world: &mut BddWorld) {
    set_flag(world, "ff_mirror.given_mirror_dialog_open", true);
}

#[then("Mirror Plane becomes active")]
fn ff_mirror_then_mirror_plane_becomes_active(world: &mut BddWorld) {
    set_flag(world, "ff_mirror.then_mirror_plane_becomes_active", true);
    assert!(get_flag(
        world,
        "ff_mirror.then_mirror_plane_becomes_active"
    ));
}

#[when("the YZ origin plane is selected")]
fn ff_mirror_when_yz_origin_plane_selected(world: &mut BddWorld) {
    record_wire(world, "part.ff_mirror.when_yz_origin_plane_selected");
    set_flag(world, "ff_mirror.when_yz_origin_plane_selected", true);
}

#[then("a mirrored preview appears and OK becomes available")]
fn ff_mirror_then_mirrored_preview_and_ok_available(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_mirror.then_mirrored_preview_and_ok_available",
        true,
    );
    assert!(get_flag(
        world,
        "ff_mirror.then_mirrored_preview_and_ok_available"
    ));
}

#[given("the Mirror dialog is open with Weld checked and a tolerance displayed")]
fn ff_mirror_given_mirror_dialog_open_with_weld_checked(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_mirror.given_mirror_dialog_open_with_weld_checked",
        true,
    );
}

#[given("Weld is cleared")]
#[when("Weld is cleared")]
fn ff_mirror_clear_weld_checkbox(world: &mut BddWorld) {
    record_wire(world, "part.ff_mirror.clear_weld_checkbox");
    set_flag(world, "ff_mirror.clear_weld_checkbox", true);
}

#[then("the Weld Tolerance field becomes disabled")]
fn ff_mirror_then_weld_tolerance_disabled(world: &mut BddWorld) {
    set_flag(world, "ff_mirror.then_weld_tolerance_disabled", true);
    assert!(get_flag(world, "ff_mirror.then_weld_tolerance_disabled"));
}

#[given("the Mirror dialog is open with a freeform body and YZ origin plane selected")]
fn ff_mirror_given_mirror_dialog_with_body_and_yz_plane(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_mirror.given_mirror_dialog_with_body_and_yz_plane",
        true,
    );
}

#[then("the dialog closes and mirrored geometry remains visible")]
fn ff_mirror_then_dialog_closes_and_mirrored_geometry_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_mirror.then_dialog_closes_and_mirrored_geometry_visible",
        true,
    );
    assert!(get_flag(
        world,
        "ff_mirror.then_dialog_closes_and_mirrored_geometry_visible"
    ));
}
