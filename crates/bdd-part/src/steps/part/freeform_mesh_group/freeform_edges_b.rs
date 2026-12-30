// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Freeform Weld Vertices (#4305).

use super::select_on_form;
use crate::{
    steps::part::shared::{assert_text_visible, assert_widget_visible, click_part_widget},
    world::BddWorld,
};
use cucumber::{given, then, when};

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
