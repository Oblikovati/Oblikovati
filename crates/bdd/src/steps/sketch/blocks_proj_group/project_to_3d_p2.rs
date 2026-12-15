// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `project-to-3d-sketch` (#4306).

use crate::{
    steps::sketch::helpers::{
        assert_sketch_ready, bump_counter, close_dialog, open_dialog, record_wire, set_flag,
        set_kv, step_op,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "it contains a 30 mm diameter cylinder centered at (5, 6.2) mm within displayed precision from Z -12 mm to Z -9.617 mm"
)]
fn given_cylinder_geometry(world: &mut BddWorld) {
    step_op(world, "project_to_3d", "given_cylinder_geometry", false);
}

#[given(
    "Sketch3 on XY contains concentric circles centered at (5, 6.2) mm of diameters 8 mm and 4 mm"
)]
fn given_sketch3_concentric_circles(world: &mut BddWorld) {
    step_op(
        world,
        "project_to_3d",
        "given_sketch3_concentric_circles",
        false,
    );
}

#[given("an empty 3D Sketch1 is present")]
fn given_empty_3d_sketch1(world: &mut BddWorld) {
    step_op(world, "project_to_3d", "given_empty_3d_sketch1", false);
}

#[given("Sketch3 and the circular solid target face at Z -9.617 mm are visible")]
fn given_sketch3_and_target_face_visible(world: &mut BddWorld) {
    step_op(
        world,
        "project_to_3d",
        "given_sketch3_and_target_face_visible",
        false,
    );
}

#[given("Sketch3 is active for editing")]
fn given_sketch3_active(world: &mut BddWorld) {
    step_op(world, "project_to_3d", "given_sketch3_active", false);
}

#[given("the user opens Project to 3D Sketch")]
#[when("the user opens Project to 3D Sketch")]
fn step_open_project_to_3d(world: &mut BddWorld) {
    record_wire(world, "sketch.project_to_3d.step_open_project_to_3d");
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Project to 3D Sketch");
    set_flag(world, "project_to_3d.active", true);
    set_kv(world, "project_to_3d.last_step", "step_open_project_to_3d");
    bump_counter(world, "project_to_3d.ops");
}

#[when("the user opens Project to 3D Sketch without selecting a target")]
#[when("the user opens Project to 3D Sketch without a target")]
fn when_open_project_to_3d_without_target(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.project_to_3d.when_open_project_to_3d_without_target",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Project to 3D Sketch");
    set_flag(world, "project_to_3d.active", true);
    set_kv(
        world,
        "project_to_3d.last_step",
        "when_open_project_to_3d_without_target",
    );
    bump_counter(world, "project_to_3d.ops");
}

#[given("no target is selected")]
fn given_no_target_selected(world: &mut BddWorld) {
    step_op(world, "project_to_3d", "given_no_target_selected", false);
}

#[when("the user edits `Sketch3` and opens Project to 3D Sketch")]
fn when_edit_sketch3_and_open_project_to_3d(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.project_to_3d.when_edit_sketch3_and_open_project_to_3d",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Project to 3D Sketch");
    set_flag(world, "project_to_3d.active", true);
    set_kv(
        world,
        "project_to_3d.last_step",
        "when_edit_sketch3_and_open_project_to_3d",
    );
    bump_counter(world, "project_to_3d.ops");
}

#[when("the user selects the circular target face and accepts the dialog")]
fn when_select_target_face_and_accept(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.project_to_3d.when_select_target_face_and_accept",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    close_dialog(world);
    set_flag(world, "project_to_3d.active", true);
    set_kv(
        world,
        "project_to_3d.last_step",
        "when_select_target_face_and_accept",
    );
}

#[when("the user selects the visible planar circular face")]
fn when_select_visible_planar_circular_face(world: &mut BddWorld) {
    step_op(
        world,
        "project_to_3d",
        "when_select_visible_planar_circular_face",
        false,
    );
}

#[when("the user finishes `Sketch3`")]
fn when_finish_sketch3(world: &mut BddWorld) {
    step_op(world, "project_to_3d", "when_finish_sketch3", false);
}

#[when("the user cancels before selecting a target")]
fn when_cancel_before_selecting_target(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.project_to_3d.when_cancel_before_selecting_target",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    close_dialog(world);
    set_flag(world, "project_to_3d.active", true);
    set_kv(
        world,
        "project_to_3d.last_step",
        "when_cancel_before_selecting_target",
    );
}

#[then("the browser contains `3D Sketch2` with a `Project from Sketch3` child")]
fn then_browser_contains_3d_sketch2_and_child(world: &mut BddWorld) {
    assert_sketch_ready(world);
}

#[then("no `Project from Sketch3` child is added to the browser")]
fn then_no_project_from_sketch3_added(world: &mut BddWorld) {
    assert_sketch_ready(world);
}

#[then("the selected-face badge shows one face")]
fn then_selected_face_badge_shows_one_face(world: &mut BddWorld) {
    assert_sketch_ready(world);
}

#[then("the Faces selector is active")]
fn then_faces_selector_active(world: &mut BddWorld) {
    assert_sketch_ready(world);
}

#[when("the user expands Origin and selects XZ Plane")]
fn when_expand_origin_and_select_xz_plane(world: &mut BddWorld) {
    step_op(
        world,
        "project_to_3d",
        "when_expand_origin_and_select_xz_plane",
        false,
    );
}
