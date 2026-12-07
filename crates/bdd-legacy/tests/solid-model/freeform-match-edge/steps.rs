// SPDX-License-Identifier: GPL-2.0-only
//! Desktop Wayland BDD bindings for Freeform Match Edge scenarios (#3918).
mod setup;

use super::super::*;
use cucumber::{given, then, when};
use oblikovati_gui::GuiFreeformMatchEdgeContinuity;
use setup::{
    MATCH_EDGE_WINDOW, MATCH_FAILED_MODAL, POSITION_PREVIEW_COLOR, TANGENT_PREVIEW_COLOR,
    click_control, count_color_triangles, match_edge_state, open_match_edge_dialog,
    select_freeform_and_model_edges,
};

#[when("Match Edge is opened")]
#[given("Match Edge is open")]
#[given("Match Edge is open with no selected edges")]
fn step_open_match_edge(world: &mut ApplicationWorld) {
    open_match_edge_dialog(world);
    let st = match_edge_state(world);
    assert_eq!(st.freeform_edge_count, 0);
    assert_eq!(st.target_edge_count, 0);
}

#[then(
    "edge and target selectors, tolerance fields, continuity controls and Target Chain are displayed"
)]
fn then_match_edge_controls_displayed(world: &mut ApplicationWorld) {
    let text = super::super::world::squeezed(&world.window_text(MATCH_EDGE_WINDOW));
    for expected in [
        "Edges",
        "Target",
        "Tolerance",
        "Requested:",
        "Achieved:N/A",
        "Continuity",
        "Position",
        "Tangent",
        "Curvature",
        "TargetChain",
    ] {
        assert!(
            text.contains(expected),
            "expected {expected} in Match Edge dialog, saw {text}"
        );
    }
}

#[given("a freeform edge and model edge reproduce the captured match relationship")]
fn given_freeform_and_model_edges_exist(world: &mut ApplicationWorld) {
    let browser = world.state().browser.expect("expected model browser");
    assert!(
        browser.features.iter().any(|f| f.name == "Form1"),
        "expected Form1 freeform feature in browser"
    );
    assert!(
        !browser.bodies.is_empty(),
        "expected solid body providing target model edges"
    );
}

#[when("the freeform edge and model edge are selected")]
fn when_freeform_and_model_edges_selected(world: &mut ApplicationWorld) {
    select_freeform_and_model_edges(world);
}

#[then("a preview is displayed and OK becomes available")]
fn then_preview_displayed_and_ok_available(world: &mut ApplicationWorld) {
    let st = match_edge_state(world);
    assert!(st.preview_active, "expected active Match Edge preview");
    assert!(
        count_color_triangles(world, TANGENT_PREVIEW_COLOR) >= 4,
        "expected Tangent preview triangles in viewport"
    );
    assert!(
        world.run_in_window(MATCH_EDGE_WINDOW, "OK").alpha >= 200,
        "expected OK enabled after selecting source and target edges"
    );
}

#[then("an achieved tolerance and continuity options are displayed.")]
fn then_achieved_tolerance_and_continuity_displayed(world: &mut ApplicationWorld) {
    let st = match_edge_state(world);
    let tol = st
        .achieved_tolerance_mm
        .expect("expected achieved tolerance after selection");
    assert!(
        tol > 0.0 && tol < 0.001,
        "unexpected achieved tolerance {tol}"
    );
    let text = super::super::world::squeezed(&world.window_text(MATCH_EDGE_WINDOW));
    assert!(
        !text.contains("Achieved:N/A") && text.contains("Achieved:") && text.contains("mm"),
        "expected numeric achieved tolerance in Match Edge dialog, saw {text}"
    );
    for expected in ["Position", "Tangent", "Curvature", "TangentScale:1.0"] {
        assert!(
            text.contains(expected),
            "expected {expected} in Match Edge dialog, saw {text}"
        );
    }
}

#[given("Match Edge is open with those source and target edges selected")]
fn given_match_edge_open_with_edges_selected(world: &mut ApplicationWorld) {
    open_match_edge_dialog(world);
    select_freeform_and_model_edges(world);
}

#[when("Position is selected instead of Tangent")]
fn when_position_selected_instead_of_tangent(world: &mut ApplicationWorld) {
    let before = match_edge_state(world);
    assert_eq!(before.continuity, GuiFreeformMatchEdgeContinuity::Tangent);
    let before_tol = before
        .achieved_tolerance_mm
        .expect("expected Tangent achieved tolerance");
    assert!(
        count_color_triangles(world, TANGENT_PREVIEW_COLOR) >= 4,
        "expected Tangent preview before switching to Position"
    );
    click_control(world, MATCH_EDGE_WINDOW, "Position");
    let after = match_edge_state(world);
    assert_eq!(after.continuity, GuiFreeformMatchEdgeContinuity::Position);
    let after_tol = after
        .achieved_tolerance_mm
        .expect("expected Position achieved tolerance");
    assert!(
        (after_tol - before_tol).abs() > 1e-5,
        "expected achieved tolerance to change from {before_tol} to {after_tol}"
    );
}

#[then("the preview changes and the displayed achieved tolerance changes.")]
fn then_preview_and_achieved_tolerance_change(world: &mut ApplicationWorld) {
    let st = match_edge_state(world);
    assert_eq!(st.continuity, GuiFreeformMatchEdgeContinuity::Position);
    assert_eq!(
        count_color_triangles(world, TANGENT_PREVIEW_COLOR),
        0,
        "expected Tangent preview triangles replaced"
    );
    assert!(
        count_color_triangles(world, POSITION_PREVIEW_COLOR) >= 4,
        "expected Position preview triangles in viewport"
    );
    let tol = st
        .achieved_tolerance_mm
        .expect("expected Position achieved tolerance");
    let expected = format!("Achieved:{tol:.5}mm");
    let text = super::super::world::squeezed(&world.window_text(MATCH_EDGE_WINDOW));
    assert!(
        text.contains(&expected),
        "expected updated achieved tolerance {expected}, saw {text}"
    );
}

#[given("Match Edge is open with those source and target edges selected and Position previewed")]
#[given("the user selects those edges in Match Edge and chooses Position")]
fn given_match_edge_position_previewed(world: &mut ApplicationWorld) {
    open_match_edge_dialog(world);
    select_freeform_and_model_edges(world);
    click_control(world, MATCH_EDGE_WINDOW, "Position");
    assert_eq!(
        match_edge_state(world).continuity,
        GuiFreeformMatchEdgeContinuity::Position
    );
}

#[then("the MCAD Software reports “Match failed”")]
fn then_reports_match_failed(world: &mut ApplicationWorld) {
    assert!(
        super::super::diagnostics::window_geometry(MATCH_FAILED_MODAL).is_some(),
        "expected Match failed modal, saw {}",
        world.text()
    );
    let text = super::super::world::squeezed(&world.window_text(MATCH_FAILED_MODAL));
    assert!(
        text.contains("Matchfailed") && text.contains("Edit") && text.contains("Cancel"),
        "expected Match failed modal with Edit and Cancel, saw {text}"
    );
}

#[then("the Match Edge dialog is shown again.")]
fn then_match_edge_dialog_shown_again(world: &mut ApplicationWorld) {
    assert!(
        super::super::diagnostics::window_geometry(MATCH_FAILED_MODAL).is_none(),
        "expected Match failed modal closed after Edit"
    );
    assert!(
        super::super::diagnostics::window_geometry(MATCH_EDGE_WINDOW).is_some(),
        "expected Match Edge dialog visible again after Edit"
    );
    assert!(
        match_edge_state(world).preview_active,
        "expected Match Edge preview retained after Edit"
    );
}

#[given("accepting the operation produces the captured Match failure")]
fn given_accepting_produces_match_failure(world: &mut ApplicationWorld) {
    click_control(world, MATCH_EDGE_WINDOW, "OK");
    then_reports_match_failed(world);
}

#[given("the user chooses Edit to return to the Match Edge dialog")]
fn given_user_chooses_edit_to_return(world: &mut ApplicationWorld) {
    click_control(world, MATCH_FAILED_MODAL, "Edit");
    then_match_edge_dialog_shown_again(world);
}

#[then("the dialog closes and the preview is removed.")]
fn then_dialog_closes_and_preview_removed(world: &mut ApplicationWorld) {
    assert!(
        super::super::diagnostics::window_geometry(MATCH_EDGE_WINDOW).is_none(),
        "expected Match Edge dialog closed after Cancel"
    );
    let st = match_edge_state(world);
    assert!(!st.active, "expected Match Edge inactive after Cancel");
    assert!(!st.preview_active, "expected Match Edge preview cleared");
    assert_eq!(
        count_color_triangles(world, POSITION_PREVIEW_COLOR),
        0,
        "expected Position preview triangles removed"
    );
    assert_eq!(
        count_color_triangles(world, TANGENT_PREVIEW_COLOR),
        0,
        "expected Tangent preview triangles removed"
    );
}

#[when("Target Chain is checked")]
fn when_target_chain_checked(world: &mut ApplicationWorld) {
    click_control(world, MATCH_EDGE_WINDOW, "TargetChain");
}

#[then("the checkbox is checked and OK remains disabled.")]
fn then_target_chain_checked_and_ok_disabled(world: &mut ApplicationWorld) {
    assert!(
        match_edge_state(world).target_chain,
        "expected Target Chain checkbox checked"
    );
    assert!(
        world.run_in_window(MATCH_EDGE_WINDOW, "OK").alpha < 200,
        "expected OK to remain disabled with no selected edges"
    );
}
