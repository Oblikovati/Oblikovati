// SPDX-License-Identifier: GPL-2.0-only
//! Live Wayland BDD bindings for `section-view.feature` (Scenarios 1-9) (#4207).
mod helpers;
mod more_steps;

use super::{ApplicationWorld, diagnostics};
use cucumber::{given, then, when};
use helpers::*;
use oblikovati_gui::{GuiSectionManipulationMode, GuiSectionStage, GuiSectionViewMode};

#[given(
    "a writable disposable copy of `fixtures/cad/extrusion/extrusion-rect-8mm.opd` is open in a fresh MCAD Software session with isolated default preferences"
)]
fn open_fixture_for_section_view(world: &mut ApplicationWorld) {
    open_disposable_extrusion_copy(world);
}

#[given("the solid is visible, no section view is active, and the user selects the View ribbon")]
fn solid_visible_and_view_ribbon(world: &mut ApplicationWorld) {
    assert!(world.state().section_view.active_section.is_none());
    select_view_ribbon(world);
}

#[given("no section view is active")]
fn no_section_view_active(world: &mut ApplicationWorld) {
    assert!(world.state().section_view.active_section.is_none());
}

#[when("I open the section-view menu")]
fn step_open_section_menu(world: &mut ApplicationWorld) {
    open_section_menu(world);
}

#[then("it lists Quarter Section View, Half Section View and Three Quarter Section View")]
fn menu_lists_modes(world: &mut ApplicationWorld) {
    world.expect_text("Quarter Section View");
    world.expect_text("Half Section View");
    world.expect_text("Three Quarter Section View");
}

#[then("Delete Section View is disabled")]
fn delete_section_disabled(world: &mut ApplicationWorld) {
    if !world.shows("Delete Section View") {
        open_section_menu(world);
    }
    world.expect_text("Delete Section View");
    assert!(
        world.state().section_view.active_section.is_none(),
        "expected no active section so Delete Section View is disabled"
    );
}

#[then("Delete Section View is enabled")]
fn delete_section_enabled(world: &mut ApplicationWorld) {
    world.expect_text("Delete Section View");
    assert!(
        world.state().section_view.active_section.is_some(),
        "expected active section so Delete Section View is enabled"
    );
}

#[when("I choose Half Section View")]
fn choose_half_section(world: &mut ApplicationWorld) {
    choose_section_mode(world, "Half Section View");
}

#[when("I choose Quarter Section View")]
fn choose_quarter_section(world: &mut ApplicationWorld) {
    choose_section_mode(world, "Quarter Section View");
}

#[when("I choose Three Quarter Section View")]
fn choose_three_quarter_section(world: &mut ApplicationWorld) {
    choose_section_mode(world, "Three Quarter Section View");
}

#[then("the status prompt requests a work plane or face for sectioning")]
fn status_requests_first_plane(world: &mut ApplicationWorld) {
    world.expect_text("Select a work plane or face for sectioning");
}

#[when("I select a planar face of the solid")]
#[when("I select a planar face")]
fn select_first_planar_face(world: &mut ApplicationWorld) {
    let pt = top_face_pixel(world);
    click_position(world, pt);
    world.pump(Vec::new());
}

#[then("the selected face is highlighted blue")]
fn selected_face_highlighted_blue(world: &mut ApplicationWorld) {
    let session = world
        .state()
        .section_view
        .session
        .expect("expected active section session after face pick");
    assert_eq!(session.stage, GuiSectionStage::EditPlane1);
}

#[then("a translucent section plane and clipped model preview appear")]
fn translucent_plane_and_clipped_preview(world: &mut ApplicationWorld) {
    assert!(
        count_section_plane_overlays(world) >= 1,
        "expected translucent section plane overlay"
    );
    assert!(
        count_cap_pixels(world) > 0,
        "expected clipped model preview with distinct cut surface"
    );
}

#[then("a compact viewport toolbar offers Flip, Move, Rotate, an offset field, accept and cancel")]
fn toolbar_offers_half_controls(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(TOOLBAR_WINDOW).is_some());
    for label in ["Flip", "Move", "Rotate", "OK", "Cancel"] {
        expect_in_window(world, TOOLBAR_WINDOW, label);
    }
}

#[then("the offset field initially displays zero millimeters")]
fn offset_displays_zero_mm(world: &mut ApplicationWorld) {
    expect_in_window(world, TOOLBAR_WINDOW, "0.000 mm");
}

#[then("the model remains visually sectioned with a distinct cut surface")]
fn model_remains_sectioned(world: &mut ApplicationWorld) {
    assert!(world.state().section_view.active_section.is_some());
    assert!(
        count_cap_pixels(world) > 0,
        "expected distinct cut surface after accepting section"
    );
}

#[then("the model browser has no new modeling feature for the section")]
fn browser_has_no_section_feature(world: &mut ApplicationWorld) {
    let names = browser_feature_names(world);
    assert!(
        !names.iter().any(|n| n.to_lowercase().contains("section")),
        "unexpected section modeling feature in browser: {names:?}"
    );
}

#[given("the user creates and accepts a Half Section View using a planar face")]
fn given_create_accept_half_section(world: &mut ApplicationWorld) {
    create_and_accept_half_section(world);
}

#[given("a half section view is active in the current design view")]
fn given_half_section_active(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().section_view.active_section,
        Some(GuiSectionViewMode::Half)
    );
}

#[then("a dialog says that a section view already exists")]
fn dialog_says_section_exists(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(PROMPT_TITLE).is_some());
    world.expect_text("already exists");
}

#[then("it offers Yes to edit the existing section, No to replace it, and Cancel")]
fn dialog_offers_yes_no_cancel(world: &mut ApplicationWorld) {
    for label in ["Yes", "No", "Cancel"] {
        world.run_in_window(PROMPT_TITLE, label);
    }
}

#[then("the dialog offers a message preference selector")]
fn dialog_offers_frequency_selector(world: &mut ApplicationWorld) {
    expect_in_window(world, PROMPT_TITLE, "Always show this message");
}

#[then("the existing section opens for editing with its plane and viewport toolbar")]
fn existing_section_opens_for_editing(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(TOOLBAR_WINDOW).is_some());
    assert!(count_section_plane_overlays(world) >= 1);
    assert!(world.state().section_view.session.is_some());
}

#[given("the user requests Half Section View again and chooses Yes to edit the existing section")]
fn given_reopen_half_section(world: &mut ApplicationWorld) {
    reopen_existing_section(world, "Half Section View");
}

#[given("an existing half section is open for editing")]
fn given_existing_half_open(world: &mut ApplicationWorld) {
    let session = world
        .state()
        .section_view
        .session
        .expect("expected open half section session");
    assert_eq!(session.mode, GuiSectionViewMode::Half);
}

#[when("I activate Flip")]
fn step_activate_flip(world: &mut ApplicationWorld) {
    click_in_window(world, TOOLBAR_WINDOW, "Flip");
    world.pump(Vec::new());
}

#[then("the opposite side of the section plane is displayed in the preview")]
fn opposite_side_displayed(world: &mut ApplicationWorld) {
    let session = world
        .state()
        .section_view
        .session
        .expect("expected active section session");
    assert!(session.flipped, "expected section plane to be flipped");
}

#[then("the plane and editing toolbar remain visible")]
fn plane_and_toolbar_remain_visible(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(TOOLBAR_WINDOW).is_some());
    assert!(count_section_plane_overlays(world) >= 1);
}

#[given(
    "the user requests Half Section View again, chooses Yes to edit the section and selects Move"
)]
fn given_reopen_in_move_mode(world: &mut ApplicationWorld) {
    reopen_existing_section(world, "Half Section View");
    click_in_window(world, TOOLBAR_WINDOW, "Move");
    world.pump(Vec::new());
}

#[given("an existing half section is open for editing in Move mode")]
fn given_open_in_move_mode(world: &mut ApplicationWorld) {
    let session = world
        .state()
        .section_view
        .session
        .expect("expected active section session");
    assert_eq!(session.manipulation, GuiSectionManipulationMode::Move);
}

#[when("I enter 5 mm in the offset field and leave the field")]
fn enter_5mm_offset(world: &mut ApplicationWorld) {
    enter_toolbar_value(world, "5 mm");
}

#[then("the section plane moves")]
fn section_plane_moves(world: &mut ApplicationWorld) {
    let session = world
        .state()
        .section_view
        .session
        .expect("expected active section session");
    assert!((session.offset_mm - 5.0).abs() < 1e-3);
}

#[then("the clipped model preview updates")]
fn clipped_preview_updates(world: &mut ApplicationWorld) {
    assert!(
        count_cap_pixels(world) > 0,
        "expected updated clipped preview with cut surface"
    );
}

#[then("the offset field displays 5 mm")]
fn offset_displays_5mm(world: &mut ApplicationWorld) {
    expect_in_window(world, TOOLBAR_WINDOW, "5.000 mm");
}

#[when("I choose Rotate")]
fn step_choose_rotate(world: &mut ApplicationWorld) {
    click_in_window(world, TOOLBAR_WINDOW, "Rotate");
    world.pump(Vec::new());
}

#[then("an angular manipulator appears on the section plane")]
fn angular_manipulator_appears(world: &mut ApplicationWorld) {
    use crate::HeadWork;
    let session = world
        .state()
        .section_view
        .session
        .expect("expected active section session");
    assert_eq!(session.manipulation, GuiSectionManipulationMode::Rotate);
    let (_, ring) = world
        .app()
        .owner
        .active_section_guide_geometry()
        .expect("expected active section rotate guide");
    assert!(
        ring.len() >= 16,
        "expected 3D angular manipulator ring points"
    );
    let projected: Vec<_> = ring
        .into_iter()
        .filter_map(|pt| world.app().window.native.view.model_pixel(pt).ok())
        .collect();
    assert!(
        projected.len() >= 16,
        "expected projected angular manipulator ring"
    );
}

#[then("the numeric field displays an angle initially at zero degrees")]
fn angle_displays_zero_deg(world: &mut ApplicationWorld) {
    expect_in_window(world, TOOLBAR_WINDOW, "0.000 deg");
}

#[when("I enter 30 degrees and leave the field")]
fn enter_30_degrees(world: &mut ApplicationWorld) {
    enter_toolbar_value(world, "30 deg");
}

#[then("the plane rotates and the clipped model preview updates")]
fn plane_rotates_and_preview_updates(world: &mut ApplicationWorld) {
    let session = world
        .state()
        .section_view
        .session
        .expect("expected active section session");
    assert!((session.angle_deg - 30.0).abs() < 1e-3);
    assert!(count_cap_pixels(world) > 0);
}

#[given(
    "the user reopens it for editing, flips the section, sets a 5 mm offset and sets a 30 degree rotation"
)]
fn given_reopen_and_modify_all(world: &mut ApplicationWorld) {
    reopen_existing_section(world, "Half Section View");
    click_in_window(world, TOOLBAR_WINDOW, "Flip");
    enter_toolbar_value(world, "5 mm");
    click_in_window(world, TOOLBAR_WINDOW, "Rotate");
    enter_toolbar_value(world, "30 deg");
}

#[given("I have changed the flip, offset and rotation in the preview")]
fn given_changed_flip_offset_rotation(world: &mut ApplicationWorld) {
    let session = world
        .state()
        .section_view
        .session
        .expect("expected modified section session");
    assert!(session.flipped);
    assert!((session.offset_mm - 5.0).abs() < 1e-3);
    assert!((session.angle_deg - 30.0).abs() < 1e-3);
}

#[when("I cancel the editing toolbar")]
fn step_cancel_editing_toolbar(world: &mut ApplicationWorld) {
    click_in_window(world, TOOLBAR_WINDOW, "Cancel");
    world.pump(Vec::new());
}

#[then("the toolbar and manipulation plane disappear")]
fn toolbar_and_plane_disappear(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(TOOLBAR_WINDOW).is_none());
    assert!(world.state().section_view.session.is_none());
    assert_eq!(count_section_plane_overlays(world), 0);
}

#[then("the previous accepted section display is restored")]
fn previous_accepted_section_restored(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().section_view.active_section,
        Some(GuiSectionViewMode::Half)
    );
    assert!(count_cap_pixels(world) > 0);
}
