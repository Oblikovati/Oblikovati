// SPDX-License-Identifier: GPL-2.0-only
//! Live Wayland BDD bindings for `section-view.feature` (Scenarios 8-17) (#4207).
use super::super::{ApplicationWorld, diagnostics};
use super::helpers::*;
use cucumber::{given, then, when};
use oblikovati_api::{
    client::Client,
    types::WORK_REF_XY_PLANE,
    wire::{CloseDocumentArgs, CreateWorkPlaneArgs, OpenDocumentArgs, SaveDocumentAsArgs},
};
use oblikovati_gui::{GuiSectionStage, GuiSectionViewMode};

#[given("a rectangular solid part and no active section view")]
#[given("a rectangular solid part with no active section view")]
#[given("the staged solid is visible and no section view is active")]
fn solid_part_no_section(world: &mut ApplicationWorld) {
    assert!(world.state().section_view.active_section.is_none());
}

#[then("a plane preview and a toolbar with a Next arrow appear")]
#[then("a translucent plane, a section preview and a toolbar with Next appear")]
fn plane_preview_and_next_appear(world: &mut ApplicationWorld) {
    assert!(count_section_plane_overlays(world) >= 1);
    assert!(diagnostics::window_geometry(TOOLBAR_WINDOW).is_some());
    expect_in_window(world, TOOLBAR_WINDOW, "Next >");
}

#[when("I activate Next")]
fn step_activate_next(world: &mut ApplicationWorld) {
    click_in_window(world, TOOLBAR_WINDOW, "Next >");
    world.pump(Vec::new());
}

#[then("the status prompt requests another work plane or face for sectioning")]
fn status_requests_second_plane(world: &mut ApplicationWorld) {
    world.expect_text("Select another work plane or face for sectioning");
}

#[when("I select a second perpendicular planar face")]
fn select_second_perpendicular_face(world: &mut ApplicationWorld) {
    let pt = side_face_pixel(world);
    click_position(world, pt);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("the toolbar offers Section Plane 1 and Section Plane 2 controls")]
fn toolbar_offers_plane1_plane2(world: &mut ApplicationWorld) {
    expect_in_window(world, TOOLBAR_WINDOW, "Section Plane 1");
    expect_in_window(world, TOOLBAR_WINDOW, "Section Plane 2");
}

#[then("the second plane and its section preview are displayed")]
#[then("the model preview shows section surfaces at the two planes")]
fn two_planes_and_preview_displayed(world: &mut ApplicationWorld) {
    assert!(count_section_plane_overlays(world) >= 2);
    assert!(count_cap_pixels(world) > 0);
}

#[then("the toolbar disappears and the quarter section remains displayed")]
fn toolbar_disappears_quarter_remains(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(TOOLBAR_WINDOW).is_none());
    assert_eq!(
        world.state().section_view.active_section,
        Some(GuiSectionViewMode::Quarter)
    );
    assert!(count_cap_pixels(world) > 0);
}

#[then("both section faces have a distinct cut-surface appearance")]
fn both_section_faces_distinct(world: &mut ApplicationWorld) {
    assert!(count_cap_pixels(world) > 0);
}

#[given("the user creates and accepts a Quarter Section View using two perpendicular planar faces")]
fn given_create_accept_quarter(world: &mut ApplicationWorld) {
    create_and_accept_quarter_section(world);
}

#[given(
    "the user requests Quarter Section View again, chooses Yes to edit and advances to the second plane"
)]
fn given_reopen_quarter_plane2(world: &mut ApplicationWorld) {
    reopen_existing_section(world, "Quarter Section View");
    click_in_window(world, TOOLBAR_WINDOW, "Section Plane 2");
    world.pump(Vec::new());
}

#[given("an accepted quarter section is open for editing at its second plane")]
fn given_quarter_open_at_plane2(world: &mut ApplicationWorld) {
    let session = world
        .state()
        .section_view
        .session
        .expect("expected active quarter section edit");
    assert_eq!(session.mode, GuiSectionViewMode::Quarter);
    assert_eq!(session.active_plane, 1);
}

#[when("I select Three Quarter Section View in the viewport toolbar")]
fn select_three_quarter_in_toolbar(world: &mut ApplicationWorld) {
    click_in_window(world, TOOLBAR_WINDOW, "Three Quarter Section View");
    world.pump(Vec::new());
}

#[then("the preview changes to the three-quarter section mode")]
fn preview_changes_to_three_quarter(world: &mut ApplicationWorld) {
    let session = world
        .state()
        .section_view
        .session
        .expect("expected active section session");
    assert_eq!(session.mode, GuiSectionViewMode::ThreeQuarter);
}

#[then("the section plane and toolbar remain available")]
fn section_plane_and_toolbar_available(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(TOOLBAR_WINDOW).is_some());
    assert!(count_section_plane_overlays(world) >= 2);
}

#[then("the previously accepted quarter section is restored")]
fn previously_accepted_quarter_restored(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(TOOLBAR_WINDOW).is_none());
    assert_eq!(
        world.state().section_view.active_section,
        Some(GuiSectionViewMode::Quarter)
    );
}

#[given("the user expands the assembly-independent part Origin branch in the model browser")]
#[given("the user expands the part Origin branch in the model browser")]
fn expand_origin_branch(world: &mut ApplicationWorld) {
    if !world.shows("YZ Plane") {
        super::super::workspace_layout::browser_feature::click_branch_arrow(world, "Origin");
        world.pump(Vec::new());
    }
    world.expect_text("YZ Plane");
}

#[when("I select the YZ origin work plane in the browser")]
fn select_yz_in_browser(world: &mut ApplicationWorld) {
    click_label(world, "YZ Plane");
    world.pump(Vec::new());
}

#[when("I activate Next and select the XZ origin work plane in the browser")]
fn activate_next_and_select_xz(world: &mut ApplicationWorld) {
    click_in_window(world, TOOLBAR_WINDOW, "Next >");
    world.pump(Vec::new());
    click_label(world, "XZ Plane");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("the toolbar closes and the three-quarter section remains displayed")]
fn toolbar_closes_three_quarter_remains(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(TOOLBAR_WINDOW).is_none());
    assert_eq!(
        world.state().section_view.active_section,
        Some(GuiSectionViewMode::ThreeQuarter)
    );
    assert!(count_cap_pixels(world) > 0);
}

#[when("I choose Three Quarter Section View and select the YZ origin work plane in the browser")]
fn choose_three_quarter_and_yz(world: &mut ApplicationWorld) {
    choose_section_mode(world, "Three Quarter Section View");
    click_label(world, "YZ Plane");
    world.pump(Vec::new());
}

#[then("the selected work plane is highlighted")]
fn selected_work_plane_highlighted(world: &mut ApplicationWorld) {
    assert!(world.shows("YZ Plane"));
    assert!(count_section_plane_overlays(world) >= 1);
}

#[then("the first-plane editing toolbar appears")]
fn first_plane_toolbar_appears(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(TOOLBAR_WINDOW).is_some());
    let session = world
        .state()
        .section_view
        .session
        .expect("expected active section session");
    assert_eq!(session.stage, GuiSectionStage::EditPlane1);
}

#[given("a section view is active")]
fn given_section_active(world: &mut ApplicationWorld) {
    assert!(world.state().section_view.active_section.is_some());
}

#[when("I request another section view and cancel the existing-section prompt")]
fn request_another_and_cancel_prompt(world: &mut ApplicationWorld) {
    choose_section_mode(world, "Quarter Section View");
    world.expect_text("already exists");
    click_in_window(world, PROMPT_TITLE, "Cancel");
    world.pump(Vec::new());
}

#[then("the existing section view remains displayed")]
fn existing_section_remains_displayed(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(PROMPT_TITLE).is_none());
    assert_eq!(
        world.state().section_view.active_section,
        Some(GuiSectionViewMode::Half)
    );
    assert!(count_cap_pixels(world) > 0);
}

#[when("I request another section view and choose No in the existing-section prompt")]
fn request_another_and_choose_no(world: &mut ApplicationWorld) {
    choose_section_mode(world, "Quarter Section View");
    world.expect_text("already exists");
    click_in_window(world, PROMPT_TITLE, "No");
    world.pump(Vec::new());
}

#[then("the existing section is removed and setup for a new section begins")]
fn existing_removed_setup_begins(world: &mut ApplicationWorld) {
    let state = world.state().section_view;
    assert!(state.active_section.is_none());
    let session = state.session.expect("expected new section setup session");
    assert_eq!(session.stage, GuiSectionStage::PickPlane1);
}

#[when("I choose Delete Section View")]
fn step_choose_delete_section(world: &mut ApplicationWorld) {
    open_section_menu(world);
    click_label(world, "Delete Section View");
    world.pump(Vec::new());
}

#[then("the complete unsectioned model is displayed")]
fn complete_unsectioned_displayed(world: &mut ApplicationWorld) {
    assert!(world.state().section_view.active_section.is_none());
    assert_eq!(count_cap_pixels(world), 0);
}

#[when("I create and accept a half section through a planar face of the solid")]
fn when_create_accept_half(world: &mut ApplicationWorld) {
    create_and_accept_half_section(world);
}

#[when("I save the part and close it")]
fn save_and_close_part(world: &mut ApplicationWorld) {
    let path = world.scratch_folder().join("extrusion-rect-8mm.opd");
    let doc = world.active_id();
    let client = Client::new(world.app().owner.document_host());
    client
        .documents()
        .save_as(&SaveDocumentAsArgs {
            document: doc,
            new_full_document_name: path.to_str().unwrap().to_owned(),
        })
        .unwrap();
    client
        .documents()
        .close(&CloseDocumentArgs {
            id: doc,
            force: true,
        })
        .unwrap();
    world.pump(Vec::new());
}

#[when("I reopen the saved part in the same design view")]
fn reopen_saved_part(world: &mut ApplicationWorld) {
    let path = world.scratch_folder().join("extrusion-rect-8mm.opd");
    let client = Client::new(world.app().owner.document_host());
    client
        .documents()
        .open(&OpenDocumentArgs {
            full_document_name: path.to_str().unwrap().to_owned(),
            ..Default::default()
        })
        .unwrap();
    world.pump(Vec::new());
    set_isometric_camera(world);
}

#[then("the section view state follows the saved design view")]
fn section_follows_saved_design_view(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().section_view.active_section,
        Some(GuiSectionViewMode::Half)
    );
    assert!(count_cap_pixels(world) > 0);
}

#[given("the user creates a visible work plane offset 5 mm from a planar face")]
fn create_visible_offset_work_plane(world: &mut ApplicationWorld) {
    Client::new(world.app().owner.document_host())
        .work_planes()
        .create(&CreateWorkPlaneArgs {
            kind: "plane-offset".into(),
            refs: Some(vec![WORK_REF_XY_PLANE.into()]),
            offset: "5 mm".into(),
            visible: Some(Box::new(true)),
            ..Default::default()
        })
        .unwrap();
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[given("a sectioned part with a visible work plane")]
fn given_sectioned_with_work_plane(world: &mut ApplicationWorld) {
    assert!(world.state().section_view.active_section.is_some());
    assert!(count_section_plane_overlays(world) >= 1);
}

#[when("I turn off User Work Planes in Object Visibility")]
#[when("I turn User Work Planes back on")]
fn toggle_user_work_planes_in_visibility(world: &mut ApplicationWorld) {
    click_label(world, "Object Visibility");
    click_label(world, "User Work Planes");
    world.escape();
    world.pump(Vec::new());
}

#[then("the work plane is hidden")]
fn work_plane_is_hidden(world: &mut ApplicationWorld) {
    assert_eq!(count_section_plane_overlays(world), 0);
}

#[then("the work plane is displayed again")]
fn work_plane_is_displayed_again(world: &mut ApplicationWorld) {
    assert!(count_section_plane_overlays(world) >= 1);
}

#[then("the sectioned solid remains displayed")]
fn sectioned_solid_remains_displayed(world: &mut ApplicationWorld) {
    assert!(world.state().section_view.active_section.is_some());
    assert!(count_cap_pixels(world) > 0);
}

#[given("the user reopens the section, moves the plane by 5 mm and accepts the edit")]
fn reopen_move_5mm_and_accept(world: &mut ApplicationWorld) {
    reopen_existing_section(world, "Half Section View");
    enter_toolbar_value(world, "5 mm");
    click_in_window(world, TOOLBAR_WINDOW, "OK");
    world.pump(Vec::new());
}

#[given("the MCAD Software has a rectangular solid with an accepted half section")]
#[given("the section has been moved through the solid using a nonzero Move value")]
fn given_accepted_moved_half_section(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().section_view.active_section,
        Some(GuiSectionViewMode::Half)
    );
    assert!(count_cap_pixels(world) > 0);
}

#[when("the user requests Half Section View and chooses Yes to edit the existing section")]
fn when_reopen_half_section(world: &mut ApplicationWorld) {
    reopen_existing_section(world, "Half Section View");
}

#[then("the cut surface remains displayed in its accepted position")]
#[then("the previously accepted cut remains displayed")]
fn cut_surface_remains_displayed(world: &mut ApplicationWorld) {
    assert!(count_cap_pixels(world) > 0);
}

#[then("the Move field displays 0.000 mm")]
fn move_field_displays_zero(world: &mut ApplicationWorld) {
    expect_in_window(world, TOOLBAR_WINDOW, "0.000 mm");
}

#[when("the user cancels the edit without moving the section")]
fn cancel_edit_without_moving(world: &mut ApplicationWorld) {
    click_in_window(world, TOOLBAR_WINDOW, "Cancel");
    world.pump(Vec::new());
}
