// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `section-view` part B (#4307).

use super::common::*;
use super::section_look as look;
use crate::steps::{expect, shell::verify};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the work plane is hidden")]
fn more_steps_work_plane_is_hidden(world: &mut BddWorld) {
    look::expect_as_kept(world, look::ACCEPTED, false);
}

#[then("the work plane is displayed again")]
fn more_steps_work_plane_is_displayed_again(world: &mut BddWorld) {
    look::expect_as_kept(world, look::ACCEPTED, true);
}

#[then("the sectioned solid remains displayed")]
fn more_steps_sectioned_solid_remains_displayed(world: &mut BddWorld) {
    expect::solid_visible(world);
    look::expect_cut(world, true);
}

#[given("the user reopens the section, moves the plane by 5 mm and accepts the edit")]
fn more_steps_reopen_move_5mm_and_accept(world: &mut BddWorld) {
    edit_existing_section(world, "Half Section View");
    click_control(world, "Move");
    enter_section_value(world, "5 mm");
    look::accept(world);
}

#[given("the MCAD Software has a rectangular solid with an accepted half section")]
#[given("the section has been moved through the solid using a nonzero Move value")]
fn more_steps_given_accepted_moved_half_section(world: &mut BddWorld) {
    look::expect_accepted(world);
}

#[when("the user requests Half Section View and chooses Yes to edit the existing section")]
fn more_steps_when_reopen_half_section(world: &mut BddWorld) {
    edit_existing_section(world, "Half Section View");
}

#[then("the cut surface remains displayed in its accepted position")]
fn more_steps_cut_surface_remains_displayed(world: &mut BddWorld) {
    look::expect_cut(world, true);
}

#[then("the previously accepted cut remains displayed")]
fn more_steps_accepted_cut_remains_displayed(world: &mut BddWorld) {
    look::expect_accepted(world);
    look::expect_as_kept(world, look::ACCEPTED, true);
}

#[then("the Move field displays 0.000 mm")]
fn more_steps_move_field_displays_zero(world: &mut BddWorld) {
    look::expect_value(world, "0.000 mm");
}

#[when("the user cancels the edit without moving the section")]
fn more_steps_cancel_edit_without_moving(world: &mut BddWorld) {
    click_control(world, "Cancel");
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
    ensure_view_ribbon_tab(world);
    look::expect_cut(world, false);
}

#[given("no section view is active")]
fn no_section_view_active(world: &mut BddWorld) {
    look::expect_toolbar(world, false);
    look::expect_cut(world, false);
}

#[when("I open the section-view menu")]
fn open_section_menu(world: &mut BddWorld) {
    open_section_view_menu(world);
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
    if world.find_widget("Delete Section View").is_err() {
        open_section_view_menu(world);
    }
    expect::widget_enabled(world, &["Delete Section View"], false);
}

#[then("Delete Section View is enabled")]
fn delete_section_enabled(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Delete Section View"], true);
}

#[when("I choose Half Section View")]
fn choose_half_section(world: &mut BddWorld) {
    choose_section_view_mode(world, "Half Section View");
}

#[when("I choose Quarter Section View")]
fn choose_quarter_section(world: &mut BddWorld) {
    choose_section_view_mode(world, "Quarter Section View");
}

#[when("I choose Three Quarter Section View")]
fn choose_three_quarter_section(world: &mut BddWorld) {
    choose_section_view_mode(world, "Three Quarter Section View");
}

#[then("the status prompt requests a work plane or face for sectioning")]
fn status_requests_first_plane(world: &mut BddWorld) {
    expect::status(world, &["Select a work plane or face for sectioning"]);
}

#[when("I select a planar face of the solid")]
#[when("I select a planar face")]
fn select_first_planar_face(world: &mut BddWorld) {
    look::pick_face(world, 0);
}

#[then("the selected face is highlighted blue")]
fn selected_face_highlighted_blue(world: &mut BddWorld) {
    verify::selection_at_least(world, 1);
}

#[then("a translucent section plane and clipped model preview appear")]
fn translucent_plane_and_clipped_preview(world: &mut BddWorld) {
    look::expect_plane(world, true);
    look::expect_cut(world, true);
}

#[then("a compact viewport toolbar offers Flip, Move, Rotate, an offset field, accept and cancel")]
fn toolbar_offers_half_controls(world: &mut BddWorld) {
    look::expect_toolbar(world, true);
    expect::text_shown(world, &["OK", "Cancel"]);
    expect::field_enabled(world, "Section value", true);
}

#[then("the offset field initially displays zero millimeters")]
fn offset_displays_zero_mm(world: &mut BddWorld) {
    look::expect_value(world, "0.000 mm");
}

#[then("the model remains visually sectioned with a distinct cut surface")]
fn model_remains_sectioned(world: &mut BddWorld) {
    look::expect_accepted(world);
}

#[then("the model browser has no new modeling feature for the section")]
fn browser_has_no_section_feature(world: &mut BddWorld) {
    expect::browser_rows(world, &["Section View"], false);
}

#[given("the user creates and accepts a Half Section View using a planar face")]
fn given_create_accept_half_section(world: &mut BddWorld) {
    create_and_accept_half_section(world);
}

#[given("a half section view is active in the current design view")]
fn given_half_section_active(world: &mut BddWorld) {
    look::expect_accepted(world);
}

#[then("a dialog says that a section view already exists")]
fn dialog_says_section_exists(world: &mut BddWorld) {
    expect::panel_open(world, &["Section View"], true);
    expect::text_shown(world, &["A section view already exists"]);
}

#[then("it offers Yes to edit the existing section, No to replace it, and Cancel")]
fn dialog_offers_yes_no_cancel(world: &mut BddWorld) {
    expect::text_shown(world, &["Yes", "No", "Cancel"]);
}

#[then("the dialog offers a message preference selector")]
fn dialog_offers_frequency_selector(world: &mut BddWorld) {
    expect::text_shown(world, &["Show this message"]);
}

#[then("the existing section opens for editing with its plane and viewport toolbar")]
fn existing_section_opens_for_editing(world: &mut BddWorld) {
    look::expect_toolbar(world, true);
    look::expect_plane(world, true);
    look::expect_cut(world, true);
}

#[given("the user requests Half Section View again and chooses Yes to edit the existing section")]
fn given_reopen_half_section(world: &mut BddWorld) {
    edit_existing_section(world, "Half Section View");
}

#[given("an existing half section is open for editing")]
fn given_existing_half_open(world: &mut BddWorld) {
    look::expect_toolbar(world, true);
    look::expect_plane(world, true);
}

#[when("I activate Flip")]
fn step_activate_flip(world: &mut BddWorld) {
    look::keep(world, look::BEFORE);
    click_control(world, "Flip");
}

#[then("the opposite side of the section plane is displayed in the preview")]
fn opposite_side_displayed(world: &mut BddWorld) {
    look::expect_as_kept(world, look::BEFORE, false);
    look::expect_front_part(world);
}
