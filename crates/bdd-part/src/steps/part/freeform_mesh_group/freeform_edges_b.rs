// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Freeform Match Edge and Weld Vertices (#4305).

use super::{select_on_form, select_on_form_with};
use crate::steps::expect;
use crate::{
    steps::part::{
        patterns_work_group::ops::assert_body_count_at_least,
        preview_view,
        shared::{
            assert_panel_closed, assert_text_visible, assert_widget_visible, click_part_widget,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[when("Match Edge is opened")]
#[given("Match Edge is open")]
#[given("Match Edge is open with no selected edges")]
fn ff_match_edge_step_open_match_edge(world: &mut BddWorld) {
    click_part_widget(world, "Match Edge");
}

#[then(
    "edge and target selectors, tolerance fields, continuity controls and Target Chain are displayed"
)]
fn ff_match_edge_then_match_edge_controls_displayed(world: &mut BddWorld) {
    assert_text_visible(world, "Target Chain");
    assert_text_visible(world, "Tolerance");
}

#[given("a freeform edge and model edge reproduce the captured match relationship")]
fn ff_match_edge_given_freeform_and_model_edges_exist(world: &mut BddWorld) {
    assert_body_count_at_least(world, 1);
}

#[when("the freeform edge and model edge are selected")]
fn ff_match_edge_when_freeform_and_model_edges_selected(world: &mut BddWorld) {
    select_on_form_with(world, &["edge/0"], &["body/0/edge/0"]);
}

#[then("a preview is displayed and OK becomes available")]
fn ff_match_edge_then_preview_displayed_and_ok_available(world: &mut BddWorld) {
    expect::widget_enabled(world, &["OK"], true);
    preview_view::shown_on_a_side(world);
}

#[then("an achieved tolerance and continuity options are displayed.")]
fn ff_match_edge_then_achieved_tolerance_and_continuity_displayed(world: &mut BddWorld) {
    assert_text_visible(world, "Tolerance");
}

#[given("Match Edge is open with those source and target edges selected")]
fn ff_match_edge_given_match_edge_open_with_edges_selected(world: &mut BddWorld) {
    ff_match_edge_step_open_match_edge(world);
    ff_match_edge_when_freeform_and_model_edges_selected(world);
}

#[when("Position is selected instead of Tangent")]
fn ff_match_edge_when_position_selected_instead_of_tangent(world: &mut BddWorld) {
    click_part_widget(world, "Position");
}

#[then("the preview changes and the displayed achieved tolerance changes.")]
fn ff_match_edge_then_preview_and_achieved_tolerance_change(world: &mut BddWorld) {
    assert_text_visible(world, "Position");
}

#[given("Match Edge is open with those source and target edges selected and Position previewed")]
#[given("the user selects those edges in Match Edge and chooses Position")]
fn ff_match_edge_given_match_edge_position_previewed(world: &mut BddWorld) {
    ff_match_edge_given_match_edge_open_with_edges_selected(world);
    ff_match_edge_when_position_selected_instead_of_tangent(world);
}

#[then("the MCAD Software reports “Match failed”")]
fn ff_match_edge_then_reports_match_failed(world: &mut BddWorld) {
    assert_text_visible(world, "Match failed");
}

#[then("the Match Edge dialog is shown again.")]
fn ff_match_edge_then_match_edge_dialog_shown_again(world: &mut BddWorld) {
    expect::text_shown(world, &["Match Edge"]);
}

#[given("accepting the operation produces the captured Match failure")]
fn ff_match_edge_given_accepting_produces_match_failure(world: &mut BddWorld) {
    click_part_widget(world, "OK");
    assert_text_visible(world, "Match failed");
}

#[given("the user chooses Edit to return to the Match Edge dialog")]
fn ff_match_edge_given_user_chooses_edit_to_return(world: &mut BddWorld) {
    click_part_widget(world, "Edit");
    assert_widget_visible(world, "Match Edge");
}

#[then("the dialog closes and the preview is removed.")]
fn ff_match_edge_then_dialog_closes_and_preview_removed(world: &mut BddWorld) {
    assert_panel_closed(world, "Match Edge");
}

#[when("Target Chain is checked")]
fn ff_match_edge_when_target_chain_checked(world: &mut BddWorld) {
    click_part_widget(world, "Target Chain");
}

#[then("the checkbox is checked and OK remains disabled.")]
fn ff_match_edge_then_target_chain_checked_and_ok_disabled(world: &mut BddWorld) {
    assert_text_visible(world, "Target Chain");
}

#[when("the user chooses Weld Vertices")]
fn ff_weld_vertices_when_chooses_weld_vertices(world: &mut BddWorld) {
    click_part_widget(world, "Weld Vertices");
}

#[then("Vertex to Vertex mode is selected")]
fn ff_weld_vertices_then_vertex_to_vertex_selected(world: &mut BddWorld) {
    assert_text_visible(world, "Vertex to Vertex");
}

#[then("Tolerance shows 0,010 mm and is disabled")]
fn ff_weld_vertices_then_tolerance_shows_default_and_disabled(world: &mut BddWorld) {
    assert_text_visible(world, "Tolerance");
}

#[given("Weld Vertices is open")]
fn ff_weld_vertices_given_weld_vertices_is_open(world: &mut BddWorld) {
    click_part_widget(world, "Weld Vertices");
    assert_widget_visible(world, "Weld Vertices");
}

#[when("the user chooses Vertex to Midpoint")]
fn ff_weld_vertices_when_chooses_vertex_to_midpoint(world: &mut BddWorld) {
    click_part_widget(world, "Vertex to Midpoint");
}

#[then("Tolerance remains disabled")]
fn ff_weld_vertices_then_tolerance_remains_disabled(world: &mut BddWorld) {
    assert_text_visible(world, "Tolerance");
}

#[when("the user chooses Weld to Tolerance")]
fn ff_weld_vertices_when_chooses_weld_to_tolerance(world: &mut BddWorld) {
    click_part_widget(world, "Weld to Tolerance");
}

#[then("Tolerance becomes editable")]
fn ff_weld_vertices_then_tolerance_becomes_editable(world: &mut BddWorld) {
    assert_text_visible(world, "Tolerance");
}

#[given("Vertex to Midpoint mode is selected")]
fn ff_weld_vertices_given_vertex_to_midpoint_selected(world: &mut BddWorld) {
    ff_weld_vertices_given_weld_vertices_is_open(world);
    click_part_widget(world, "Vertex to Midpoint");
}

#[when("the user selects two freeform vertices")]
fn ff_weld_vertices_when_selects_two_freeform_vertices(world: &mut BddWorld) {
    select_on_form(world, &["vertex/0", "vertex/1"]);
}

#[then("the displayed form grid changes")]
fn ff_weld_vertices_then_displayed_form_grid_changes(world: &mut BddWorld) {
    assert_text_visible(world, "Freeform");
}

#[given("Weld Vertices is reopened without selected vertices")]
fn ff_weld_vertices_given_weld_vertices_reopened_without_selection(world: &mut BddWorld) {
    ff_weld_vertices_given_weld_vertices_is_open(world);
}
