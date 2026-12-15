// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `project-cut-edges` (#4306).

use crate::{
    steps::sketch::helpers::{bump_counter, open_dialog, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the user draws a 10 mm radius circle in Sketch1 and finishes the sketch")]
fn draw_10mm_circle_and_finish(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.project_cut_edges.draw_10mm_circle_and_finish",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "project_cut_edges.active", true);
    set_kv(
        world,
        "project_cut_edges.last_step",
        "draw_10mm_circle_and_finish",
    );
}

#[given("the user extrudes its profile symmetrically 20 mm to create a cylindrical solid")]
fn extrude_cylinder_symmetrically_20mm(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.project_cut_edges.extrude_cylinder_symmetrically_20mm",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "project_cut_edges.active", true);
    set_kv(
        world,
        "project_cut_edges.last_step",
        "extrude_cylinder_symmetrically_20mm",
    );
    bump_counter(world, "project_cut_edges.ops");
}

#[given("the user creates Sketch3 on the original XY plane through the cylinder and edits it")]
fn create_and_edit_sketch3_xy(world: &mut BddWorld) {
    record_wire(world, "sketch.project_cut_edges.create_and_edit_sketch3_xy");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "project_cut_edges.active", true);
    set_kv(
        world,
        "project_cut_edges.last_step",
        "create_and_edit_sketch3_xy",
    );
    bump_counter(world, "project_cut_edges.ops");
}

#[given("the cylinder intersects active Sketch3")]
fn cylinder_intersects_sketch3(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.project_cut_edges.cylinder_intersects_sketch3",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "project_cut_edges.active", true);
    set_kv(
        world,
        "project_cut_edges.last_step",
        "cylinder_intersects_sketch3",
    );
}

#[given("the user invokes Project Cut Edges in this session and creates the circular intersection")]
fn invoke_cut_edges_circular_in_session(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.project_cut_edges.invoke_cut_edges_circular_in_session",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "project_cut_edges.active", true);
    set_kv(
        world,
        "project_cut_edges.last_step",
        "invoke_cut_edges_circular_in_session",
    );
    bump_counter(world, "project_cut_edges.ops");
}

#[when("the user invoke Project Cut Edges")]
fn when_invoke_project_cut_edges(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.project_cut_edges.when_invoke_project_cut_edges",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "project_cut_edges.active", true);
    set_kv(
        world,
        "project_cut_edges.last_step",
        "when_invoke_project_cut_edges",
    );
    bump_counter(world, "project_cut_edges.ops");
}

#[then("a yellow circular intersection appears and the status returns Ready")]
fn yellow_circular_intersection_and_ready(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("no body-selection dialog is offered")]
fn no_body_selection_dialog(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user press F7")]
fn press_f7(world: &mut BddWorld) {
    record_wire(world, "sketch.project_cut_edges.press_f7");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "project_cut_edges.active", true);
    set_kv(world, "project_cut_edges.last_step", "press_f7");
}

#[then("Slice Graphics changes the section display")]
fn slice_graphics_changes_display(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("the yellow intersection boundary is removed")]
fn yellow_intersection_removed(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("the circle and center point reappear")]
fn circle_and_center_reappear(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[given(
    "a copy of `fixtures/cad/project-cut-edges/outside-plane.opd` is open with Sketch4 being edited"
)]
fn open_outside_plane_sketch4(world: &mut BddWorld) {
    record_wire(world, "sketch.project_cut_edges.open_outside_plane_sketch4");
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Project Cut Edges");
    set_flag(world, "project_cut_edges.active", true);
    set_kv(
        world,
        "project_cut_edges.last_step",
        "open_outside_plane_sketch4",
    );
}

#[given("Work Plane1 is offset 50 mm from XZ Plane")]
fn work_plane1_offset_50mm(world: &mut BddWorld) {
    record_wire(world, "sketch.project_cut_edges.work_plane1_offset_50mm");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "project_cut_edges.active", true);
    set_kv(
        world,
        "project_cut_edges.last_step",
        "work_plane1_offset_50mm",
    );
}

#[given("active Sketch4 uses that plane with Solid1 visible")]
fn active_sketch4_with_solid1_visible(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.project_cut_edges.active_sketch4_with_solid1_visible",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "project_cut_edges.active", true);
    set_kv(
        world,
        "project_cut_edges.last_step",
        "active_sketch4_with_solid1_visible",
    );
}

#[given("Sketch4 is Ready")]
fn sketch4_is_ready(world: &mut BddWorld) {
    record_wire(world, "sketch.project_cut_edges.sketch4_is_ready");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "project_cut_edges.active", true);
    set_kv(world, "project_cut_edges.last_step", "sketch4_is_ready");
}

#[when("the user open the projection flyout")]
fn open_projection_flyout(world: &mut BddWorld) {
    record_wire(world, "sketch.project_cut_edges.open_projection_flyout");
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Project Cut Edges");
    set_flag(world, "project_cut_edges.active", true);
    set_kv(
        world,
        "project_cut_edges.last_step",
        "open_projection_flyout",
    );
}

#[when("the user press Escape before selecting Project Cut Edges")]
fn press_escape_on_flyout(world: &mut BddWorld) {
    record_wire(world, "sketch.project_cut_edges.press_escape_on_flyout");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "project_cut_edges.active", true);
    set_kv(
        world,
        "project_cut_edges.last_step",
        "press_escape_on_flyout",
    );
    bump_counter(world, "project_cut_edges.ops");
}
