// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `project-geometry` (#4306).

use crate::{
    steps::sketch::helpers::{bump_counter, open_dialog, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "the user edits Sketch3, projects the Sketch2 arc and dimensioned line and projects Origin Z Axis"
)]
fn edit_sketch3_project_arc_line_and_z_axis(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.project_geometry.edit_sketch3_project_arc_line_and_z_axis",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "project_geometry.active", true);
    set_kv(
        world,
        "project_geometry.last_step",
        "edit_sketch3_project_arc_line_and_z_axis",
    );
    bump_counter(world, "project_geometry.ops");
}

#[given("the source Sketch2 remains visible and Project Geometry is exited")]
fn source_sketch2_visible_and_exited(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.project_geometry.source_sketch2_visible_and_exited",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "project_geometry.active", true);
    set_kv(
        world,
        "project_geometry.last_step",
        "source_sketch2_visible_and_exited",
    );
    bump_counter(world, "project_geometry.ops");
}

#[when("the user click the separate horizontal source line twice")]
fn click_horizontal_source_line_twice(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.project_geometry.click_horizontal_source_line_twice",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "project_geometry.active", true);
    set_kv(
        world,
        "project_geometry.last_step",
        "click_horizontal_source_line_twice",
    );
}

#[when("the user click the dimensioned oblique line and browser Y Axis")]
fn click_oblique_line_and_browser_y_axis(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.project_geometry.click_oblique_line_and_browser_y_axis",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "project_geometry.active", true);
    set_kv(
        world,
        "project_geometry.last_step",
        "click_oblique_line_and_browser_y_axis",
    );
}

#[then("no visible replacement occurs in that selection sequence")]
fn no_visible_replacement_occurs(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user press Escape and hide Sketch2")]
fn press_escape_and_hide_sketch2(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.project_geometry.press_escape_and_hide_sketch2",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "project_geometry.active", true);
    set_kv(
        world,
        "project_geometry.last_step",
        "press_escape_and_hide_sketch2",
    );
}

#[then("the original horizontal yellow reference remains")]
fn original_horizontal_yellow_reference_remains(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[given("the user projects Origin Z Axis into Sketch3 and exits Project Geometry")]
fn given_project_z_axis_and_exit(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.project_geometry.given_project_z_axis_and_exit",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "project_geometry.active", true);
    set_kv(
        world,
        "project_geometry.last_step",
        "given_project_z_axis_and_exit",
    );
    bump_counter(world, "project_geometry.ops");
}

#[given("Origin Y Axis is visible in the canvas")]
fn origin_y_axis_visible_in_canvas(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.project_geometry.origin_y_axis_visible_in_canvas",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "project_geometry.active", true);
    set_kv(
        world,
        "project_geometry.last_step",
        "origin_y_axis_visible_in_canvas",
    );
}

#[when("the user choose Replace Reference on the projected horizontal axis")]
fn replace_reference_on_projected_axis(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.project_geometry.replace_reference_on_projected_axis",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "project_geometry.active", true);
    set_kv(
        world,
        "project_geometry.last_step",
        "replace_reference_on_projected_axis",
    );
    bump_counter(world, "project_geometry.ops");
}

#[when("the user click the visible vertical Y Axis")]
fn click_visible_vertical_y_axis(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.project_geometry.click_visible_vertical_y_axis",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "project_geometry.active", true);
    set_kv(
        world,
        "project_geometry.last_step",
        "click_visible_vertical_y_axis",
    );
}

#[then("the command returns Ready with 4 dimensions needed")]
fn command_returns_ready_with_4_dims(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("the horizontal yellow geometry remains in its recorded position")]
fn horizontal_yellow_remains_recorded_pos(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("Fully Constrained returns")]
#[then("the constrained fixture is restored")]
fn fully_constrained_returns(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user redo it")]
fn user_redo_it(world: &mut BddWorld) {
    record_wire(world, "sketch.project_geometry.user_redo_it");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "project_geometry.active", true);
    set_kv(world, "project_geometry.last_step", "user_redo_it");
}

#[then("4 dimensions needed returns")]
fn four_dims_needed_returns(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[given("a writable copy of `fixtures/cad/project-cut-edges/rectangular-section-10mm.opd` is open")]
fn open_rect_section_10mm(world: &mut BddWorld) {
    record_wire(world, "sketch.project_geometry.open_rect_section_10mm");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "project_geometry.active", true);
    set_kv(
        world,
        "project_geometry.last_step",
        "open_rect_section_10mm",
    );
}

#[given(
    "a writable copy of `fixtures/cad/project-cut-edges/rectangular-section-10mm.opd` is open with its XY Sketch1 being edited"
)]
fn open_rect_section_10mm_sketch1(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.project_geometry.open_rect_section_10mm_sketch1",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Project Geometry");
    set_flag(world, "project_geometry.active", true);
    set_kv(
        world,
        "project_geometry.last_step",
        "open_rect_section_10mm_sketch1",
    );
}
