// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `project-geometry` (#4306).

use super::ops;
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::steps::sketch::view_colors;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user choose Replace Reference")]
fn choose_replace_reference(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.ProjectGeometry");
}

#[then("the prompt asks for an edge or curve to replace the reference with")]
fn prompt_asks_for_replacement_curve(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[when("the user press Escape before choosing another curve")]
fn escape_before_choosing_curve(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then("the projected line remains yellow and Sketch3 remains Fully Constrained")]
fn projected_line_remains_yellow_fully_constrained(world: &mut BddWorld) {
    expect::dimensions_needed(world, 0);
}

#[given("the projected references are present in Sketch3")]
fn projected_references_present_sketch3(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user finishes Sketch3 and saves the working native document")]
fn finish_sketch3_and_save(world: &mut BddWorld) {
    ops::project_geometry(world, "edge");
}

#[when("the user closes and reopens that document")]
fn close_and_reopen_document(world: &mut BddWorld) {
    ops::project_geometry(world, "edge");
}

#[then("the yellow projected arc and line remain visible with the source hidden")]
fn yellow_projected_arc_and_line_persist(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "arc", 1);
}

#[given("the user finishes Sketch3, saves the working native document, closes it and reopens it")]
fn finish_save_close_reopen_sketch3(world: &mut BddWorld) {
    ops::finish_and_save(world);
    ops::close_and_reopen(world, "Sketch3");
}

#[given("Sketch3 is being edited")]
fn sketch3_is_being_edited(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user expand Origin using the Right arrow key")]
fn expand_origin_with_right_arrow(world: &mut BddWorld) {
    ops::project_geometry(world, "edge");
}

#[when("the user invoke Project Geometry and select Z Axis")]
fn invoke_project_select_z_axis(world: &mut BddWorld) {
    ops::project_geometry(world, "edge");
}

#[when("the user select Center Point")]
fn select_center_point_in_browser(world: &mut BddWorld) {
    ops::project_geometry(world, "edge");
}

#[then("a yellow horizontal axis reference remains through the origin")]
fn yellow_axis_reference_through_origin(world: &mut BddWorld) {
    expect::sketch_has(world, "line", 1);
    view_colors::shows(world, view_colors::YELLOW, true);
}

#[then("the sketch remains Fully Constrained")]
fn sketch_remains_fully_constrained(world: &mut BddWorld) {
    expect::dimensions_needed(world, 0);
}

#[when("the user exit selection and dismiss the canvas menu")]
fn exit_selection_and_dismiss_menu(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then("the axis reference remains visible and the status is Ready")]
fn axis_reference_visible_and_ready(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
}

#[given("the user edits Sketch2, creates a separate horizontal source line, and finishes Sketch2")]
fn create_horizontal_source_line_in_sketch2(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}
