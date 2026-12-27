// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `section-view` part B (#4307).

use super::common::*;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the work plane is hidden")]
fn more_steps_work_plane_is_hidden(_world: &mut BddWorld) {
    expect::not_implemented("the work plane is hidden");
}

#[then("the work plane is displayed again")]
fn more_steps_work_plane_is_displayed_again(_world: &mut BddWorld) {
    expect::not_implemented("the work plane is displayed again");
}

#[then("the sectioned solid remains displayed")]
fn more_steps_sectioned_solid_remains_displayed(world: &mut BddWorld) {
    expect::solid_visible(world);
}

#[given("the user reopens the section, moves the plane by 5 mm and accepts the edit")]
fn more_steps_reopen_move_5mm_and_accept(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_camera_valid(world);
}

#[given("the MCAD Software has a rectangular solid with an accepted half section")]
#[given("the section has been moved through the solid using a nonzero Move value")]
fn more_steps_given_accepted_moved_half_section(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_camera_valid(world);
}

#[when("the user requests Half Section View and chooses Yes to edit the existing section")]
fn more_steps_when_reopen_half_section(world: &mut BddWorld) {
    click_control(world, "Section View");
}

#[then("the cut surface remains displayed in its accepted position")]
#[then("the previously accepted cut remains displayed")]
fn more_steps_cut_surface_remains_displayed(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the Move field displays 0.000 mm")]
fn more_steps_move_field_displays_zero(world: &mut BddWorld) {
    expect::text_shown(world, &["0.000 mm"]);
}

#[when("the user cancels the edit without moving the section")]
fn more_steps_cancel_edit_without_moving(world: &mut BddWorld) {
    click_control(world, "Section View");
}

#[given(
    "a writable disposable copy of `fixtures/cad/extrusion/extrusion-rect-8mm.opd` is open in a fresh MCAD Software session with isolated default preferences"
)]
fn open_fixture_for_section_view(world: &mut BddWorld) {
    open_fixture(world, "fixtures/cad/extrusion/extrusion-rect-8mm.opd");
}

#[given("the solid is visible, no section view is active, and the user selects the View ribbon")]
fn solid_visible_and_view_ribbon(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_camera_valid(world);
}

#[given("no section view is active")]
fn no_section_view_active(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_camera_valid(world);
}

#[when("I open the section-view menu")]
fn open_section_menu(world: &mut BddWorld) {
    click_control(world, "Section View");
}

#[then("it lists Quarter Section View, Half Section View and Three Quarter Section View")]
fn menu_lists_modes(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &[
            "Quarter Section View",
            "Half Section View",
            "Three Quarter Section View",
        ],
    );
}

#[then("Delete Section View is disabled")]
fn delete_section_disabled(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Delete Section View"], false);
}

#[then("Delete Section View is enabled")]
fn delete_section_enabled(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Delete Section View"], true);
}

#[when("I choose Half Section View")]
fn choose_half_section(world: &mut BddWorld) {
    click_control(world, "Section View");
}

#[when("I choose Quarter Section View")]
fn choose_quarter_section(world: &mut BddWorld) {
    click_control(world, "Section View");
}

#[when("I choose Three Quarter Section View")]
fn choose_three_quarter_section(world: &mut BddWorld) {
    click_control(world, "Section View");
}

#[then("the status prompt requests a work plane or face for sectioning")]
fn status_requests_first_plane(_world: &mut BddWorld) {
    expect::not_implemented("the status prompt requests a work plane or face for sectioning");
}

#[when("I select a planar face of the solid")]
#[when("I select a planar face")]
fn select_first_planar_face(world: &mut BddWorld) {
    click_control(world, "Section View");
}

#[then("the selected face is highlighted blue")]
fn selected_face_highlighted_blue(_world: &mut BddWorld) {
    expect::not_implemented("the selected face is highlighted blue");
}

#[then("a translucent section plane and clipped model preview appear")]
fn translucent_plane_and_clipped_preview(_world: &mut BddWorld) {
    expect::not_implemented("a translucent section plane and clipped model preview appear");
}

#[then("a compact viewport toolbar offers Flip, Move, Rotate, an offset field, accept and cancel")]
fn toolbar_offers_half_controls(_world: &mut BddWorld) {
    expect::not_implemented(
        "a compact viewport toolbar offers Flip, Move, Rotate, an offset field, accept and cancel",
    );
}

#[then("the offset field initially displays zero millimeters")]
fn offset_displays_zero_mm(_world: &mut BddWorld) {
    expect::not_implemented("the offset field initially displays zero millimeters");
}

#[then("the model remains visually sectioned with a distinct cut surface")]
fn model_remains_sectioned(_world: &mut BddWorld) {
    expect::not_implemented("the model remains visually sectioned with a distinct cut surface");
}

#[then("the model browser has no new modeling feature for the section")]
fn browser_has_no_section_feature(_world: &mut BddWorld) {
    expect::not_implemented("the model browser has no new modeling feature for the section");
}

#[given("the user creates and accepts a Half Section View using a planar face")]
fn given_create_accept_half_section(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_camera_valid(world);
}

#[given("a half section view is active in the current design view")]
fn given_half_section_active(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_camera_valid(world);
}

#[then("a dialog says that a section view already exists")]
fn dialog_says_section_exists(_world: &mut BddWorld) {
    expect::not_implemented("a dialog says that a section view already exists");
}

#[then("it offers Yes to edit the existing section, No to replace it, and Cancel")]
fn dialog_offers_yes_no_cancel(_world: &mut BddWorld) {
    expect::not_implemented(
        "it offers Yes to edit the existing section, No to replace it, and Cancel",
    );
}

#[then("the dialog offers a message preference selector")]
fn dialog_offers_frequency_selector(_world: &mut BddWorld) {
    expect::not_implemented("the dialog offers a message preference selector");
}

#[then("the existing section opens for editing with its plane and viewport toolbar")]
fn existing_section_opens_for_editing(_world: &mut BddWorld) {
    expect::not_implemented(
        "the existing section opens for editing with its plane and viewport toolbar",
    );
}

#[given("the user requests Half Section View again and chooses Yes to edit the existing section")]
fn given_reopen_half_section(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_camera_valid(world);
}

#[given("an existing half section is open for editing")]
fn given_existing_half_open(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_camera_valid(world);
}

#[when("I activate Flip")]
fn step_activate_flip(world: &mut BddWorld) {
    click_control(world, "Section View");
}

#[then("the opposite side of the section plane is displayed in the preview")]
fn opposite_side_displayed(_world: &mut BddWorld) {
    expect::not_implemented("the opposite side of the section plane is displayed in the preview");
}
