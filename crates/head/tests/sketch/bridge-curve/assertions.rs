// SPDX-License-Identifier: GPL-2.0-only
//! Assertion (`#[then]`) steps for `features/sketch/bridge-curve`.
use super::super::super::{ApplicationWorld, diagnostics};
use super::{
    assert_dimensions_needed, baseline_fit_spline_positions, baseline_spline_count,
    fit_spline_positions, spline_count,
};
use cucumber::then;
use oblikovati_session::selection::SketchPickTarget;

#[then("the prompt is Select first curve")]
fn prompt_select_first(world: &mut ApplicationWorld) {
    world.expect_text("Select first curve");
}

#[then("Select second curve appears")]
#[then("the prompt is Select second curve")]
#[then("the prompt becomes Select second curve")]
#[then("Select second curve remains")]
fn prompt_select_second(world: &mut ApplicationWorld) {
    world.expect_text("Select second curve");
}

#[then("Select second curve remains and no connector is committed")]
fn prompt_second_no_connector(world: &mut ApplicationWorld) {
    world.expect_text("Select second curve");
    assert_eq!(spline_count(world), baseline_spline_count(world));
}

#[then("the arc is highlighted and Select second curve appears")]
fn arc_highlighted_and_second(world: &mut ApplicationWorld) {
    world.expect_text("Select second curve");
    let edit = world.app().owner.active_sketch_edit().expect("active edit");
    let picks = world
        .app()
        .owner
        .documents()
        .workspace()
        .session(edit.document)
        .expect("session")
        .selected_sketch_picks(edit.sketch);
    assert!(!picks.is_empty(), "expected selected arc highlight");
}

#[then("Select second curve appears and its right endpoint is highlighted")]
fn second_and_right_endpoint_highlighted(world: &mut ApplicationWorld) {
    world.expect_text("Select second curve");
    let edit = world.app().owner.active_sketch_edit().expect("active edit");
    let geometry = world.edited_geometry();
    let picks = world
        .app()
        .owner
        .documents()
        .workspace()
        .session(edit.document)
        .expect("session")
        .selected_sketch_picks(edit.sketch);
    let has_right_ep = picks.iter().any(|p| {
        if let SketchPickTarget::Entity(id) = p.target() {
            geometry.point(id).is_ok_and(|pt| {
                (pt.position[0] + 1.0).abs() < 0.05 && (pt.position[1] + 2.0).abs() < 0.05
            })
        } else {
            false
        }
    });
    assert!(has_right_ep, "expected right endpoint (-1,-2) highlighted");
}

#[then("no connector or error dialog is visible")]
fn no_connector_or_error(world: &mut ApplicationWorld) {
    assert_eq!(spline_count(world), baseline_spline_count(world));
    assert!(diagnostics::window_geometry("Error").is_none());
}

#[then("a connector is committed and Ready returns")]
#[then("a connector is committed and Ready appears")]
#[then("Ready appears and the long connecting curve is retained")]
fn connector_committed_ready(world: &mut ApplicationWorld) {
    world.expect_ready();
    assert!(spline_count(world) > baseline_spline_count(world));
}

#[then("the interpolation spline changes shape while 41 dimensions are still needed")]
fn fit_spline_changed_and_41_dof(world: &mut ApplicationWorld) {
    assert_ne!(
        fit_spline_positions(world),
        baseline_fit_spline_positions(world)
    );
    assert_dimensions_needed(world, 41);
}

#[then("Ready returns with the original spline shapes visible")]
fn ready_with_original_splines(world: &mut ApplicationWorld) {
    world.expect_ready();
    assert_eq!(
        fit_spline_positions(world),
        baseline_fit_spline_positions(world)
    );
}

#[then("no new connector is visible and 112 dimensions are still needed")]
fn no_connector_and_112_dof(world: &mut ApplicationWorld) {
    assert_eq!(spline_count(world), baseline_spline_count(world));
    assert_dimensions_needed(world, 112);
}

#[then("the original spline shapes remain with no visible new connector")]
fn original_splines_no_connector(world: &mut ApplicationWorld) {
    assert_eq!(spline_count(world), baseline_spline_count(world));
    assert_eq!(
        fit_spline_positions(world),
        baseline_fit_spline_positions(world)
    );
}

#[then("the indicator remains 112 dimensions needed")]
fn indicator_remains_112(world: &mut ApplicationWorld) {
    assert_dimensions_needed(world, 112);
}

#[then("the connector disappears and the earlier interpolation shape returns")]
fn connector_gone_and_shape_restored(world: &mut ApplicationWorld) {
    assert_eq!(spline_count(world), baseline_spline_count(world));
    assert_eq!(
        fit_spline_positions(world),
        baseline_fit_spline_positions(world)
    );
}

#[then("the connector and changed interpolation shape return")]
fn connector_and_changed_shape_return(world: &mut ApplicationWorld) {
    assert_eq!(spline_count(world), baseline_spline_count(world) + 1);
    assert_ne!(
        fit_spline_positions(world),
        baseline_fit_spline_positions(world)
    );
}

#[then("the MCAD Software returns to Ready and a straight-looking connector spans the gap")]
fn ready_and_straight_connector(world: &mut ApplicationWorld) {
    world.expect_ready();
    assert_eq!(spline_count(world), baseline_spline_count(world) + 1);
}

#[then("the original line extents remain visible")]
fn original_lines_remain(world: &mut ApplicationWorld) {
    assert_eq!(world.edited_geometry().lines().len(), 2);
}

#[then("the gap connector disappears")]
#[then("the connecting curve disappears")]
fn connector_disappears(world: &mut ApplicationWorld) {
    assert_eq!(spline_count(world), baseline_spline_count(world));
}

#[then("the gap connector returns")]
#[then("the connecting curve returns")]
#[then("the connector returns")]
fn connector_returns(world: &mut ApplicationWorld) {
    assert_eq!(spline_count(world), baseline_spline_count(world) + 1);
}

#[then("Ready appears with a second connector at the opposite endpoints")]
fn second_connector_appears(world: &mut ApplicationWorld) {
    world.expect_ready();
    assert_eq!(spline_count(world), baseline_spline_count(world) + 2);
}

#[then("the earlier connector remains visible")]
fn earlier_connector_remains(world: &mut ApplicationWorld) {
    assert!(spline_count(world) >= baseline_spline_count(world) + 2);
}

#[then("only the second connector disappears")]
fn only_second_connector_disappears(world: &mut ApplicationWorld) {
    assert_eq!(spline_count(world), baseline_spline_count(world) + 1);
}

#[then("the second connector returns")]
fn second_connector_returns(world: &mut ApplicationWorld) {
    assert_eq!(spline_count(world), baseline_spline_count(world) + 2);
}

#[then("generic constraint controls are available")]
fn generic_constraint_controls_available(world: &mut ApplicationWorld) {
    let has_control = world.shows("Delete")
        || world.shows("Delete Constraints")
        || world.shows("Show Constraints")
        || world.shows("Coincident");
    assert!(
        has_control,
        "expected generic constraint controls in join context menu"
    );
}
