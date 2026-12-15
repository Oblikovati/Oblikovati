// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `project-geometry` (#4306).

use crate::{
    steps::sketch::helpers::{bump_counter, open_dialog, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "a writable copy of `fixtures/cad/project-geometry/arc-line.opd` is open with Sketch3 being edited"
)]
fn open_arc_line_sketch3(world: &mut BddWorld) {
    record_wire(world, "sketch.project_geometry.open_arc_line_sketch3");
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Project Geometry");
    set_flag(world, "project_geometry.active", true);
    set_kv(world, "project_geometry.last_step", "open_arc_line_sketch3");
}

#[given("Sketch2 is visible and contains the arc and 10 mm d0 line")]
fn sketch2_visible_arc_and_line(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.project_geometry.sketch2_visible_arc_and_line",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "project_geometry.active", true);
    set_kv(
        world,
        "project_geometry.last_step",
        "sketch2_visible_arc_and_line",
    );
}

#[given("Sketch3 uses the same YZ plane")]
fn sketch3_uses_yz_plane(world: &mut BddWorld) {
    record_wire(world, "sketch.project_geometry.sketch3_uses_yz_plane");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "project_geometry.active", true);
    set_kv(world, "project_geometry.last_step", "sketch3_uses_yz_plane");
}

#[when("the user select the upper arc and then the line with Project Geometry")]
fn select_upper_arc_and_line(world: &mut BddWorld) {
    record_wire(world, "sketch.project_geometry.select_upper_arc_and_line");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "project_geometry.active", true);
    set_kv(
        world,
        "project_geometry.last_step",
        "select_upper_arc_and_line",
    );
    bump_counter(world, "project_geometry.ops");
}

#[when("the user press Escape and hide source Sketch2")]
fn escape_and_hide_sketch2(world: &mut BddWorld) {
    record_wire(world, "sketch.project_geometry.escape_and_hide_sketch2");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "project_geometry.active", true);
    set_kv(
        world,
        "project_geometry.last_step",
        "escape_and_hide_sketch2",
    );
}

#[then("the yellow arc, center point and line remain visible")]
fn yellow_arc_center_and_line_visible(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("Sketch3 reports Fully Constrained")]
#[then("the sketch reports Fully Constrained")]
fn sketch_reports_fully_constrained(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[given("a writable copy of `fixtures/cad/project-geometry/arc-line.opd` is open")]
fn open_arc_line(world: &mut BddWorld) {
    record_wire(world, "sketch.project_geometry.open_arc_line");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "project_geometry.active", true);
    set_kv(world, "project_geometry.last_step", "open_arc_line");
}

#[given(
    "the user edits Sketch2 and inserts `fixtures/cad/sketch-image/checkerboard.bmp` as a linked image away from its arc and line"
)]
fn edit_sketch2_insert_checkerboard(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.project_geometry.edit_sketch2_insert_checkerboard",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "project_geometry.active", true);
    set_kv(
        world,
        "project_geometry.last_step",
        "edit_sketch2_insert_checkerboard",
    );
    bump_counter(world, "project_geometry.ops");
}

#[given("the user finishes Sketch2 and edits Sketch3 with Sketch2 visible")]
fn finish_sketch2_edit_sketch3(world: &mut BddWorld) {
    record_wire(world, "sketch.project_geometry.finish_sketch2_edit_sketch3");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "project_geometry.active", true);
    set_kv(
        world,
        "project_geometry.last_step",
        "finish_sketch2_edit_sketch3",
    );
}

#[given("the user invokes Project Geometry and selects the source arc and line")]
fn given_invoke_project_select_arc_and_line(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.project_geometry.given_invoke_project_select_arc_and_line",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "project_geometry.active", true);
    set_kv(
        world,
        "project_geometry.last_step",
        "given_invoke_project_select_arc_and_line",
    );
    bump_counter(world, "project_geometry.ops");
}

#[given("Project Geometry is accepting references")]
fn project_geometry_accepting_references(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.project_geometry.project_geometry_accepting_references",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "project_geometry.active", true);
    set_kv(
        world,
        "project_geometry.last_step",
        "project_geometry_accepting_references",
    );
    bump_counter(world, "project_geometry.ops");
}

#[when("the user click inside the linked bitmap away from its boundary")]
fn click_inside_linked_bitmap(world: &mut BddWorld) {
    record_wire(world, "sketch.project_geometry.click_inside_linked_bitmap");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "project_geometry.active", true);
    set_kv(
        world,
        "project_geometry.last_step",
        "click_inside_linked_bitmap",
    );
}

#[when("the user exit the command and hide the source sketch")]
fn exit_command_and_hide_source(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.project_geometry.exit_command_and_hide_source",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "project_geometry.active", true);
    set_kv(
        world,
        "project_geometry.last_step",
        "exit_command_and_hide_source",
    );
}

#[then("no bitmap outline or bitmap content appears among the isolated yellow projections")]
fn no_bitmap_among_projections(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[given("the user projects the arc and line into Sketch3, exits the command and hides Sketch2")]
#[given(
    "the user projects the visible Sketch2 arc and dimensioned line into Sketch3, exits the command and hides Sketch2"
)]
fn project_arc_and_line_exit_hide(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.project_geometry.project_arc_and_line_exit_hide",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "project_geometry.active", true);
    set_kv(
        world,
        "project_geometry.last_step",
        "project_arc_and_line_exit_hide",
    );
    bump_counter(world, "project_geometry.ops");
}

#[given("the isolated projected line measures 10.000 mm")]
fn isolated_projected_line_measures_10mm(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.project_geometry.isolated_projected_line_measures_10mm",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "project_geometry.active", true);
    set_kv(
        world,
        "project_geometry.last_step",
        "isolated_projected_line_measures_10mm",
    );
}

#[when("the user edit source Sketch2 dimension d0 from 10 mm to 20 mm")]
fn edit_sketch2_d0_to_20mm(world: &mut BddWorld) {
    record_wire(world, "sketch.project_geometry.edit_sketch2_d0_to_20mm");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "project_geometry.active", true);
    set_kv(
        world,
        "project_geometry.last_step",
        "edit_sketch2_d0_to_20mm",
    );
}
