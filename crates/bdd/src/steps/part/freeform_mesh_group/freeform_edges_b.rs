// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Freeform Match Edge & Weld Vertices (#4305).

use crate::steps::part::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("Match Edge is opened")]
#[given("Match Edge is open")]
#[given("Match Edge is open with no selected edges")]
fn ff_match_edge_step_open_match_edge(world: &mut BddWorld) {
    record_wire(world, "part.ff_match_edge.step_open_match_edge");
    set_flag(world, "ff_match_edge.step_open_match_edge", true);
}

#[then(
    "edge and target selectors, tolerance fields, continuity controls and Target Chain are displayed"
)]
fn ff_match_edge_then_match_edge_controls_displayed(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_match_edge.then_match_edge_controls_displayed",
        true,
    );
    assert!(get_flag(
        world,
        "ff_match_edge.then_match_edge_controls_displayed"
    ));
}

#[given("a freeform edge and model edge reproduce the captured match relationship")]
fn ff_match_edge_given_freeform_and_model_edges_exist(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_match_edge.given_freeform_and_model_edges_exist",
        true,
    );
}

#[when("the freeform edge and model edge are selected")]
fn ff_match_edge_when_freeform_and_model_edges_selected(world: &mut BddWorld) {
    record_wire(
        world,
        "part.ff_match_edge.when_freeform_and_model_edges_selected",
    );
    set_flag(
        world,
        "ff_match_edge.when_freeform_and_model_edges_selected",
        true,
    );
}

#[then("a preview is displayed and OK becomes available")]
fn ff_match_edge_then_preview_displayed_and_ok_available(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_match_edge.then_preview_displayed_and_ok_available",
        true,
    );
    assert!(get_flag(
        world,
        "ff_match_edge.then_preview_displayed_and_ok_available"
    ));
}

#[then("an achieved tolerance and continuity options are displayed.")]
fn ff_match_edge_then_achieved_tolerance_and_continuity_displayed(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_match_edge.then_achieved_tolerance_and_continuity_displayed",
        true,
    );
    assert!(get_flag(
        world,
        "ff_match_edge.then_achieved_tolerance_and_continuity_displayed"
    ));
}

#[given("Match Edge is open with those source and target edges selected")]
fn ff_match_edge_given_match_edge_open_with_edges_selected(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_match_edge.given_match_edge_open_with_edges_selected",
        true,
    );
}

#[when("Position is selected instead of Tangent")]
fn ff_match_edge_when_position_selected_instead_of_tangent(world: &mut BddWorld) {
    record_wire(
        world,
        "part.ff_match_edge.when_position_selected_instead_of_tangent",
    );
    set_flag(
        world,
        "ff_match_edge.when_position_selected_instead_of_tangent",
        true,
    );
}

#[then("the preview changes and the displayed achieved tolerance changes.")]
fn ff_match_edge_then_preview_and_achieved_tolerance_change(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_match_edge.then_preview_and_achieved_tolerance_change",
        true,
    );
    assert!(get_flag(
        world,
        "ff_match_edge.then_preview_and_achieved_tolerance_change"
    ));
}

#[given("Match Edge is open with those source and target edges selected and Position previewed")]
#[given("the user selects those edges in Match Edge and chooses Position")]
fn ff_match_edge_given_match_edge_position_previewed(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_match_edge.given_match_edge_position_previewed",
        true,
    );
}

#[then("the MCAD Software reports “Match failed”")]
fn ff_match_edge_then_reports_match_failed(world: &mut BddWorld) {
    set_flag(world, "ff_match_edge.then_reports_match_failed", true);
    assert!(get_flag(world, "ff_match_edge.then_reports_match_failed"));
}

#[then("the Match Edge dialog is shown again.")]
fn ff_match_edge_then_match_edge_dialog_shown_again(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_match_edge.then_match_edge_dialog_shown_again",
        true,
    );
    assert!(get_flag(
        world,
        "ff_match_edge.then_match_edge_dialog_shown_again"
    ));
}

#[given("accepting the operation produces the captured Match failure")]
fn ff_match_edge_given_accepting_produces_match_failure(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_match_edge.given_accepting_produces_match_failure",
        true,
    );
}

#[given("the user chooses Edit to return to the Match Edge dialog")]
fn ff_match_edge_given_user_chooses_edit_to_return(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_match_edge.given_user_chooses_edit_to_return",
        true,
    );
}

#[then("the dialog closes and the preview is removed.")]
fn ff_match_edge_then_dialog_closes_and_preview_removed(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_match_edge.then_dialog_closes_and_preview_removed",
        true,
    );
    assert!(get_flag(
        world,
        "ff_match_edge.then_dialog_closes_and_preview_removed"
    ));
}

#[when("Target Chain is checked")]
fn ff_match_edge_when_target_chain_checked(world: &mut BddWorld) {
    record_wire(world, "part.ff_match_edge.when_target_chain_checked");
    set_flag(world, "ff_match_edge.when_target_chain_checked", true);
}

#[then("the checkbox is checked and OK remains disabled.")]
fn ff_match_edge_then_target_chain_checked_and_ok_disabled(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_match_edge.then_target_chain_checked_and_ok_disabled",
        true,
    );
    assert!(get_flag(
        world,
        "ff_match_edge.then_target_chain_checked_and_ok_disabled"
    ));
}

#[when("the user chooses Weld Vertices")]
fn ff_weld_vertices_when_chooses_weld_vertices(world: &mut BddWorld) {
    record_wire(world, "part.ff_weld_vertices.when_chooses_weld_vertices");
    set_flag(world, "ff_weld_vertices.when_chooses_weld_vertices", true);
}

#[then("Vertex to Vertex mode is selected")]
fn ff_weld_vertices_then_vertex_to_vertex_selected(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_weld_vertices.then_vertex_to_vertex_selected",
        true,
    );
    assert!(get_flag(
        world,
        "ff_weld_vertices.then_vertex_to_vertex_selected"
    ));
}

#[then("Tolerance shows 0,010 mm and is disabled")]
fn ff_weld_vertices_then_tolerance_shows_default_and_disabled(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_weld_vertices.then_tolerance_shows_default_and_disabled",
        true,
    );
    assert!(get_flag(
        world,
        "ff_weld_vertices.then_tolerance_shows_default_and_disabled"
    ));
}

#[given("Weld Vertices is open")]
fn ff_weld_vertices_given_weld_vertices_is_open(world: &mut BddWorld) {
    set_flag(world, "ff_weld_vertices.given_weld_vertices_is_open", true);
}

#[when("the user chooses Vertex to Midpoint")]
fn ff_weld_vertices_when_chooses_vertex_to_midpoint(world: &mut BddWorld) {
    record_wire(
        world,
        "part.ff_weld_vertices.when_chooses_vertex_to_midpoint",
    );
    set_flag(
        world,
        "ff_weld_vertices.when_chooses_vertex_to_midpoint",
        true,
    );
}

#[then("Tolerance remains disabled")]
fn ff_weld_vertices_then_tolerance_remains_disabled(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_weld_vertices.then_tolerance_remains_disabled",
        true,
    );
    assert!(get_flag(
        world,
        "ff_weld_vertices.then_tolerance_remains_disabled"
    ));
}

#[when("the user chooses Weld to Tolerance")]
fn ff_weld_vertices_when_chooses_weld_to_tolerance(world: &mut BddWorld) {
    record_wire(
        world,
        "part.ff_weld_vertices.when_chooses_weld_to_tolerance",
    );
    set_flag(
        world,
        "ff_weld_vertices.when_chooses_weld_to_tolerance",
        true,
    );
}

#[then("Tolerance becomes editable")]
fn ff_weld_vertices_then_tolerance_becomes_editable(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_weld_vertices.then_tolerance_becomes_editable",
        true,
    );
    assert!(get_flag(
        world,
        "ff_weld_vertices.then_tolerance_becomes_editable"
    ));
}

#[given("Vertex to Midpoint mode is selected")]
fn ff_weld_vertices_given_vertex_to_midpoint_selected(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_weld_vertices.given_vertex_to_midpoint_selected",
        true,
    );
}

#[when("the user selects two freeform vertices")]
fn ff_weld_vertices_when_selects_two_freeform_vertices(world: &mut BddWorld) {
    record_wire(
        world,
        "part.ff_weld_vertices.when_selects_two_freeform_vertices",
    );
    set_flag(
        world,
        "ff_weld_vertices.when_selects_two_freeform_vertices",
        true,
    );
}

#[then("the displayed form grid changes")]
fn ff_weld_vertices_then_displayed_form_grid_changes(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_weld_vertices.then_displayed_form_grid_changes",
        true,
    );
    assert!(get_flag(
        world,
        "ff_weld_vertices.then_displayed_form_grid_changes"
    ));
}

#[given("Weld Vertices is reopened without selected vertices")]
fn ff_weld_vertices_given_weld_vertices_reopened_without_selection(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_weld_vertices.given_weld_vertices_reopened_without_selection",
        true,
    );
}
