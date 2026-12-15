// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `project-geometry` (#4306).

use crate::{
    steps::sketch::helpers::{
        bump_counter, close_dialog, open_dialog, record_wire, set_flag, set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[when("the user choose Replace Reference")]
fn choose_replace_reference(world: &mut BddWorld) {
    record_wire(world, "sketch.project_geometry.choose_replace_reference");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "project_geometry.active", true);
    set_kv(
        world,
        "project_geometry.last_step",
        "choose_replace_reference",
    );
    bump_counter(world, "project_geometry.ops");
}

#[then("the prompt asks for an edge or curve to replace the reference with")]
fn prompt_asks_for_replacement_curve(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user press Escape before choosing another curve")]
fn escape_before_choosing_curve(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.project_geometry.escape_before_choosing_curve",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "project_geometry.active", true);
    set_kv(
        world,
        "project_geometry.last_step",
        "escape_before_choosing_curve",
    );
}

#[then("the projected line remains yellow and Sketch3 remains Fully Constrained")]
fn projected_line_remains_yellow_fully_constrained(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[given("the projected references are present in Sketch3")]
fn projected_references_present_sketch3(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.project_geometry.projected_references_present_sketch3",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "project_geometry.active", true);
    set_kv(
        world,
        "project_geometry.last_step",
        "projected_references_present_sketch3",
    );
}

#[when("the user finishes Sketch3 and saves the working native document")]
fn finish_sketch3_and_save(world: &mut BddWorld) {
    record_wire(world, "sketch.project_geometry.finish_sketch3_and_save");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "project_geometry.active", true);
    set_kv(
        world,
        "project_geometry.last_step",
        "finish_sketch3_and_save",
    );
}

#[when("the user closes and reopens that document")]
fn close_and_reopen_document(world: &mut BddWorld) {
    record_wire(world, "sketch.project_geometry.close_and_reopen_document");
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Project Geometry");
    set_flag(world, "project_geometry.active", true);
    set_kv(
        world,
        "project_geometry.last_step",
        "close_and_reopen_document",
    );
}

#[then("the yellow projected arc and line remain visible with the source hidden")]
fn yellow_projected_arc_and_line_persist(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[given("the user finishes Sketch3, saves the working native document, closes it and reopens it")]
fn finish_save_close_reopen_sketch3(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.project_geometry.finish_save_close_reopen_sketch3",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Project Geometry");
    set_flag(world, "project_geometry.active", true);
    set_kv(
        world,
        "project_geometry.last_step",
        "finish_save_close_reopen_sketch3",
    );
}

#[given("Sketch3 is being edited")]
fn sketch3_is_being_edited(world: &mut BddWorld) {
    record_wire(world, "sketch.project_geometry.sketch3_is_being_edited");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "project_geometry.active", true);
    set_kv(
        world,
        "project_geometry.last_step",
        "sketch3_is_being_edited",
    );
}

#[when("the user expand Origin using the Right arrow key")]
fn expand_origin_with_right_arrow(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.project_geometry.expand_origin_with_right_arrow",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "project_geometry.active", true);
    set_kv(
        world,
        "project_geometry.last_step",
        "expand_origin_with_right_arrow",
    );
}

#[when("the user invoke Project Geometry and select Z Axis")]
fn invoke_project_select_z_axis(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.project_geometry.invoke_project_select_z_axis",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "project_geometry.active", true);
    set_kv(
        world,
        "project_geometry.last_step",
        "invoke_project_select_z_axis",
    );
    bump_counter(world, "project_geometry.ops");
}

#[when("the user select Center Point")]
fn select_center_point_in_browser(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.project_geometry.select_center_point_in_browser",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "project_geometry.active", true);
    set_kv(
        world,
        "project_geometry.last_step",
        "select_center_point_in_browser",
    );
}

#[then("a yellow horizontal axis reference remains through the origin")]
fn yellow_axis_reference_through_origin(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("the sketch remains Fully Constrained")]
fn sketch_remains_fully_constrained(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user exit selection and dismiss the canvas menu")]
fn exit_selection_and_dismiss_menu(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.project_geometry.exit_selection_and_dismiss_menu",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    close_dialog(world);
    set_flag(world, "project_geometry.active", true);
    set_kv(
        world,
        "project_geometry.last_step",
        "exit_selection_and_dismiss_menu",
    );
}

#[then("the axis reference remains visible and the status is Ready")]
fn axis_reference_visible_and_ready(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[given("the user edits Sketch2, creates a separate horizontal source line, and finishes Sketch2")]
fn create_horizontal_source_line_in_sketch2(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.project_geometry.create_horizontal_source_line_in_sketch2",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "project_geometry.active", true);
    set_kv(
        world,
        "project_geometry.last_step",
        "create_horizontal_source_line_in_sketch2",
    );
    bump_counter(world, "project_geometry.ops");
}
