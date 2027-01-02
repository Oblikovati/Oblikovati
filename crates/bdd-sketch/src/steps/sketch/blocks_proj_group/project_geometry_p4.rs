// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `project-geometry` (#4306).

use super::{ops, projection_tool, source_sketch};
use crate::steps::expect;
use crate::steps::shell::browser_tree::tree;
use crate::steps::sketch::model_checks;
use crate::steps::sketch::trace;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user choose Replace Reference")]
fn choose_replace_reference(world: &mut BddWorld) {
    if world.find_widget("Replace Reference").is_err() {
        source_sketch::open_link_menu(world);
    }
    trace::note_start(world);
    ops::click_ui(world, "Replace Reference");
}

#[then("the prompt asks for an edge or curve to replace the reference with")]
fn prompt_asks_for_replacement_curve(world: &mut BddWorld) {
    expect::status(
        world,
        &["Select an edge or curve to replace the reference with"],
    );
}

#[when("the user press Escape before choosing another curve")]
fn escape_before_choosing_curve(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then("the projected line remains yellow and Sketch3 remains Fully Constrained")]
fn projected_line_remains_yellow_fully_constrained(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    trace::is_unchanged(world);
    projection_tool::has_links(world, "line", 1);
    projection_tool::is_yellow(world);
    expect::dimensions_needed(world, 0);
}

#[given("the projected references are present in Sketch3")]
fn projected_references_present_sketch3(world: &mut BddWorld) {
    projection_tool::has_links(world, "arc", 1);
    projection_tool::has_links(world, "line", 1);
}

#[when("the user finishes Sketch3 and saves the working native document")]
fn finish_sketch3_and_save(world: &mut BddWorld) {
    ops::finish_and_save(world);
}

#[when("the user closes and reopens that document")]
fn close_and_reopen_document(world: &mut BddWorld) {
    ops::close_and_reopen(world, "Sketch3");
}

#[then("the yellow projected arc and line remain visible with the source hidden")]
fn yellow_projected_arc_and_line_persist(world: &mut BddWorld) {
    model_checks::sketch_is_shown(world, "Sketch2", false);
    projected_references_present_sketch3(world);
    projection_tool::is_yellow(world);
}

#[given("the user finishes Sketch3, saves the working native document, closes it and reopens it")]
fn finish_save_close_reopen_sketch3(world: &mut BddWorld) {
    ops::finish_and_save(world);
    ops::close_and_reopen(world, "Sketch3");
}

#[given("Sketch3 is being edited")]
fn sketch3_is_being_edited(world: &mut BddWorld) {
    model_checks::edited_sketch_is(world, "Sketch3");
}

#[when("the user expand Origin using the Right arrow key")]
fn expand_origin_with_right_arrow(world: &mut BddWorld) {
    tree::choose(world, "Origin");
    ops::tap_key(world, "Right");
    tree::expect_rows(world, &["Z Axis", "Center Point"], true);
}

#[when("the user invoke Project Geometry and select Z Axis")]
fn invoke_project_select_z_axis(world: &mut BddWorld) {
    projection_tool::start(world);
    tree::choose(world, "Z Axis");
    projection_tool::has_links(world, "line", 2);
}

#[when("the user select Center Point")]
fn select_center_point_in_browser(world: &mut BddWorld) {
    tree::choose(world, "Center Point");
    projection_tool::has_links(world, "point", 1);
}

#[then("a yellow horizontal axis reference remains through the origin")]
fn yellow_axis_reference_through_origin(world: &mut BddWorld) {
    projection_tool::has_horizontal_line_through_origin(world);
    projection_tool::is_yellow(world);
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
    yellow_axis_reference_through_origin(world);
}

#[given("the user edits Sketch2, creates a separate horizontal source line, and finishes Sketch2")]
fn create_horizontal_source_line_in_sketch2(world: &mut BddWorld) {
    source_sketch::draw_horizontal(world, "Sketch2");
}
