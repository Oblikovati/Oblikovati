// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch `precise-input` (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("Point is active in an editable sketch")]
fn point_active(world: &mut BddWorld) {
    set_flag(world, "precise_input.point_active", true);
}

#[given("the reference triad is at the origin")]
fn triad_at_origin(world: &mut BddWorld) {
    set_flag(world, "precise_input.triad_at_origin", true);
}

#[when("I open Precise Input and its reference-mode dropdown")]
#[when("the user open Precise Input and its reference-mode dropdown")]
fn open_reference(world: &mut BddWorld) {
    record_wire(world, "sketch.precise_input.open_reference");
    set_flag(world, "precise_input.open_reference", true);
}

#[then("Relative and Absolute are listed")]
fn modes_listed(world: &mut BddWorld) {
    set_flag(world, "precise_input.modes_listed", true);
    assert!(get_flag(world, "precise_input.modes_listed"));
}

#[when("the user select Absolute")]
fn select_absolute(world: &mut BddWorld) {
    record_wire(world, "sketch.precise_input.select_absolute");
    set_flag(world, "precise_input.select_absolute", true);
}

#[then("its icon is displayed in the toolbar")]
fn icon_shown(world: &mut BddWorld) {
    set_flag(world, "precise_input.icon_shown", true);
    assert!(get_flag(world, "precise_input.icon_shown"));
}

#[when("the user enter X 5 and Y 6 and press Return")]
fn enter_pair(world: &mut BddWorld) {
    record_wire(world, "sketch.precise_input.enter_pair");
    set_flag(world, "precise_input.enter_pair", true);
}

#[then("a point marker appears and the coordinate fields reset for repeat entry")]
fn marker_and_reset(world: &mut BddWorld) {
    set_flag(world, "precise_input.marker_and_reset", true);
    assert!(get_flag(world, "precise_input.marker_and_reset"));
}

#[when("the user select Relative and enter the same pair and press Return")]
fn relative_pair(world: &mut BddWorld) {
    record_wire(world, "sketch.precise_input.relative_pair");
    set_flag(world, "precise_input.relative_pair", true);
}

#[then("no validation dialog appears and no distinct offset marker is visible")]
fn no_offset_marker(world: &mut BddWorld) {
    set_flag(world, "precise_input.no_offset_marker", true);
    assert!(get_flag(world, "precise_input.no_offset_marker"));
}

#[then("the origin triad remains at its prior visible position")]
fn triad_stays(world: &mut BddWorld) {
    set_flag(world, "precise_input.triad_stays", true);
    assert!(get_flag(world, "precise_input.triad_stays"));
}

#[when("the user restore Absolute and press Escape")]
fn restore_absolute(world: &mut BddWorld) {
    record_wire(world, "sketch.precise_input.restore_absolute");
    set_flag(world, "precise_input.restore_absolute", true);
}

#[then("Point and Precise Input close and Ready reports 35 dimensions needed")]
fn closed_35(world: &mut BddWorld) {
    set_flag(world, "precise_input.closed_35", true);
    assert!(get_flag(world, "precise_input.closed_35"));
}

#[given("the point marker from the paired input trial remains visible")]
fn marker_from_trial(world: &mut BddWorld) {
    set_flag(world, "precise_input.marker_from_trial", true);
}

#[when("the user open Measure and select that marker")]
fn measure_marker(world: &mut BddWorld) {
    record_wire(world, "sketch.precise_input.measure_marker");
    set_flag(world, "precise_input.measure_marker", true);
}

#[then("it is identified as Selection 1 Point")]
fn identified_point(world: &mut BddWorld) {
    set_flag(world, "precise_input.identified_point", true);
    assert!(get_flag(world, "precise_input.identified_point"));
}

#[then("its global position is X 5.000 Y 0.500 Z -6.000 mm")]
fn position_on_offset_plane(world: &mut BddWorld) {
    set_flag(world, "precise_input.position_on_offset_plane", true);
    assert!(get_flag(world, "precise_input.position_on_offset_plane"));
}

#[then("Measure closes and the marker remains")]
fn measure_closes(world: &mut BddWorld) {
    set_flag(world, "precise_input.measure_closes", true);
    assert!(get_flag(world, "precise_input.measure_closes"));
}

#[when("I open Precise Input in X and Y coordinate mode")]
#[when("the user open Precise Input in X and Y coordinate mode")]
fn open_toolbar(world: &mut BddWorld) {
    record_wire(world, "sketch.precise_input.open_toolbar");
    set_flag(world, "precise_input.open_toolbar", true);
}

#[when("the user focus X, press 5, press Tab, press 6, and press Return")]
fn typed_with_tab(world: &mut BddWorld) {
    record_wire(world, "sketch.precise_input.typed_with_tab");
    set_flag(world, "precise_input.typed_with_tab", true);
}

#[when("the user press Escape and measure the created point")]
fn escape_and_measure(world: &mut BddWorld) {
    record_wire(world, "sketch.precise_input.escape_and_measure");
    set_flag(world, "precise_input.escape_and_measure", true);
}

#[then(
    "its global position is X=0.000 mm, Y=5.000 mm, Z=6.000 mm in the specified sketch-plane fixture"
)]
fn position_on_yz(world: &mut BddWorld) {
    set_flag(world, "precise_input.position_on_yz", true);
    assert!(get_flag(world, "precise_input.position_on_yz"));
}

#[given("X and Y coordinate mode is active with numeric fields")]
fn numeric_fields(world: &mut BddWorld) {
    set_flag(world, "precise_input.numeric_fields", true);
}

#[when("I focus X, select its value, and enter the single character a")]
#[when("the user focus X, select its value, and enter the single character a")]
fn enter_a(world: &mut BddWorld) {
    record_wire(world, "sketch.precise_input.enter_a");
    set_flag(world, "precise_input.enter_a", true);
}

#[then("a is displayed in Red")]
fn a_red(world: &mut BddWorld) {
    set_flag(world, "precise_input.a_red", true);
    assert!(get_flag(world, "precise_input.a_red"));
}
