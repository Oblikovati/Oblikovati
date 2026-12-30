// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `project-geometry` (#4306).

use super::{ops, projection_tool};
use crate::steps::expect;
use crate::steps::shell::browser_tree::tree;
use crate::steps::sketch::model_checks;
use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_bdd_core::steps::sketch::right_click_free_place;

#[given("its native part contains a rectangular profile extruded 10 mm with zero taper")]
fn verify_extruded_rectangular_part(world: &mut BddWorld) {
    projection_tool::body_is_high(world, 1.0);
}

#[given("the empty destination Sketch1 on XY Plane is being edited")]
fn empty_sketch1_xy_edited(world: &mut BddWorld) {
    model_checks::edited_sketch_is(world, "Sketch1");
    projection_tool::has_links(world, "line", 0);
}

#[when("the user invoke Project Geometry and select the left model edge")]
fn invoke_project_select_left_model_edge(world: &mut BddWorld) {
    projection_tool::start(world);
    projection_tool::click_front(world, [0.0, 0.4]);
    projection_tool::has_links(world, "line", 1);
}

#[when("the user select the lower-right model vertex")]
fn select_lower_right_model_vertex(world: &mut BddWorld) {
    projection_tool::click_front(world, [1.0, 0.0]);
    projection_tool::has_links(world, "point", 2);
}

#[when("the user finish selection with marking-menu OK")]
fn finish_selection_marking_menu_ok(world: &mut BddWorld) {
    right_click_free_place(world);
    expect::menu_open(world, true);
    ops::click_ui(world, "OK");
    expect::status(world, &["Ready"]);
}

#[when("the user hide Solid1")]
fn hide_solid1(world: &mut BddWorld) {
    tree::set_open(world, ["Solid Bodies", "Solid1"], true);
    tree::choose_in_menu(world, "Solid1", "Visibility");
    model_checks::bodies_are_shown(world, false);
}

#[then("a yellow vertical line and the separate selected vertex remain")]
// The center point of the sketch is also a projection.
fn yellow_vertical_line_and_vertex_remain(world: &mut BddWorld) {
    projection_tool::has_links(world, "line", 1);
    projection_tool::has_links(world, "point", 2);
    projection_tool::is_yellow(world);
}

#[given(
    "the user projects a solid edge and separate vertex, exits Project Geometry and hides Solid1"
)]
fn given_project_solid_edge_and_vertex_hide_solid1(world: &mut BddWorld) {
    invoke_project_select_left_model_edge(world);
    select_lower_right_model_vertex(world);
    projection_tool::leave(world);
    hide_solid1(world);
}

#[given("Solid1 is hidden and its projected references remain visible")]
fn solid1_hidden_and_projected_visible(world: &mut BddWorld) {
    model_checks::bodies_are_shown(world, false);
    yellow_vertical_line_and_vertex_remain(world);
}

#[when("the user finishes Sketch1 and saves the working native document")]
fn finish_sketch1_and_save(world: &mut BddWorld) {
    ops::finish_and_save(world);
}

#[then("the saved document retains the isolated reference display")]
fn saved_document_retains_isolated_reference_display(world: &mut BddWorld) {
    projection_tool::is_yellow(world);
    expect::sketch_has(world, "line", 1);
}
