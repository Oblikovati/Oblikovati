// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `section-view` part B (#4307).

use crate::{
    steps::shell::helpers::{step_check, step_op},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[then("the work plane is hidden")]
fn more_steps_work_plane_is_hidden(world: &mut BddWorld) {
    step_check(world, "section_view", "more_steps_work_plane_is_hidden");
}

#[then("the work plane is displayed again")]
fn more_steps_work_plane_is_displayed_again(world: &mut BddWorld) {
    step_check(
        world,
        "section_view",
        "more_steps_work_plane_is_displayed_again",
    );
}

#[then("the sectioned solid remains displayed")]
fn more_steps_sectioned_solid_remains_displayed(world: &mut BddWorld) {
    step_check(
        world,
        "section_view",
        "more_steps_sectioned_solid_remains_displayed",
    );
}

#[given("the user reopens the section, moves the plane by 5 mm and accepts the edit")]
fn more_steps_reopen_move_5mm_and_accept(world: &mut BddWorld) {
    step_op(
        world,
        "section_view",
        "more_steps_reopen_move_5mm_and_accept",
    );
}

#[given("the MCAD Software has a rectangular solid with an accepted half section")]
#[given("the section has been moved through the solid using a nonzero Move value")]
fn more_steps_given_accepted_moved_half_section(world: &mut BddWorld) {
    step_op(
        world,
        "section_view",
        "more_steps_given_accepted_moved_half_section",
    );
}

#[when("the user requests Half Section View and chooses Yes to edit the existing section")]
fn more_steps_when_reopen_half_section(world: &mut BddWorld) {
    step_op(world, "section_view", "more_steps_when_reopen_half_section");
}

#[then("the cut surface remains displayed in its accepted position")]
#[then("the previously accepted cut remains displayed")]
fn more_steps_cut_surface_remains_displayed(world: &mut BddWorld) {
    step_check(
        world,
        "section_view",
        "more_steps_cut_surface_remains_displayed",
    );
}

#[then("the Move field displays 0.000 mm")]
fn more_steps_move_field_displays_zero(world: &mut BddWorld) {
    step_check(world, "section_view", "more_steps_move_field_displays_zero");
}

#[when("the user cancels the edit without moving the section")]
fn more_steps_cancel_edit_without_moving(world: &mut BddWorld) {
    step_op(
        world,
        "section_view",
        "more_steps_cancel_edit_without_moving",
    );
}

#[given(
    "a writable disposable copy of `fixtures/cad/extrusion/extrusion-rect-8mm.opd` is open in a fresh MCAD Software session with isolated default preferences"
)]
fn open_fixture_for_section_view(world: &mut BddWorld) {
    step_op(world, "section_view", "open_fixture_for_section_view");
}

#[given("the solid is visible, no section view is active, and the user selects the View ribbon")]
fn solid_visible_and_view_ribbon(world: &mut BddWorld) {
    step_op(world, "section_view", "solid_visible_and_view_ribbon");
}

#[given("no section view is active")]
fn no_section_view_active(world: &mut BddWorld) {
    step_op(world, "section_view", "no_section_view_active");
}

#[when("I open the section-view menu")]
fn step_open_section_menu(world: &mut BddWorld) {
    step_op(world, "section_view", "step_open_section_menu");
}

#[then("it lists Quarter Section View, Half Section View and Three Quarter Section View")]
fn menu_lists_modes(world: &mut BddWorld) {
    step_check(world, "section_view", "menu_lists_modes");
}

#[then("Delete Section View is disabled")]
fn delete_section_disabled(world: &mut BddWorld) {
    step_check(world, "section_view", "delete_section_disabled");
}

#[then("Delete Section View is enabled")]
fn delete_section_enabled(world: &mut BddWorld) {
    step_check(world, "section_view", "delete_section_enabled");
}

#[when("I choose Half Section View")]
fn choose_half_section(world: &mut BddWorld) {
    step_op(world, "section_view", "choose_half_section");
}

#[when("I choose Quarter Section View")]
fn choose_quarter_section(world: &mut BddWorld) {
    step_op(world, "section_view", "choose_quarter_section");
}

#[when("I choose Three Quarter Section View")]
fn choose_three_quarter_section(world: &mut BddWorld) {
    step_op(world, "section_view", "choose_three_quarter_section");
}

#[then("the status prompt requests a work plane or face for sectioning")]
fn status_requests_first_plane(world: &mut BddWorld) {
    step_check(world, "section_view", "status_requests_first_plane");
}

#[when("I select a planar face of the solid")]
#[when("I select a planar face")]
fn select_first_planar_face(world: &mut BddWorld) {
    step_op(world, "section_view", "select_first_planar_face");
}

#[then("the selected face is highlighted blue")]
fn selected_face_highlighted_blue(world: &mut BddWorld) {
    step_check(world, "section_view", "selected_face_highlighted_blue");
}

#[then("a translucent section plane and clipped model preview appear")]
fn translucent_plane_and_clipped_preview(world: &mut BddWorld) {
    step_check(
        world,
        "section_view",
        "translucent_plane_and_clipped_preview",
    );
}

#[then("a compact viewport toolbar offers Flip, Move, Rotate, an offset field, accept and cancel")]
fn toolbar_offers_half_controls(world: &mut BddWorld) {
    step_check(world, "section_view", "toolbar_offers_half_controls");
}

#[then("the offset field initially displays zero millimeters")]
fn offset_displays_zero_mm(world: &mut BddWorld) {
    step_check(world, "section_view", "offset_displays_zero_mm");
}

#[then("the model remains visually sectioned with a distinct cut surface")]
fn model_remains_sectioned(world: &mut BddWorld) {
    step_check(world, "section_view", "model_remains_sectioned");
}

#[then("the model browser has no new modeling feature for the section")]
fn browser_has_no_section_feature(world: &mut BddWorld) {
    step_check(world, "section_view", "browser_has_no_section_feature");
}

#[given("the user creates and accepts a Half Section View using a planar face")]
fn given_create_accept_half_section(world: &mut BddWorld) {
    step_op(world, "section_view", "given_create_accept_half_section");
}

#[given("a half section view is active in the current design view")]
fn given_half_section_active(world: &mut BddWorld) {
    step_op(world, "section_view", "given_half_section_active");
}

#[then("a dialog says that a section view already exists")]
fn dialog_says_section_exists(world: &mut BddWorld) {
    step_check(world, "section_view", "dialog_says_section_exists");
}

#[then("it offers Yes to edit the existing section, No to replace it, and Cancel")]
fn dialog_offers_yes_no_cancel(world: &mut BddWorld) {
    step_check(world, "section_view", "dialog_offers_yes_no_cancel");
}

#[then("the dialog offers a message preference selector")]
fn dialog_offers_frequency_selector(world: &mut BddWorld) {
    step_check(world, "section_view", "dialog_offers_frequency_selector");
}

#[then("the existing section opens for editing with its plane and viewport toolbar")]
fn existing_section_opens_for_editing(world: &mut BddWorld) {
    step_check(world, "section_view", "existing_section_opens_for_editing");
}

#[given("the user requests Half Section View again and chooses Yes to edit the existing section")]
fn given_reopen_half_section(world: &mut BddWorld) {
    step_op(world, "section_view", "given_reopen_half_section");
}

#[given("an existing half section is open for editing")]
fn given_existing_half_open(world: &mut BddWorld) {
    step_op(world, "section_view", "given_existing_half_open");
}

#[when("I activate Flip")]
fn step_activate_flip(world: &mut BddWorld) {
    step_op(world, "section_view", "step_activate_flip");
}

#[then("the opposite side of the section plane is displayed in the preview")]
fn opposite_side_displayed(world: &mut BddWorld) {
    step_check(world, "section_view", "opposite_side_displayed");
}
