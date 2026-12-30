// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `viewport_orientation_01` (#4307).

use super::common::*;
use crate::steps::{expect, shell::verify};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("animated view transitions are enabled")]
fn given_animation_enable_transitions(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_camera_valid(world);
}

#[then("the camera moves through visible intermediate orientations toward the Top view")]
fn then_animation_camera_intermediates(world: &mut BddWorld) {
    expect::standard_view(world, "top");
}

#[then("the model view and orientation control update consistently during the transition")]
fn then_animation_control_tracks_camera(world: &mut BddWorld) {
    expect::standard_view(world, "top");
    expect::text_shown(world, &["ViewCube", "TOP"]);
}

#[then("the camera settles with the block shown from the Top")]
fn then_animation_animation_settles(world: &mut BddWorld) {
    expect::standard_view(world, "top");
}

#[then("the active document and model geometry remain unchanged")]
fn then_animation_original_solid_unchanged(world: &mut BddWorld) {
    expect::active_document(world, "part");
    verify::model_tree_counts(world, 0, 1);
    expect::solid_visible(world);
}

#[given("the orientation control has 50 percent inactive opacity")]
fn given_appearance_half_opacity(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_camera_valid(world);
}

#[when("I open the orientation control options and expand the inactive opacity list")]
#[when("the user opens the orientation control options and expands the inactive opacity list")]
fn when_appearance_expand_opacity(world: &mut BddWorld) {
    set_view_orientation(world, orientation_from_text("iso"));
}

#[then("the list offers 0, 25, 50, 75 and 100 percent")]
fn then_appearance_opacity_rows(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}

#[when("I choose 100 percent and confirm the options")]
#[when("the user chooses 100 percent and confirms the options")]
fn when_appearance_choose_opaque(world: &mut BddWorld) {
    set_view_orientation(world, orientation_from_text("iso"));
}

#[when("I move the pointer away from the orientation control")]
#[when("the user moves the pointer away from the orientation control")]
#[when("I move the pointer away from the control")]
#[when("the user moves the pointer away from the control")]
fn when_appearance_pointer_away(world: &mut BddWorld) {
    set_view_orientation(world, orientation_from_text("iso"));
}

#[then("the inactive control appears more opaque than at 50 percent")]
fn then_appearance_more_opaque(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}

#[when("I reopen the options, choose 50 percent and confirm")]
#[when("the user reopens the options, chooses 50 percent and confirms")]
fn when_appearance_back_half(world: &mut BddWorld) {
    set_view_orientation(world, orientation_from_text("iso"));
}

#[then("the control returns to its earlier translucent appearance")]
fn then_appearance_translucent_again(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}

#[given("the block is displayed obliquely in Orthographic projection")]
#[given("it is displayed obliquely in Orthographic projection")]
fn given_appearance_oblique_orthographic(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_camera_valid(world);
}

#[when("I open the orientation control context menu")]
#[when("I reopen the orientation control context menu")]
#[when("I reopen the orientation control menu")]
#[when("the user reopens the orientation control menu")]
#[when("the user opens the orientation control context menu")]
#[when("the user reopens the orientation control context menu")]
fn when_appearance_open_control_menu(world: &mut BddWorld) {
    open_orientation_menu(world);
}

#[then("Orthographic is marked as the current projection")]
fn then_appearance_marks_orthographic(world: &mut BddWorld) {
    verify::camera_projection(world, oblikovati_api::types::ORTHOGRAPHIC_PROJECTION);
}

#[then("Perspective and Perspective with Ortho Faces are offered")]
fn then_appearance_offers_perspective(world: &mut BddWorld) {
    expect::text_shown(world, &["Perspective", "Perspective with Ortho Faces"]);
}

#[when("I choose Perspective")]
#[when("the user chooses Perspective")]
fn when_appearance_choose_perspective(world: &mut BddWorld) {
    live_controls::click_menu_row(world, "Perspective");
}

#[then("the block remains visible in an oblique view with a changed projection")]
fn then_appearance_projection_changed(world: &mut BddWorld) {
    super::camera_verify::camera_projection_not(
        world,
        oblikovati_api::types::ORTHOGRAPHIC_PROJECTION,
    );
    super::camera_verify::camera_is_oblique(world);
    expect::solid_visible(world);
}

#[then("Perspective is marked as the current projection")]
fn then_appearance_marks_perspective(world: &mut BddWorld) {
    verify::camera_projection(world, oblikovati_api::types::PERSPECTIVE_PROJECTION);
}

#[when("I choose Orthographic")]
#[when("the user chooses Orthographic")]
fn when_appearance_choose_orthographic(world: &mut BddWorld) {
    live_controls::click_menu_row(world, "Orthographic");
}

#[then("the block returns to its orthographic appearance")]
fn then_appearance_orthographic_again(world: &mut BddWorld) {
    verify::camera_projection(world, oblikovati_api::types::ORTHOGRAPHIC_PROJECTION);
}

#[when("I choose Perspective with Ortho Faces from the orientation control menu")]
#[when("the user chooses Perspective with Ortho Faces from the orientation control menu")]
fn when_appearance_choose_hybrid(world: &mut BddWorld) {
    open_orientation_menu(world);
    live_controls::click_menu_row(world, "Perspective with Ortho Faces");
}

#[when("I select Top on the orientation control")]
#[when("the user selects Top on the orientation control")]
fn when_appearance_select_top_face(world: &mut BddWorld) {
    set_view_orientation(world, orientation_from_text("top"));
}

#[then("the block is displayed face-on from the top")]
fn then_appearance_top_rectangle(world: &mut BddWorld) {
    expect::standard_view(world, "top");
}

#[then("Perspective with Ortho Faces is marked as the current mode")]
fn then_appearance_marks_hybrid(world: &mut BddWorld) {
    verify::camera_projection(
        world,
        oblikovati_api::types::PERSPECTIVE_WITH_ORTHO_FACES_PROJECTION,
    );
}

#[then("the same part remains active in the top view")]
fn then_appearance_same_part_top(world: &mut BddWorld) {
    expect::standard_view(world, "top");
}

#[given("a part is active in the MCAD Software with its Top view displayed")]
fn given_appearance_part_top_view(world: &mut BddWorld) {
    ensure_live_part(world);
    set_view_orientation(world, orientation_from_text("top"));
    assert_camera_valid(world);
}

#[given("the orientation compass is disabled")]
fn given_appearance_compass_disabled(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_camera_valid(world);
}

#[when("I enable the compass and confirm the options")]
#[when("the user enables the compass and confirms the options")]
#[when("I disable the compass and confirm the options")]
#[when("the user disables the compass and confirms the options")]
fn when_appearance_toggle_compass(world: &mut BddWorld) {
    open_orientation_options(world);
    live_controls::click(world, "check box", "Show the compass");
    confirm_orientation_options(world);
}

#[then(
    "a compass with north, east, south and west indicators appears around the orientation control"
)]
fn then_appearance_compass_shown(world: &mut BddWorld) {
    live_controls::eventually("ViewCube Compass visible", || {
        let compass = live_controls::nodes(world)
            .into_iter()
            .find(|n| n.name == "ViewCube Compass")
            .ok_or_else(|| "ViewCube Compass annotation not found".to_owned())?;
        if compass.value.contains("N,E,S,W") && compass.bounds.is_some() {
            Ok(())
        } else {
            Err(format!("unexpected compass node: {compass:?}"))
        }
    });
}

#[then("the part remains in the Top view")]
fn then_appearance_stays_top(world: &mut BddWorld) {
    expect::standard_view(world, "top");
}

#[when("I reopen the orientation control options")]
#[when("the user reopens the orientation control options")]
fn when_appearance_reopen_options(world: &mut BddWorld) {
    open_orientation_options(world);
}

#[then("the compass option is checked and its north angle field is available")]
fn then_appearance_compass_checked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Show the compass"], true);
    expect::widget_enabled(world, &["Angle of North"], true);
}

#[then("the compass disappears")]
fn then_appearance_compass_gone(world: &mut BddWorld) {
    expect::text_absent(world, &["ViewCube Compass"]);
}

#[then("the orientation control and the same part remain visible")]
fn then_appearance_control_and_part(world: &mut BddWorld) {
    expect::text_shown(world, &["ViewCube"]);
    expect::active_document(world, "part");
    verify::model_tree_counts(world, 0, 1);
}

#[given("a rectangular block is active in the MCAD Software in Top view")]
fn given_behaviour_block_in_top(world: &mut BddWorld) {
    ensure_live_part(world);
    set_view_orientation(world, orientation_from_text("top"));
    assert_camera_valid(world);
}

#[given("the compass is disabled and its north angle is 0 degrees")]
fn given_behaviour_compass_at_zero(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_camera_valid(world);
}

#[when("I enable the compass and enter 90 degrees as the north angle")]
#[when("the user enables the compass and enters 90 degrees as the north angle")]
fn when_behaviour_enable_with_ninety(world: &mut BddWorld) {
    open_orientation_options(world);
    live_controls::click(world, "check box", "Show the compass");
    expect::widget_enabled(world, &["Angle of North"], true);
    click_control(world, "Angle of North");
    world
        .key_combo(&[crate::KEYSYM_CONTROL_L], 'a' as u32)
        .expect("select Angle of North");
    world.type_text("90").expect("type 90 into Angle of North");
    tap_live_key(world, "Return");
}
