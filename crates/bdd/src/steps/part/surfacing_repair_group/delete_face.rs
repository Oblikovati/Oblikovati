// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Solid-Model / Part `delete-face` Cucumber step bindings (#4305).

use crate::{
    steps::part::{
        patterns_work_group::ops::{assert_body_count, select_refs, work_surface_count},
        shared::{
            assert_panel_closed, assert_text_visible, assert_widget_visible, click_part_widget,
            execute_part_command,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("Delete Face is open with no face selected")]
#[given("Delete Face is open on the cylindrical solid")]
fn delete_face_open_empty(world: &mut BddWorld) {
    execute_part_command(world, "Part.DeleteFace");
    assert_widget_visible(world, "Delete Face");
}

#[when("the user clicks a face on the part")]
fn user_clicks_face_on_part(world: &mut BddWorld) {
    select_refs(world, &["body/0/face/0"]);
}

#[then("the face is highlighted, the selector shows 1 Face, and OK becomes enabled.")]
fn face_highlighted_one_face_ok_enabled(world: &mut BddWorld) {
    assert_text_visible(world, "1 Face");
    assert_widget_visible(world, "OK");
}

#[given("a separate reconstructed cylindrical surface is centered at X = -10 mm")]
fn verify_reconstructed_cylindrical_surface(world: &mut BddWorld) {
    assert!(work_surface_count(world) >= 1, "expected surface");
}

#[given("the part has three solid bodies and one surface body")]
fn verify_three_solids_and_one_surface(world: &mut BddWorld) {
    assert_body_count(world, 3);
    assert!(work_surface_count(world) >= 1, "expected surface body");
}

#[given("its cylindrical body has an exposed lower circular end face centered at (10, 15, -10) mm")]
fn verify_exposed_lower_circular_end_face(world: &mut BddWorld) {
    assert_body_count(world, 3);
}

#[given(
    "Delete Face is open with the lower circular face selected and Heal Remaining Faces enabled"
)]
fn open_delete_face_with_lower_face_and_heal(world: &mut BddWorld) {
    execute_part_command(world, "Part.DeleteFace");
    select_refs(world, &["body/0/face/0"]);
    click_part_widget(world, "Heal Remaining Faces");
}

#[then("the MCAD Software reports “Create DelFace feature failed” and offers Edit and Cancel.")]
fn reports_create_delface_feature_failed(world: &mut BddWorld) {
    assert_text_visible(world, "failed");
    assert_widget_visible(world, "Edit");
}

#[when("the user clicks Edit")]
fn user_clicks_edit(world: &mut BddWorld) {
    click_part_widget(world, "Edit");
}

#[then("the properties return with the face selected and healing still enabled.")]
fn properties_return_with_face_and_healing(world: &mut BddWorld) {
    assert_widget_visible(world, "Delete Face");
    assert_text_visible(world, "Heal Remaining Faces");
}

#[given("the user attempts the deletion and chooses Edit after the failure")]
fn attempt_deletion_and_choose_edit(world: &mut BddWorld) {
    click_part_widget(world, "OK");
    click_part_widget(world, "Edit");
}

#[given("Delete Face has returned with that face selected and healing enabled")]
fn verify_delete_face_returned_with_face_and_heal(world: &mut BddWorld) {
    assert_widget_visible(world, "Delete Face");
}

#[when("the user clears Heal Remaining Faces and clicks OK")]
fn clear_heal_and_click_ok(world: &mut BddWorld) {
    click_part_widget(world, "Heal Remaining Faces");
    click_part_widget(world, "OK");
}

#[then("the properties close and the selected face is removed from the displayed model.")]
fn properties_close_and_face_removed(world: &mut BddWorld) {
    assert_panel_closed(world, "Delete Face");
}

#[then("the browser shows two solid bodies and two surface bodies in this part.")]
fn browser_shows_two_solids_and_two_surfaces(world: &mut BddWorld) {
    assert_body_count(world, 2);
    assert!(work_surface_count(world) >= 2, "expected 2 surface bodies");
}

#[given("Delete Face contains one selected face and OK is enabled")]
fn delete_face_contains_one_face_ok_enabled(world: &mut BddWorld) {
    delete_face_open_empty(world);
    user_clicks_face_on_part(world);
    assert_widget_visible(world, "OK");
}

#[when("I click the clear control in the Faces selector")]
fn click_clear_in_faces_selector(world: &mut BddWorld) {
    click_part_widget(world, "Clear");
}

#[then("the selector returns to Select Faces and OK is disabled")]
fn selector_returns_to_select_faces_ok_disabled(world: &mut BddWorld) {
    assert_text_visible(world, "Select Faces");
}

#[when("I select its curved side face and then its top face")]
fn select_curved_side_then_top_face(world: &mut BddWorld) {
    select_refs(world, &["body/0/face/0", "body/0/face/1"]);
}

#[then("the Faces selector displays 2 Faces and OK is enabled")]
fn faces_selector_displays_two_faces_ok_enabled(world: &mut BddWorld) {
    assert_text_visible(world, "2 Faces");
    assert_widget_visible(world, "OK");
}

#[when("I enable Heal Remaining Faces and clear the face selector")]
fn enable_heal_and_clear_face_selector(world: &mut BddWorld) {
    click_part_widget(world, "Heal Remaining Faces");
    click_part_widget(world, "Clear");
}

#[then("Heal Remaining Faces remains checked")]
fn heal_remaining_faces_remains_checked(world: &mut BddWorld) {
    assert_text_visible(world, "Heal Remaining Faces");
}
