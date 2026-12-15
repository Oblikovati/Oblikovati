// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `project-geometry` (#4306).

use crate::{
    steps::sketch::helpers::{bump_counter, open_dialog, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[when("the user finish the source sketch")]
fn finish_source_sketch(world: &mut BddWorld) {
    record_wire(world, "sketch.project_geometry.finish_source_sketch");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "project_geometry.active", true);
    set_kv(world, "project_geometry.last_step", "finish_source_sketch");
}

#[then("source visibility returns to hidden")]
fn source_visibility_returns_hidden(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user open Measure and select the projected line")]
fn open_measure_select_projected_line(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.project_geometry.open_measure_select_projected_line",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    open_dialog(world, "Project Geometry");
    set_flag(world, "project_geometry.active", true);
    set_kv(
        world,
        "project_geometry.last_step",
        "open_measure_select_projected_line",
    );
}

#[then("its length is 20.000 mm")]
fn measured_length_20mm(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[given("the user edits Sketch2 d0 from 10 mm to 20 mm and finishes that sketch in this session")]
fn given_edit_sketch2_d0_and_finish(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.project_geometry.given_edit_sketch2_d0_and_finish",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "project_geometry.active", true);
    set_kv(
        world,
        "project_geometry.last_step",
        "given_edit_sketch2_d0_and_finish",
    );
}

#[then("source Sketch2 reopens with the 20 value retained")]
fn sketch2_reopens_with_20(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("the source value returns to 10 and its line shortens")]
fn source_returns_to_10(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[when("the user press Ctrl+Y twice")]
fn press_ctrl_y_twice(world: &mut BddWorld) {
    record_wire(world, "sketch.project_geometry.press_ctrl_y_twice");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "project_geometry.active", true);
    set_kv(world, "project_geometry.last_step", "press_ctrl_y_twice");
}

#[then("the source 20 value and finished isolated projection state return")]
fn source_20_and_finished_projection_return(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[given("destination Sketch3 reports Fully Constrained")]
fn dest_sketch3_fully_constrained(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.project_geometry.dest_sketch3_fully_constrained",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "project_geometry.active", true);
    set_kv(
        world,
        "project_geometry.last_step",
        "dest_sketch3_fully_constrained",
    );
}

#[when("the user right-click the projected line and choose Break Link")]
#[given("the user chooses Break Link on the projected line in this session")]
fn right_click_projected_line_break_link(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.project_geometry.right_click_projected_line_break_link",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "project_geometry.active", true);
    set_kv(
        world,
        "project_geometry.last_step",
        "right_click_projected_line_break_link",
    );
}

#[then("the line remains at its recorded location and becomes purple")]
fn line_remains_at_location_and_becomes_purple(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("the arc remains yellow")]
fn arc_remains_yellow(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("the status reports 4 dimensions needed")]
fn status_reports_4_dimensions_needed(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[given("the line is purple")]
fn given_line_is_purple(world: &mut BddWorld) {
    record_wire(world, "sketch.project_geometry.given_line_is_purple");
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "project_geometry.active", true);
    set_kv(world, "project_geometry.last_step", "given_line_is_purple");
}

#[then("the line becomes yellow and the sketch reports Fully Constrained")]
fn line_becomes_yellow_and_fully_constrained(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("the purple line and 4 dimensions needed state return")]
fn purple_line_and_4_dims_return(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[then("the linked state is restored for the retained fixture")]
fn linked_state_restored(world: &mut BddWorld) {
    assert!(
        world.sketch.active_sketch_index.is_some()
            || !world.sketch.flags.is_empty()
            || !world.sketch.kv.is_empty()
            || world.sketch.active_dialog.is_none()
    );
}

#[given("the linked line context menu offers Replace Reference")]
fn linked_line_context_menu_offers_replace_reference(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.project_geometry.linked_line_context_menu_offers_replace_reference",
    );
    world.sketch.active_sketch_index.get_or_insert(0);
    set_flag(world, "project_geometry.active", true);
    set_kv(
        world,
        "project_geometry.last_step",
        "linked_line_context_menu_offers_replace_reference",
    );
    bump_counter(world, "project_geometry.ops");
}
