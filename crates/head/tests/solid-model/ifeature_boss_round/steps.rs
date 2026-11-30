// SPDX-License-Identifier: GPL-2.0-only
//! Desktop Wayland BDD bindings for all 4 canonical iFeature Boss Round scenarios (#3918).
mod setup;

use super::super::*;
use cucumber::{given, then, when};
use oblikovati_gui::{GuiInsertIFeatureCompletionMode, GuiInsertIFeatureStep};
use setup::{
    ERROR_WINDOW, INSERT_WINDOW, click_window_button, enter_size_field, find_boss_round_popup_row,
    open_command_search_for_boss_round, select_40x30_planar_end_face,
    select_boss_round_from_command_search,
};

#[given("the Boss_round catalog item is available in command search")]
fn boss_round_catalog_available_in_command_search(world: &mut ApplicationWorld) {
    open_command_search_for_boss_round(world);
    assert!(
        find_boss_round_popup_row(world).is_some(),
        "expected Boss_round catalog item in command search, saw {}",
        world.text()
    );
}

#[when("it is selected")]
fn boss_round_item_is_selected(world: &mut ApplicationWorld) {
    select_boss_round_from_command_search(world);
}

#[then("Insert iFeature opens and prompts for a planar face")]
fn insert_ifeature_opens_and_prompts_for_planar_face(world: &mut ApplicationWorld) {
    let state = world
        .state()
        .insert_ifeature_state
        .expect("expected Insert iFeature state");
    assert_eq!(state.step, GuiInsertIFeatureStep::Position);
    assert!(!state.open_dialog_open);
    assert_eq!(state.selected_filename.as_deref(), Some("Boss_round"));
    let text = super::super::world::squeezed(&world.window_text(INSERT_WINDOW));
    assert!(
        text.contains("Selectaplanarface") && text.contains("SketchPlane:PickSketchPlane"),
        "expected planar face prompt in Insert iFeature, saw {text}"
    );
}

#[when("the 40 by 30 mm planar end face is selected")]
fn planar_end_face_40x30_is_selected(world: &mut ApplicationWorld) {
    select_40x30_planar_end_face(world);
}

#[then("Sketch Plane receives a green indicator and a preview appears.")]
fn sketch_plane_green_indicator_and_preview_appears(world: &mut ApplicationWorld) {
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
        "expected selected Sketch Plane label, saw {text}"
    );
}

#[given(
    "the user opens Boss_round and selects the 40 by 30 mm planar end face as its sketch plane"
)]
#[given("Boss_round is positioned on the 40 by 30 mm planar end face of that part")]
fn open_boss_round_and_select_40x30_face(world: &mut ApplicationWorld) {
    select_boss_round_from_command_search(world);
    select_40x30_planar_end_face(world);
}

#[then("Size displays Height, Diameter, Draft, Top_radius and Bottom_radius")]
fn size_displays_boss_round_parameters(world: &mut ApplicationWorld) {
    let state = world
        .state()
        .insert_ifeature_state
        .expect("expected Insert iFeature state");
    assert_eq!(state.step, GuiInsertIFeatureStep::Size);
    for name in ["Height", "Diameter", "Draft", "Top_radius", "Bottom_radius"] {
        assert!(
            state.size_parameters.iter().any(|row| row.name == name),
            "expected size parameter {name}, saw {:?}",
            state.size_parameters
        );
    }
    let text = super::super::world::squeezed(&world.window_text(INSERT_WINDOW));
    assert!(
        text.contains("Height")
            && text.contains("Diameter")
            && text.contains("Draft")
            && text.contains("Top_radius")
            && text.contains("Bottom_radius"),
        "expected Boss_round size parameters in Size page, saw {text}"
    );
}

#[when("Next is clicked again")]
fn next_is_clicked_again(world: &mut ApplicationWorld) {
    click_window_button(world, INSERT_WINDOW, "Next");
}

#[then("Precise Pos. offers whether to activate sketch edit after placement.")]
fn precise_pos_offers_activate_sketch_edit(world: &mut ApplicationWorld) {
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

#[given(
    "Height is 0.500 in, Diameter is 1.000 in, Draft is 5 degrees, Top_radius is 0.063 in and Bottom_radius is 0.125 in"
)]
fn boss_round_default_size_parameters_verified(world: &mut ApplicationWorld) {
    click_window_button(world, INSERT_WINDOW, "Next");
    let state = world
        .state()
        .insert_ifeature_state
        .expect("expected Insert iFeature state");
    assert_eq!(state.step, GuiInsertIFeatureStep::Size);
    let expected = [
        ("Height", "0.500 in"),
        ("Diameter", "1.000 in"),
        ("Draft", "5.0 deg"),
        ("Top_radius", "0.063 in"),
        ("Bottom_radius", "0.125 in"),
    ];
    for (name, value) in expected {
        assert!(
            state
                .size_parameters
                .iter()
                .any(|row| row.name == name && row.value == value),
            "expected Boss_round default {name}={value}, saw {:?}",
            state.size_parameters
        );
    }
}

#[given(
    "Boss_round is positioned on the 40 by 30 mm planar end face of that part and Size is open"
)]
fn boss_round_positioned_and_size_is_open(world: &mut ApplicationWorld) {
    select_boss_round_from_command_search(world);
    select_40x30_planar_end_face(world);
    click_window_button(world, INSERT_WINDOW, "Next");
    let state = world
        .state()
        .insert_ifeature_state
        .expect("expected Insert iFeature state");
    assert_eq!(state.step, GuiInsertIFeatureStep::Size);
}

#[when(
    "Height is entered as 2 mm, Diameter as 5 mm, Top_radius as 0.3 mm and Bottom_radius as 0.5 mm"
)]
fn enter_boss_round_metric_sizes(world: &mut ApplicationWorld) {
    enter_size_field(world, "Height", "2 mm");
    enter_size_field(world, "Diameter", "5 mm");
    enter_size_field(world, "Top_radius", "0.3 mm");
    enter_size_field(world, "Bottom_radius", "0.5 mm");
    let state = world
        .state()
        .insert_ifeature_state
        .expect("expected Insert iFeature state");
    for (name, value) in [
        ("Height", "2 mm"),
        ("Diameter", "5 mm"),
        ("Top_radius", "0.3 mm"),
        ("Bottom_radius", "0.5 mm"),
    ] {
        assert!(
            state
                .size_parameters
                .iter()
                .any(|row| row.name == name && row.value == value),
            "expected updated {name}={value}, saw {:?}",
            state.size_parameters
        );
    }
}

#[when("Refresh is clicked")]
fn refresh_is_clicked(world: &mut ApplicationWorld) {
    click_window_button(world, INSERT_WINDOW, "Refresh");
}

#[then("the MCAD Software reports “The Boss_round feature file encountered errors during update”")]
fn reports_boss_round_update_error(world: &mut ApplicationWorld) {
    assert!(
        super::super::diagnostics::window_geometry(ERROR_WINDOW).is_some(),
        "expected {ERROR_WINDOW} modal, saw {}",
        world.text()
    );
    let text = super::super::world::squeezed(&world.window_text(ERROR_WINDOW));
    assert!(
        text.contains("TheBoss_roundfeaturefileencounterederrorsduringupdate"),
        "expected Boss_round update error message, saw {text}"
    );
    let state = world
        .state()
        .insert_ifeature_state
        .expect("expected Insert iFeature state");
    assert!(state.error_open);
    assert_eq!(
        state.error_message.as_deref(),
        Some("The Boss_round feature file encountered errors during update")
    );
}

#[when("OK is clicked and the wizard is canceled")]
fn ok_is_clicked_and_wizard_is_canceled(world: &mut ApplicationWorld) {
    click_window_button(world, ERROR_WINDOW, "OK");
    assert!(
        super::super::diagnostics::window_geometry(ERROR_WINDOW).is_none(),
        "expected {ERROR_WINDOW} modal closed after OK"
    );
    click_window_button(world, INSERT_WINDOW, "Cancel");
}

#[then("the wizard closes.")]
fn wizard_closes(world: &mut ApplicationWorld) {
    assert!(
        super::super::diagnostics::window_geometry(INSERT_WINDOW).is_none(),
        "expected {INSERT_WINDOW} wizard closed after Cancel"
    );
    assert!(
        world.state().insert_ifeature_state.is_none(),
        "expected Insert iFeature state cleared after Cancel"
    );
    assert!(
        !world.state().extrude_preview_active,
        "expected translucent preview cleared after Cancel"
    );
}
