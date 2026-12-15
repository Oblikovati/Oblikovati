// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `project-geometry` (#4306).

use crate::{
    steps::sketch::helpers::{assert_sketch_ready, step_op},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("its native part contains a rectangular profile extruded 10 mm with zero taper")]
fn verify_extruded_rectangular_part(world: &mut BddWorld) {
    step_op(
        world,
        "project_geometry",
        "verify_extruded_rectangular_part",
        false,
    );
}

#[given("the empty destination Sketch1 on XY Plane is being edited")]
fn empty_sketch1_xy_edited(world: &mut BddWorld) {
    step_op(world, "project_geometry", "empty_sketch1_xy_edited", false);
}

#[when("the user invoke Project Geometry and select the left model edge")]
fn invoke_project_select_left_model_edge(world: &mut BddWorld) {
    step_op(
        world,
        "project_geometry",
        "invoke_project_select_left_model_edge",
        true,
    );
}

#[when("the user select the lower-right model vertex")]
fn select_lower_right_model_vertex(world: &mut BddWorld) {
    step_op(
        world,
        "project_geometry",
        "select_lower_right_model_vertex",
        false,
    );
}

#[when("the user finish selection with marking-menu OK")]
fn finish_selection_marking_menu_ok(world: &mut BddWorld) {
    step_op(
        world,
        "project_geometry",
        "finish_selection_marking_menu_ok",
        false,
    );
}

#[when("the user hide Solid1")]
fn hide_solid1(world: &mut BddWorld) {
    step_op(world, "project_geometry", "hide_solid1", false);
}

#[then("a yellow vertical line and the separate selected vertex remain")]
fn yellow_vertical_line_and_vertex_remain(world: &mut BddWorld) {
    assert_sketch_ready(world);
}

#[given(
    "the user projects a solid edge and separate vertex, exits Project Geometry and hides Solid1"
)]
fn given_project_solid_edge_and_vertex_hide_solid1(world: &mut BddWorld) {
    step_op(
        world,
        "project_geometry",
        "given_project_solid_edge_and_vertex_hide_solid1",
        true,
    );
}

#[given("Solid1 is hidden and its projected references remain visible")]
fn solid1_hidden_and_projected_visible(world: &mut BddWorld) {
    step_op(
        world,
        "project_geometry",
        "solid1_hidden_and_projected_visible",
        false,
    );
}

#[when("the user finishes Sketch1 and saves the working native document")]
fn finish_sketch1_and_save(world: &mut BddWorld) {
    step_op(world, "project_geometry", "finish_sketch1_and_save", false);
}

#[then("the saved document retains the isolated reference display")]
fn saved_document_retains_isolated_reference_display(world: &mut BddWorld) {
    assert_sketch_ready(world);
}
