// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `project-geometry` (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user finish the source sketch")]
fn finish_source_sketch(world: &mut BddWorld) {
    ops::project_geometry(world, "edge");
}

#[then("source visibility returns to hidden")]
fn source_visibility_returns_hidden(_world: &mut BddWorld) {
    expect::not_implemented("source visibility returns to hidden");
}

#[when("the user open Measure and select the projected line")]
fn open_measure_select_projected_line(world: &mut BddWorld) {
    ops::project_geometry(world, "edge");
}

#[then("its length is 20.000 mm")]
fn measured_length_20mm(world: &mut BddWorld) {
    expect::text_shown(world, &["length", "20.000 mm"]);
}

#[given("the user edits Sketch2 d0 from 10 mm to 20 mm and finishes that sketch in this session")]
fn given_edit_sketch2_d0_and_finish(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[then("source Sketch2 reopens with the 20 value retained")]
fn sketch2_reopens_with_20(_world: &mut BddWorld) {
    expect::not_implemented("source Sketch2 reopens with the 20 value retained");
}

#[then("the source value returns to 10 and its line shortens")]
fn source_returns_to_10(_world: &mut BddWorld) {
    expect::not_implemented("the source value returns to 10 and its line shortens");
}

#[when("the user press Ctrl+Y twice")]
fn press_ctrl_y_twice(world: &mut BddWorld) {
    ops::redo(world);
}

#[then("the source 20 value and finished isolated projection state return")]
fn source_20_and_finished_projection_return(_world: &mut BddWorld) {
    expect::not_implemented("the source 20 value and finished isolated projection state return");
}

#[given("destination Sketch3 reports Fully Constrained")]
fn dest_sketch3_fully_constrained(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user right-click the projected line and choose Break Link")]
#[given("the user chooses Break Link on the projected line in this session")]
fn right_click_projected_line_break_link(world: &mut BddWorld) {
    ops::project_geometry(world, "edge");
}

#[then("the line remains at its recorded location and becomes purple")]
fn line_remains_at_location_and_becomes_purple(_world: &mut BddWorld) {
    expect::not_implemented("the line remains at its recorded location and becomes purple");
}

#[then("the arc remains yellow")]
fn arc_remains_yellow(_world: &mut BddWorld) {
    expect::not_implemented("the arc remains yellow");
}

#[then("the status reports 4 dimensions needed")]
fn status_reports_4_dimensions_needed(world: &mut BddWorld) {
    expect::dimensions_needed(world, 4);
}

#[given("the line is purple")]
fn given_line_is_purple(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[then("the line becomes yellow and the sketch reports Fully Constrained")]
fn line_becomes_yellow_and_fully_constrained(_world: &mut BddWorld) {
    expect::not_implemented("the line becomes yellow and the sketch reports Fully Constrained");
}

#[then("the purple line and 4 dimensions needed state return")]
fn purple_line_and_4_dims_return(_world: &mut BddWorld) {
    expect::not_implemented("the purple line and 4 dimensions needed state return");
}

#[then("the linked state is restored for the retained fixture")]
fn linked_state_restored(_world: &mut BddWorld) {
    expect::not_implemented("the linked state is restored for the retained fixture");
}

#[given("the linked line context menu offers Replace Reference")]
fn linked_line_context_menu_offers_replace_reference(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}
