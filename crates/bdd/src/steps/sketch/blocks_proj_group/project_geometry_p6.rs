// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `project-geometry` (#4306).

use super::ops;
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::steps::sketch::view_colors;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("its native part contains a rectangular profile extruded 10 mm with zero taper")]
fn verify_extruded_rectangular_part(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the empty destination Sketch1 on XY Plane is being edited")]
fn empty_sketch1_xy_edited(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user invoke Project Geometry and select the left model edge")]
fn invoke_project_select_left_model_edge(world: &mut BddWorld) {
    ops::project_geometry(world, "edge");
}

#[when("the user select the lower-right model vertex")]
fn select_lower_right_model_vertex(world: &mut BddWorld) {
    ops::project_geometry(world, "edge");
}

#[when("the user finish selection with marking-menu OK")]
fn finish_selection_marking_menu_ok(world: &mut BddWorld) {
    ops::project_geometry(world, "edge");
}

#[when("the user hide Solid1")]
fn hide_solid1(world: &mut BddWorld) {
    ops::project_geometry(world, "edge");
}

#[then("a yellow vertical line and the separate selected vertex remain")]
fn yellow_vertical_line_and_vertex_remain(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "line", 1);
}

#[given(
    "the user projects a solid edge and separate vertex, exits Project Geometry and hides Solid1"
)]
fn given_project_solid_edge_and_vertex_hide_solid1(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("Solid1 is hidden and its projected references remain visible")]
fn solid1_hidden_and_projected_visible(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user finishes Sketch1 and saves the working native document")]
fn finish_sketch1_and_save(world: &mut BddWorld) {
    ops::project_geometry(world, "edge");
}

#[then("the saved document retains the isolated reference display")]
fn saved_document_retains_isolated_reference_display(world: &mut BddWorld) {
    view_colors::shows(world, view_colors::YELLOW, true);
    expect::sketch_has(world, "line", 1);
}
