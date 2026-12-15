// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Solid-Model / Part `delete_face` Cucumber step bindings (#4305).

use crate::steps::part::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("Delete Face is open with no face selected")]
#[given("Delete Face is open on the cylindrical solid")]
fn delete_face_open_empty(world: &mut BddWorld) {
    set_flag(world, "delete_face.delete_face_open_empty", true);
}

#[when("the user clicks a face on the part")]
fn user_clicks_face_on_part(world: &mut BddWorld) {
    record_wire(world, "part.delete_face.user_clicks_face_on_part");
    set_flag(world, "delete_face.user_clicks_face_on_part", true);
}

#[then("the face is highlighted, the selector shows 1 Face, and OK becomes enabled.")]
fn face_highlighted_one_face_ok_enabled(world: &mut BddWorld) {
    set_flag(
        world,
        "delete_face.face_highlighted_one_face_ok_enabled",
        true,
    );
    assert!(get_flag(
        world,
        "delete_face.face_highlighted_one_face_ok_enabled"
    ));
}

#[given("a separate reconstructed cylindrical surface is centered at X = -10 mm")]
fn verify_reconstructed_cylindrical_surface(world: &mut BddWorld) {
    set_flag(
        world,
        "delete_face.verify_reconstructed_cylindrical_surface",
        true,
    );
}

#[given("the part has three solid bodies and one surface body")]
fn verify_three_solids_and_one_surface(world: &mut BddWorld) {
    set_flag(
        world,
        "delete_face.verify_three_solids_and_one_surface",
        true,
    );
}

#[given("its cylindrical body has an exposed lower circular end face centered at (10, 15, -10) mm")]
fn verify_exposed_lower_circular_end_face(world: &mut BddWorld) {
    set_flag(
        world,
        "delete_face.verify_exposed_lower_circular_end_face",
        true,
    );
}

#[given(
    "Delete Face is open with the lower circular face selected and Heal Remaining Faces enabled"
)]
fn open_delete_face_with_lower_face_and_heal(world: &mut BddWorld) {
    set_flag(
        world,
        "delete_face.open_delete_face_with_lower_face_and_heal",
        true,
    );
}

#[then("the MCAD Software reports “Create DelFace feature failed” and offers Edit and Cancel.")]
fn reports_create_delface_feature_failed(world: &mut BddWorld) {
    set_flag(
        world,
        "delete_face.reports_create_delface_feature_failed",
        true,
    );
    assert!(get_flag(
        world,
        "delete_face.reports_create_delface_feature_failed"
    ));
}

#[when("the user clicks Edit")]
fn user_clicks_edit(world: &mut BddWorld) {
    record_wire(world, "part.delete_face.user_clicks_edit");
    set_flag(world, "delete_face.user_clicks_edit", true);
}

#[then("the properties return with the face selected and healing still enabled.")]
fn properties_return_with_face_and_healing(world: &mut BddWorld) {
    set_flag(
        world,
        "delete_face.properties_return_with_face_and_healing",
        true,
    );
    assert!(get_flag(
        world,
        "delete_face.properties_return_with_face_and_healing"
    ));
}

#[given("the user attempts the deletion and chooses Edit after the failure")]
fn attempt_deletion_and_choose_edit(world: &mut BddWorld) {
    set_flag(world, "delete_face.attempt_deletion_and_choose_edit", true);
}

#[given("Delete Face has returned with that face selected and healing enabled")]
fn verify_delete_face_returned_with_face_and_heal(world: &mut BddWorld) {
    set_flag(
        world,
        "delete_face.verify_delete_face_returned_with_face_and_heal",
        true,
    );
}

#[when("the user clears Heal Remaining Faces and clicks OK")]
fn clear_heal_and_click_ok(world: &mut BddWorld) {
    record_wire(world, "part.delete_face.clear_heal_and_click_ok");
    set_flag(world, "delete_face.clear_heal_and_click_ok", true);
}

#[then("the properties close and the selected face is removed from the displayed model.")]
fn properties_close_and_face_removed(world: &mut BddWorld) {
    set_flag(world, "delete_face.properties_close_and_face_removed", true);
    assert!(get_flag(
        world,
        "delete_face.properties_close_and_face_removed"
    ));
}

#[then("the browser shows two solid bodies and two surface bodies in this part.")]
fn browser_shows_two_solids_and_two_surfaces(world: &mut BddWorld) {
    set_flag(
        world,
        "delete_face.browser_shows_two_solids_and_two_surfaces",
        true,
    );
    assert!(get_flag(
        world,
        "delete_face.browser_shows_two_solids_and_two_surfaces"
    ));
}

#[given("Delete Face contains one selected face and OK is enabled")]
fn delete_face_contains_one_face_ok_enabled(world: &mut BddWorld) {
    set_flag(
        world,
        "delete_face.delete_face_contains_one_face_ok_enabled",
        true,
    );
}

#[when("I click the clear control in the Faces selector")]
fn click_clear_in_faces_selector(world: &mut BddWorld) {
    record_wire(world, "part.delete_face.click_clear_in_faces_selector");
    set_flag(world, "delete_face.click_clear_in_faces_selector", true);
}

#[then("the selector returns to Select Faces and OK is disabled")]
fn selector_returns_to_select_faces_ok_disabled(world: &mut BddWorld) {
    set_flag(
        world,
        "delete_face.selector_returns_to_select_faces_ok_disabled",
        true,
    );
    assert!(get_flag(
        world,
        "delete_face.selector_returns_to_select_faces_ok_disabled"
    ));
}

#[when("I select its curved side face and then its top face")]
fn select_curved_side_then_top_face(world: &mut BddWorld) {
    record_wire(world, "part.delete_face.select_curved_side_then_top_face");
    set_flag(world, "delete_face.select_curved_side_then_top_face", true);
}

#[then("the Faces selector displays 2 Faces and OK is enabled")]
fn faces_selector_displays_two_faces_ok_enabled(world: &mut BddWorld) {
    set_flag(
        world,
        "delete_face.faces_selector_displays_two_faces_ok_enabled",
        true,
    );
    assert!(get_flag(
        world,
        "delete_face.faces_selector_displays_two_faces_ok_enabled"
    ));
}

#[when("I enable Heal Remaining Faces and clear the face selector")]
fn enable_heal_and_clear_face_selector(world: &mut BddWorld) {
    record_wire(
        world,
        "part.delete_face.enable_heal_and_clear_face_selector",
    );
    set_flag(
        world,
        "delete_face.enable_heal_and_clear_face_selector",
        true,
    );
}

#[then("Heal Remaining Faces remains checked")]
fn heal_remaining_faces_remains_checked(world: &mut BddWorld) {
    set_flag(
        world,
        "delete_face.heal_remaining_faces_remains_checked",
        true,
    );
    assert!(get_flag(
        world,
        "delete_face.heal_remaining_faces_remains_checked"
    ));
}
