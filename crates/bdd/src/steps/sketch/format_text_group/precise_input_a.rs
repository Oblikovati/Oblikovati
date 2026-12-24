// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch `precise-input` (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("Point is active in an editable sketch")]
fn point_active(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the reference triad is at the origin")]
fn triad_at_origin(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("I open Precise Input and its reference-mode dropdown")]
#[when("the user open Precise Input and its reference-mode dropdown")]
fn open_reference(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.PreciseInput");
}

#[then("Relative and Absolute are listed")]
fn modes_listed(world: &mut BddWorld) {
    expect::text_shown(world, &["Relative", "Absolute"]);
}

#[when("the user select Absolute")]
fn select_absolute(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}

#[then("its icon is displayed in the toolbar")]
fn icon_shown(_world: &mut BddWorld) {
    expect::not_implemented("its icon is displayed in the toolbar");
}

#[when("the user enter X 5 and Y 6 and press Return")]
fn enter_pair(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}

#[then("a point marker appears and the coordinate fields reset for repeat entry")]
fn marker_and_reset(_world: &mut BddWorld) {
    expect::not_implemented(
        "a point marker appears and the coordinate fields reset for repeat entry",
    );
}

#[when("the user select Relative and enter the same pair and press Return")]
fn relative_pair(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}

#[then("no validation dialog appears and no distinct offset marker is visible")]
fn no_offset_marker(_world: &mut BddWorld) {
    expect::not_implemented(
        "no validation dialog appears and no distinct offset marker is visible",
    );
}

#[then("the origin triad remains at its prior visible position")]
fn triad_stays(_world: &mut BddWorld) {
    expect::not_implemented("the origin triad remains at its prior visible position");
}

#[when("the user restore Absolute and press Escape")]
fn restore_absolute(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then("Point and Precise Input close and Ready reports 35 dimensions needed")]
fn closed_35(world: &mut BddWorld) {
    expect::panel_open(world, &["Point", "Precise Input"], false);
    expect::dimensions_needed(world, 35);
}

#[given("the point marker from the paired input trial remains visible")]
fn marker_from_trial(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user open Measure and select that marker")]
fn measure_marker(world: &mut BddWorld) {
    ops::invoke_command(world, "Inspect.Measure");
}

#[then("it is identified as Selection 1 Point")]
fn identified_point(_world: &mut BddWorld) {
    expect::not_implemented("it is identified as Selection 1 Point");
}

#[then("its global position is X 5.000 Y 0.500 Z -6.000 mm")]
fn position_on_offset_plane(_world: &mut BddWorld) {
    expect::not_implemented("its global position is X 5.000 Y 0.500 Z -6.000 mm");
}

#[then("Measure closes and the marker remains")]
fn measure_closes(_world: &mut BddWorld) {
    expect::not_implemented("Measure closes and the marker remains");
}

#[when("I open Precise Input in X and Y coordinate mode")]
#[when("the user open Precise Input in X and Y coordinate mode")]
fn open_toolbar(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.PreciseInput");
}

#[when("the user focus X, press 5, press Tab, press 6, and press Return")]
fn typed_with_tab(world: &mut BddWorld) {
    ops::tap_key(world, "Tab");
}

#[when("the user press Escape and measure the created point")]
fn escape_and_measure(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then(
    "its global position is X=0.000 mm, Y=5.000 mm, Z=6.000 mm in the specified sketch-plane fixture"
)]
fn position_on_yz(_world: &mut BddWorld) {
    expect::not_implemented(
        "its global position is X=0.000 mm, Y=5.000 mm, Z=6.000 mm in the specified sketch-plane fixture",
    );
}

#[given("X and Y coordinate mode is active with numeric fields")]
fn numeric_fields(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("I focus X, select its value, and enter the single character a")]
#[when("the user focus X, select its value, and enter the single character a")]
fn enter_a(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}

#[then("a is displayed in Red")]
fn a_red(_world: &mut BddWorld) {
    expect::not_implemented("a is displayed in Red");
}
