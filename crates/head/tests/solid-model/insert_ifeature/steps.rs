// SPDX-License-Identifier: GPL-2.0-only
//! Desktop Wayland BDD bindings for all 4 canonical Insert iFeature scenarios (#3918).
mod setup;

use super::super::*;
use cucumber::{given, then, when};
use oblikovati_gui::{GuiInsertIFeatureCompletionMode, GuiInsertIFeatureStep};
use setup::{
    ERROR_WINDOW, INSERT_WINDOW, OPEN_WINDOW, POCKET_FILE, click_window_button,
    open_and_choose_pocket_file, open_via_3d_model_command_search, select_file_in_open_dialog,
    select_top_planar_face, write_pocket_ifeature_fixture,
};

#[given("a native reusable-feature file named Pocket_rectangular_2_fillets is available")]
fn pocket_ifeature_file_is_available(world: &mut ApplicationWorld) {
    write_pocket_ifeature_fixture(world);
}

#[when("Insert iFeature is selected from the 3D Model search result")]
fn insert_ifeature_selected_from_3d_model_search(world: &mut ApplicationWorld) {
    open_via_3d_model_command_search(world);
}

#[then("an Open dialog filters for reusable-feature files")]
fn open_dialog_filters_for_reusable_feature_files(world: &mut ApplicationWorld) {
    assert!(
        super::super::diagnostics::window_geometry(OPEN_WINDOW).is_some(),
        "expected Open dialog"
    );
    let text = super::super::world::squeezed(&world.window_text(OPEN_WINDOW));
    assert!(
        text.contains("iFeatureFiles"),
        "expected reusable-feature file filter in Open dialog, saw {text}"
    );
    let state = world
        .state()
        .insert_ifeature_state
        .expect("expected Insert iFeature state");
    assert!(state.open_dialog_open);
}

#[when("Pocket_rectangular_2_fillets is selected")]
fn pocket_ifeature_is_selected(world: &mut ApplicationWorld) {
    select_file_in_open_dialog(world, POCKET_FILE);
}

#[then("its filename and preview are displayed.")]
fn filename_and_preview_are_displayed(world: &mut ApplicationWorld) {
    let state = world
        .state()
        .insert_ifeature_state
        .expect("expected Insert iFeature state");
    assert_eq!(state.selected_filename.as_deref(), Some(POCKET_FILE));
    assert!(state.preview_visible, "expected preview visible");
    let text = super::super::world::squeezed(&world.window_text(OPEN_WINDOW));
    assert!(
        text.contains("Pocket_rectangular_2_fillets.oif")
            && text.contains("Preview")
            && text.contains("StandardiFeature"),
        "expected filename and preview metadata in Open dialog, saw {text}"
    );
}

#[given("the user opens Insert iFeature and selects that file")]
fn user_opens_insert_ifeature_and_selects_file(world: &mut ApplicationWorld) {
    open_and_choose_pocket_file(world);
}

#[when("a planar face is selected at Position")]
fn planar_face_selected_at_position(world: &mut ApplicationWorld) {
    let state = world
        .state()
        .insert_ifeature_state
        .expect("expected Insert iFeature state");
    assert_eq!(state.step, GuiInsertIFeatureStep::Position);
    select_top_planar_face(world);
}

#[then("the Sketch Plane indicator turns green and a preview appears")]
fn sketch_plane_indicator_green_and_preview_appears(world: &mut ApplicationWorld) {
    let state = world
        .state()
        .insert_ifeature_state
        .expect("expected Insert iFeature state");
    assert!(
        state.sketch_plane_ready,
        "expected green Sketch Plane indicator"
    );
    assert!(
        state.placement_preview_active,
        "expected placement preview active"
    );
    assert!(
        world.state().extrude_preview_active,
        "expected translucent viewport preview active"
    );
    let text = super::super::world::squeezed(&world.window_text(INSERT_WINDOW));
    assert!(
        text.contains("SketchPlane:PlanarFace"),
        "expected Sketch Plane selected text in Position page, saw {text}"
    );
}

#[when("Next is clicked")]
fn next_is_clicked(world: &mut ApplicationWorld) {
    click_window_button(world, INSERT_WINDOW, "Next");
}

#[then("the file's size parameters are displayed.")]
fn file_size_parameters_are_displayed(world: &mut ApplicationWorld) {
    let state = world
        .state()
        .insert_ifeature_state
        .expect("expected Insert iFeature state");
    assert_eq!(state.step, GuiInsertIFeatureStep::Size);
    let expected = [
        ("Length", "1.500 in"),
        ("Width", "0.750 in"),
        ("Depth", "0.500 in"),
        ("Radius_corner", "0.250 in"),
        ("Draft", "5.0 deg"),
        ("Radius_pocket", "0.063 in"),
    ];
    for (name, value) in expected {
        assert!(
            state
                .size_parameters
                .iter()
                .any(|row| row.name == name && row.value == value),
            "expected size parameter {name}={value}, saw {:?}",
            state.size_parameters
        );
    }
    let text = super::super::world::squeezed(&world.window_text(INSERT_WINDOW));
    assert!(
        text.contains("Length")
            && text.contains("Width")
            && text.contains("Depth")
            && text.contains("Radius_corner")
            && text.contains("Draft")
            && text.contains("Radius_pocket"),
        "expected size parameters rendered in Size page, saw {text}"
    );
}

#[given(
    "the user opens Insert iFeature, selects that file and its placement face, and advances to the Size page"
)]
fn open_select_face_and_advance_to_size(world: &mut ApplicationWorld) {
    open_and_choose_pocket_file(world);
    select_top_planar_face(world);
    click_window_button(world, INSERT_WINDOW, "Next");
}

#[then("Precise Pos. offers immediate sketch edit or no sketch edit after placement.")]
fn precise_pos_offers_sketch_edit_options(world: &mut ApplicationWorld) {
    let state = world
        .state()
        .insert_ifeature_state
        .expect("expected Insert iFeature state");
    assert_eq!(state.step, GuiInsertIFeatureStep::PrecisePos);
    assert_eq!(
        state.completion_mode,
        GuiInsertIFeatureCompletionMode::DoNotActivateSketchEdit
    );
    let text = super::super::world::squeezed(&world.window_text(INSERT_WINDOW));
    assert!(
        text.contains("PrecisePos.")
            && text.contains("ActivateSketchEditImmediately")
            && text.contains("DonotActivateSketchEdit"),
        "expected Precise Pos. sketch edit options, saw {text}"
    );
}

#[given("Pocket_rectangular_2_fillets is positioned on its planar face")]
fn pocket_positioned_on_planar_face(world: &mut ApplicationWorld) {
    open_and_choose_pocket_file(world);
    select_top_planar_face(world);
}

#[given(
    "Length is 1.500 in, Width is 0.750 in, Depth is 0.500 in, Radius_corner is 0.250 in, Draft is 5 degrees and Radius_pocket is 0.063 in"
)]
fn pocket_size_parameters_verified(world: &mut ApplicationWorld) {
    click_window_button(world, INSERT_WINDOW, "Next");
    file_size_parameters_are_displayed(world);
}

#[given("Do not Activate Sketch Edit is selected")]
fn do_not_activate_sketch_edit_is_selected(world: &mut ApplicationWorld) {
    click_window_button(world, INSERT_WINDOW, "Next");
    let state = world
        .state()
        .insert_ifeature_state
        .expect("expected Insert iFeature state");
    assert_eq!(state.step, GuiInsertIFeatureStep::PrecisePos);
    assert_eq!(
        state.completion_mode,
        GuiInsertIFeatureCompletionMode::DoNotActivateSketchEdit
    );
}

#[when("Finish is clicked")]
fn finish_is_clicked(world: &mut ApplicationWorld) {
    click_window_button(world, INSERT_WINDOW, "Finish");
}

#[then("the MCAD Software reports “Failed to place iFeature”")]
fn reports_failed_to_place_ifeature(world: &mut ApplicationWorld) {
    assert!(
        super::super::diagnostics::window_geometry(ERROR_WINDOW).is_some(),
        "expected {ERROR_WINDOW} modal, saw {}",
        world.text()
    );
    let text = super::super::world::squeezed(&world.window_text(ERROR_WINDOW));
    assert!(
        text.contains("FailedtoplaceiFeature"),
        "expected Failed to place iFeature message, saw {text}"
    );
    let state = world
        .state()
        .insert_ifeature_state
        .expect("expected Insert iFeature state");
    assert!(state.error_open);
    assert_eq!(
        state.error_message.as_deref(),
        Some("Failed to place iFeature")
    );
}

#[then("the error closes.")]
fn error_closes(world: &mut ApplicationWorld) {
    assert!(
        super::super::diagnostics::window_geometry(ERROR_WINDOW).is_none(),
        "expected {ERROR_WINDOW} modal closed after Cancel"
    );
    let state = world
        .state()
        .insert_ifeature_state
        .expect("expected Insert iFeature state");
    assert!(!state.error_open);
}
