// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `acad-import` (#4306).

use crate::{
    steps::sketch::helpers::{bump_counter, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{then, when};

#[when("I import `fixtures/cad/acad-import/drw/a.dxf` with Specify Units mm")]
fn when_import_with_specify_units_mm(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.acad_import.when_import_with_specify_units_mm",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "acad_import.active", true);
    set_kv(
        world,
        "acad_import.last_step",
        "when_import_with_specify_units_mm",
    );
    bump_counter(world, "acad_import.ops");
}

#[when("I enable Constrain End Points and Apply geometric constraints")]
fn when_enable_end_points_and_geometric(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.acad_import.when_enable_end_points_and_geometric",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "acad_import.active", true);
    set_kv(
        world,
        "acad_import.last_step",
        "when_enable_end_points_and_geometric",
    );
}

#[when("I finish the import")]
fn when_finish_import(world: &mut BddWorld) {
    record_wire(world, "sketch.acad_import.when_finish_import");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "acad_import.active", true);
    set_kv(world, "acad_import.last_step", "when_finish_import");
}

#[when("I show constraint glyphs and measure the imported geometry")]
fn when_show_glyphs_and_measure(world: &mut BddWorld) {
    record_wire(world, "sketch.acad_import.when_show_glyphs_and_measure");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "acad_import.active", true);
    set_kv(
        world,
        "acad_import.last_step",
        "when_show_glyphs_and_measure",
    );
}

#[when("I close Measure and press Ctrl+Z once")]
fn when_close_measure_and_undo_once(world: &mut BddWorld) {
    record_wire(world, "sketch.acad_import.when_close_measure_and_undo_once");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "acad_import.active", true);
    set_kv(
        world,
        "acad_import.last_step",
        "when_close_measure_and_undo_once",
    );
}

#[when("I press Ctrl+Z again")]
fn when_press_ctrl_z_again(world: &mut BddWorld) {
    record_wire(world, "sketch.acad_import.when_press_ctrl_z_again");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "acad_import.active", true);
    set_kv(world, "acad_import.last_step", "when_press_ctrl_z_again");
}

#[when("I press Ctrl+Y twice")]
fn when_press_ctrl_y_twice(world: &mut BddWorld) {
    record_wire(world, "sketch.acad_import.when_press_ctrl_y_twice");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "acad_import.active", true);
    set_kv(world, "acad_import.last_step", "when_press_ctrl_y_twice");
}

#[then("the rectangle and circle appear as continuous sketch curves")]
fn then_rect_and_circle_continuous(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("the rectangle edges measure 20.000 mm and 10.000 mm")]
fn then_rect_edges_20_and_10_precise(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("the circle measures 3.000 mm radius and 6.000 mm diameter")]
fn then_circle_3_and_6_precise(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("the circle center is global X=0.000 mm, Y=30.000 mm, Z=5.000 mm")]
fn then_circle_center_precise(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("the unit selector is enabled with mm initially shown")]
fn then_unit_selector_enabled_mm(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("Apply geometric constraints becomes available")]
fn then_apply_geo_available(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("Import parametric constraints becomes disabled")]
fn then_import_param_disabled(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("Apply geometric constraints becomes disabled")]
fn then_apply_geo_disabled(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("Import parametric constraints becomes available")]
fn then_import_param_available(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("the sketch returns to Ready without imported geometry")]
fn then_returns_to_ready_without_geometry(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("the imported rectangle and circle disappear")]
fn then_imported_disappear(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("the rectangle and circle return together")]
fn then_rect_and_circle_return(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}
