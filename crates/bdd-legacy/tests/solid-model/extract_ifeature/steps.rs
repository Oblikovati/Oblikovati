// SPDX-License-Identifier: GPL-2.0-only
//! Desktop Wayland BDD bindings for all 4 canonical Part Author Extract iFeature scenarios (#3918).
mod setup;

use super::super::*;
use cucumber::{given, then, when};
use oblikovati_gui::GuiExtractIFeatureMode;
use setup::{
    EXTRACT_WINDOW, PUNCH_WARNING_WINDOW, SAVE_AS_WINDOW, click_extract_control,
    expose_d0_size_parameter, open_via_command_search, select_browser_feature,
};

#[when("Extract iFeature is selected from command search")]
fn extract_ifeature_selected_from_command_search(world: &mut ApplicationWorld) {
    open_via_command_search(world);
}

#[then("the Extract iFeature dialog opens in Standard iFeature mode")]
fn extract_dialog_opens_in_standard_mode(world: &mut ApplicationWorld) {
    assert!(
        super::super::diagnostics::window_geometry(EXTRACT_WINDOW).is_some(),
        "expected Extract iFeature dialog open"
    );
    let state = world
        .state()
        .extract_ifeature_state
        .expect("expected Extract iFeature state");
    assert_eq!(state.mode, GuiExtractIFeatureMode::Standard);
}

#[then("Save is disabled before features are selected.")]
fn save_disabled_before_features_selected(world: &mut ApplicationWorld) {
    let state = world
        .state()
        .extract_ifeature_state
        .expect("expected Extract iFeature state");
    assert!(state.selected_features.is_empty());
    assert!(!state.save_enabled);
    assert!(!world.run_is_enabled("Save"));
}

#[given("the user opens Extract iFeature and selects Extrusion1")]
fn open_extract_and_select_extrusion1(world: &mut ApplicationWorld) {
    open_via_command_search(world);
    select_browser_feature(world, "Extrusion1");
}

#[given("the selected-feature tree contains Extrusion1 and its 8 mm model parameter d0")]
fn selected_tree_contains_extrusion1_and_d0(world: &mut ApplicationWorld) {
    let text = super::super::world::squeezed(&world.window_text(EXTRACT_WINDOW));
    assert!(
        text.contains("Extrusion1") && text.contains("d0(8mm)"),
        "expected Extrusion1 and d0 (8 mm) in tree, saw {text}"
    );
    let state = world
        .state()
        .extract_ifeature_state
        .expect("expected Extract iFeature state");
    assert_eq!(state.selected_features, vec!["Extrusion1"]);
    assert!(
        state
            .position_geometry
            .iter()
            .any(|row| row.name == "Profile Plane1" && row.prompt == "Pick Profile Plane"),
        "expected Profile Plane1 position geometry, saw {:?}",
        state.position_geometry
    );
}

#[when("d0 is selected and >> is clicked")]
fn d0_selected_and_transfer_clicked(world: &mut ApplicationWorld) {
    expose_d0_size_parameter(world);
}

#[then("Size Parameters lists d0 with its value, limit and prompt.")]
fn size_parameters_lists_d0(world: &mut ApplicationWorld) {
    let state = world
        .state()
        .extract_ifeature_state
        .expect("expected Extract iFeature state");
    assert!(
        state.size_parameters.iter().any(|row| {
            row.name == "d0"
                && row.value == "8 mm"
                && row.limit == "None"
                && row.prompt == "Enter Distance"
        }),
        "expected d0 in size parameters, saw {:?}",
        state.size_parameters
    );
    let text = super::super::world::squeezed(&world.window_text(EXTRACT_WINDOW));
    assert!(
        text.contains("d0")
            && text.contains("8mm")
            && text.contains("None")
            && text.contains("EnterDistance"),
        "expected d0 value, limit and prompt in Extract iFeature window, saw {text}"
    );
}

#[given("the user opens Extract iFeature, selects Extrusion1 and exposes d0 as a size parameter")]
fn open_select_and_expose_d0(world: &mut ApplicationWorld) {
    open_via_command_search(world);
    select_browser_feature(world, "Extrusion1");
    expose_d0_size_parameter(world);
}

#[when("Save is clicked")]
fn save_is_clicked(world: &mut ApplicationWorld) {
    assert!(world.run_is_enabled("Save"), "expected Save enabled");
    click_extract_control(world, "Save");
}

#[then("a Save As dialog offers a reusable-feature file")]
fn save_as_offers_reusable_feature_file(world: &mut ApplicationWorld) {
    assert!(
        super::super::diagnostics::window_geometry(SAVE_AS_WINDOW).is_some(),
        "expected Save As dialog to open, saw {}",
        world.text()
    );
    let text = super::super::world::squeezed(&world.window_text(SAVE_AS_WINDOW));
    assert!(
        text.contains("iFeature1.oif") && text.contains("iFeatureFiles"),
        "expected reusable-feature filename and filter in Save As, saw {text}"
    );
}

#[then("the extraction dialog remains open.")]
fn extraction_dialog_remains_open(_world: &mut ApplicationWorld) {
    assert!(
        super::super::diagnostics::window_geometry(SAVE_AS_WINDOW).is_none(),
        "expected Save As dialog closed after Cancel"
    );
    assert!(
        super::super::diagnostics::window_geometry(EXTRACT_WINDOW).is_some(),
        "expected Extract iFeature dialog to remain open"
    );
}

#[when("Sheet Metal Punch iFeature is selected")]
fn sheet_metal_punch_selected(world: &mut ApplicationWorld) {
    click_extract_control(world, "Sheet Metal Punch iFeature");
}

#[then("the MCAD Software reports that the sketch does not qualify as a punch placement sketch")]
fn reports_ineligible_punch_sketch(world: &mut ApplicationWorld) {
    assert!(
        super::super::diagnostics::window_geometry(PUNCH_WARNING_WINDOW).is_some(),
        "expected Punch Placement Sketch warning modal, saw {}",
        world.text()
    );
    let text = super::super::world::squeezed(&world.window_text(PUNCH_WARNING_WINDOW));
    assert!(
        text.contains("doesnotqualifyasapunchplacementsketch"),
        "expected punch placement sketch message, saw {text}"
    );
}

#[then("punch mode remains selected and Save is disabled.")]
fn punch_mode_remains_and_save_disabled(world: &mut ApplicationWorld) {
    assert!(
        super::super::diagnostics::window_geometry(PUNCH_WARNING_WINDOW).is_none(),
        "expected Punch Placement Sketch modal closed after OK"
    );
    let state = world
        .state()
        .extract_ifeature_state
        .expect("expected Extract iFeature state");
    assert_eq!(state.mode, GuiExtractIFeatureMode::SheetMetalPunch);
    assert!(!state.save_enabled);
    assert!(!world.run_is_enabled("Save"));
    let text = super::super::world::squeezed(&world.window_text(EXTRACT_WINDOW));
    assert!(
        text.contains("PunchID")
            && text.contains("CustomDepth")
            && text.contains("SimplifiedRepresentation"),
        "expected punch manufacturing and simplified representation controls, saw {text}"
    );
}
