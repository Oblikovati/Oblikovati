// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `viewport_orientation_01` (#4307).

use crate::steps::shell::helpers::{step_check, step_op};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("animated view transitions are enabled")]
fn given_animation_enable_transitions(world: &mut BddWorld) {
    step_op(
        world,
        "viewport_orientation",
        "animation.enable_transitions",
    );
}

#[then("the camera moves through visible intermediate orientations toward the Top view")]
fn then_animation_camera_intermediates(world: &mut BddWorld) {
    step_check(
        world,
        "viewport_orientation",
        "animation.camera_intermediates",
    );
}

#[then("the model view and orientation control update consistently during the transition")]
fn then_animation_control_tracks_camera(world: &mut BddWorld) {
    step_check(
        world,
        "viewport_orientation",
        "animation.control_tracks_camera",
    );
}

#[then("the camera settles with the block shown from the Top")]
fn then_animation_animation_settles(world: &mut BddWorld) {
    step_check(world, "viewport_orientation", "animation.animation_settles");
}

#[then("the active document and model geometry remain unchanged")]
fn then_animation_original_solid_unchanged(world: &mut BddWorld) {
    step_check(
        world,
        "viewport_orientation",
        "animation.original_solid_unchanged",
    );
}

#[given("the orientation control has 50 percent inactive opacity")]
fn given_appearance_half_opacity(world: &mut BddWorld) {
    step_op(world, "viewport_orientation", "appearance.half_opacity");
}

#[when("I open the orientation control options and expand the inactive opacity list")]
#[when("the user opens the orientation control options and expands the inactive opacity list")]
fn when_appearance_expand_opacity(world: &mut BddWorld) {
    step_op(world, "viewport_orientation", "appearance.expand_opacity");
}

#[then("the list offers 0, 25, 50, 75 and 100 percent")]
fn then_appearance_opacity_rows(world: &mut BddWorld) {
    step_check(world, "viewport_orientation", "appearance.opacity_rows");
}

#[when("I choose 100 percent and confirm the options")]
#[when("the user chooses 100 percent and confirms the options")]
fn when_appearance_choose_opaque(world: &mut BddWorld) {
    step_op(world, "viewport_orientation", "appearance.choose_opaque");
}

#[when("I move the pointer away from the orientation control")]
#[when("the user moves the pointer away from the orientation control")]
#[when("I move the pointer away from the control")]
#[when("the user moves the pointer away from the control")]
fn when_appearance_pointer_away(world: &mut BddWorld) {
    step_op(world, "viewport_orientation", "appearance.pointer_away");
}

#[then("the inactive control appears more opaque than at 50 percent")]
fn then_appearance_more_opaque(world: &mut BddWorld) {
    step_check(world, "viewport_orientation", "appearance.more_opaque");
}

#[when("I reopen the options, choose 50 percent and confirm")]
#[when("the user reopens the options, chooses 50 percent and confirms")]
fn when_appearance_back_half(world: &mut BddWorld) {
    step_op(world, "viewport_orientation", "appearance.back_half");
}

#[then("the control returns to its earlier translucent appearance")]
fn then_appearance_translucent_again(world: &mut BddWorld) {
    step_check(
        world,
        "viewport_orientation",
        "appearance.translucent_again",
    );
}

#[given("the block is displayed obliquely in Orthographic projection")]
#[given("it is displayed obliquely in Orthographic projection")]
fn given_appearance_oblique_orthographic(world: &mut BddWorld) {
    step_op(
        world,
        "viewport_orientation",
        "appearance.oblique_orthographic",
    );
}

#[when("I open the orientation control context menu")]
#[when("I reopen the orientation control context menu")]
#[when("I reopen the orientation control menu")]
#[when("the user reopens the orientation control menu")]
#[when("the user opens the orientation control context menu")]
#[when("the user reopens the orientation control context menu")]
fn when_appearance_open_control_menu(world: &mut BddWorld) {
    step_op(
        world,
        "viewport_orientation",
        "appearance.open_control_menu",
    );
}

#[then("Orthographic is marked as the current projection")]
fn then_appearance_marks_orthographic(world: &mut BddWorld) {
    step_check(
        world,
        "viewport_orientation",
        "appearance.marks_orthographic",
    );
}

#[then("Perspective and Perspective with Ortho Faces are offered")]
fn then_appearance_offers_perspective(world: &mut BddWorld) {
    step_check(
        world,
        "viewport_orientation",
        "appearance.offers_perspective",
    );
}

#[when("I choose Perspective")]
#[when("the user chooses Perspective")]
fn when_appearance_choose_perspective(world: &mut BddWorld) {
    step_op(
        world,
        "viewport_orientation",
        "appearance.choose_perspective",
    );
}

#[then("the block remains visible in an oblique view with a changed projection")]
fn then_appearance_projection_changed(world: &mut BddWorld) {
    step_check(
        world,
        "viewport_orientation",
        "appearance.projection_changed",
    );
}

#[then("Perspective is marked as the current projection")]
fn then_appearance_marks_perspective(world: &mut BddWorld) {
    step_check(
        world,
        "viewport_orientation",
        "appearance.marks_perspective",
    );
}

#[when("I choose Orthographic")]
#[when("the user chooses Orthographic")]
fn when_appearance_choose_orthographic(world: &mut BddWorld) {
    step_op(
        world,
        "viewport_orientation",
        "appearance.choose_orthographic",
    );
}

#[then("the block returns to its orthographic appearance")]
fn then_appearance_orthographic_again(world: &mut BddWorld) {
    step_check(
        world,
        "viewport_orientation",
        "appearance.orthographic_again",
    );
}

#[when("I choose Perspective with Ortho Faces from the orientation control menu")]
#[when("the user chooses Perspective with Ortho Faces from the orientation control menu")]
fn when_appearance_choose_hybrid(world: &mut BddWorld) {
    step_op(world, "viewport_orientation", "appearance.choose_hybrid");
}

#[when("I select Top on the orientation control")]
#[when("the user selects Top on the orientation control")]
fn when_appearance_select_top_face(world: &mut BddWorld) {
    step_op(world, "viewport_orientation", "appearance.select_top_face");
}

#[then("the block is displayed face-on from the top")]
fn then_appearance_top_rectangle(world: &mut BddWorld) {
    step_check(world, "viewport_orientation", "appearance.top_rectangle");
}

#[then("Perspective with Ortho Faces is marked as the current mode")]
fn then_appearance_marks_hybrid(world: &mut BddWorld) {
    step_check(world, "viewport_orientation", "appearance.marks_hybrid");
}

#[then("the same part remains active in the top view")]
fn then_appearance_same_part_top(world: &mut BddWorld) {
    step_check(world, "viewport_orientation", "appearance.same_part_top");
}

#[given("a part is active in the MCAD Software with its Top view displayed")]
fn given_appearance_part_top_view(world: &mut BddWorld) {
    step_op(world, "viewport_orientation", "appearance.part_top_view");
}

#[given("the orientation compass is disabled")]
fn given_appearance_compass_disabled(world: &mut BddWorld) {
    step_op(world, "viewport_orientation", "appearance.compass_disabled");
}

#[when("I enable the compass and confirm the options")]
#[when("the user enables the compass and confirms the options")]
#[when("I disable the compass and confirm the options")]
#[when("the user disables the compass and confirms the options")]
fn when_appearance_toggle_compass(world: &mut BddWorld) {
    step_op(world, "viewport_orientation", "appearance.toggle_compass");
}

#[then(
    "a compass with north, east, south and west indicators appears around the orientation control"
)]
fn then_appearance_compass_shown(world: &mut BddWorld) {
    step_check(world, "viewport_orientation", "appearance.compass_shown");
}

#[then("the part remains in the Top view")]
fn then_appearance_stays_top(world: &mut BddWorld) {
    step_check(world, "viewport_orientation", "appearance.stays_top");
}

#[when("I reopen the orientation control options")]
#[when("the user reopens the orientation control options")]
fn when_appearance_reopen_options(world: &mut BddWorld) {
    step_op(world, "viewport_orientation", "appearance.reopen_options");
}

#[then("the compass option is checked and its north angle field is available")]
fn then_appearance_compass_checked(world: &mut BddWorld) {
    step_check(world, "viewport_orientation", "appearance.compass_checked");
}

#[then("the compass disappears")]
fn then_appearance_compass_gone(world: &mut BddWorld) {
    step_check(world, "viewport_orientation", "appearance.compass_gone");
}

#[then("the orientation control and the same part remain visible")]
fn then_appearance_control_and_part(world: &mut BddWorld) {
    step_check(world, "viewport_orientation", "appearance.control_and_part");
}

#[given("a rectangular block is active in the MCAD Software in Top view")]
fn given_behaviour_block_in_top(world: &mut BddWorld) {
    step_op(world, "viewport_orientation", "behaviour.block_in_top");
}

#[given("the compass is disabled and its north angle is 0 degrees")]
fn given_behaviour_compass_at_zero(world: &mut BddWorld) {
    step_op(world, "viewport_orientation", "behaviour.compass_at_zero");
}

#[when("I enable the compass and enter 90 degrees as the north angle")]
#[when("the user enables the compass and enters 90 degrees as the north angle")]
fn when_behaviour_enable_with_ninety(world: &mut BddWorld) {
    step_op(
        world,
        "viewport_orientation",
        "behaviour.enable_with_ninety",
    );
}
