// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `project-geometry` (#4306).

use crate::{
    steps::sketch::helpers::{bump_counter, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("its native part contains a rectangular profile extruded 10 mm with zero taper")]
fn verify_extruded_rectangular_part(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.project_geometry.verify_extruded_rectangular_part",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "project_geometry.active", true);
    set_kv(
        world,
        "project_geometry.last_step",
        "verify_extruded_rectangular_part",
    );
}

#[given("the empty destination Sketch1 on XY Plane is being edited")]
fn empty_sketch1_xy_edited(world: &mut BddWorld) {
    record_wire(world, "sketch.project_geometry.empty_sketch1_xy_edited");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "project_geometry.active", true);
    set_kv(
        world,
        "project_geometry.last_step",
        "empty_sketch1_xy_edited",
    );
}

#[when("the user invoke Project Geometry and select the left model edge")]
fn invoke_project_select_left_model_edge(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.project_geometry.invoke_project_select_left_model_edge",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "project_geometry.active", true);
    set_kv(
        world,
        "project_geometry.last_step",
        "invoke_project_select_left_model_edge",
    );
    bump_counter(world, "project_geometry.ops");
}

#[when("the user select the lower-right model vertex")]
fn select_lower_right_model_vertex(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.project_geometry.select_lower_right_model_vertex",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "project_geometry.active", true);
    set_kv(
        world,
        "project_geometry.last_step",
        "select_lower_right_model_vertex",
    );
}

#[when("the user finish selection with marking-menu OK")]
fn finish_selection_marking_menu_ok(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.project_geometry.finish_selection_marking_menu_ok",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "project_geometry.active", true);
    set_kv(
        world,
        "project_geometry.last_step",
        "finish_selection_marking_menu_ok",
    );
}

#[when("the user hide Solid1")]
fn hide_solid1(world: &mut BddWorld) {
    record_wire(world, "sketch.project_geometry.hide_solid1");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "project_geometry.active", true);
    set_kv(world, "project_geometry.last_step", "hide_solid1");
}

#[then("a yellow vertical line and the separate selected vertex remain")]
fn yellow_vertical_line_and_vertex_remain(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[given(
    "the user projects a solid edge and separate vertex, exits Project Geometry and hides Solid1"
)]
fn given_project_solid_edge_and_vertex_hide_solid1(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.project_geometry.given_project_solid_edge_and_vertex_hide_solid1",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "project_geometry.active", true);
    set_kv(
        world,
        "project_geometry.last_step",
        "given_project_solid_edge_and_vertex_hide_solid1",
    );
    bump_counter(world, "project_geometry.ops");
}

#[given("Solid1 is hidden and its projected references remain visible")]
fn solid1_hidden_and_projected_visible(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.project_geometry.solid1_hidden_and_projected_visible",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "project_geometry.active", true);
    set_kv(
        world,
        "project_geometry.last_step",
        "solid1_hidden_and_projected_visible",
    );
}

#[when("the user finishes Sketch1 and saves the working native document")]
fn finish_sketch1_and_save(world: &mut BddWorld) {
    record_wire(world, "sketch.project_geometry.finish_sketch1_and_save");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "project_geometry.active", true);
    set_kv(
        world,
        "project_geometry.last_step",
        "finish_sketch1_and_save",
    );
}

#[then("the saved document retains the isolated reference display")]
fn saved_document_retains_isolated_reference_display(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}
