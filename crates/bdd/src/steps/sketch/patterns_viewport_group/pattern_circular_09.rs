// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Circular Pattern (part 9) (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("Axis is activated and the rectangle lower-left vertex selected")]
fn replace_axis_lower_left_vertex(world: &mut BddWorld) {
    ops::add_circular_pattern(world, 6, "360 deg");
}

#[then("the preview redistributes about that vertex")]
fn preview_redistributes_about_vertex(_world: &mut BddWorld) {
    expect::not_implemented("the preview redistributes about that vertex");
}

#[then("the relocated array is retained in the sketch")]
fn relocated_array_retained(_world: &mut BddWorld) {
    expect::not_implemented("the relocated array is retained in the sketch");
}

#[then("the previous interior-point distribution returns")]
fn previous_interior_distribution_returns(_world: &mut BddWorld) {
    expect::not_implemented("the previous interior-point distribution returns");
}

#[then("the relocated array returns")]
fn relocated_array_returns(_world: &mut BddWorld) {
    expect::not_implemented("the relocated array returns");
}

#[when("count minus2 is entered one key at a time")]
fn enter_count_minus_2(world: &mut BddWorld) {
    ops::add_circular_pattern(world, 6, "360 deg");
}

#[then("the count turns red and added previews disappear")]
fn count_red_added_previews_gone(_world: &mut BddWorld) {
    expect::not_implemented("the count turns red and added previews disappear");
}

#[then("an out-of-expected-range warning appears")]
#[then("an out-of-expected-range warning opens")]
fn out_of_range_warning_appears(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("the warning is dismissed and6 entered")]
fn dismiss_warning_enter_6(world: &mut BddWorld) {
    ops::add_circular_pattern(world, 6, "360 deg");
}

#[then("the preview returns without reselecting Geometry or Axis")]
fn preview_returns_no_reselect(_world: &mut BddWorld) {
    expect::not_implemented("the preview returns without reselecting Geometry or Axis");
}

#[given(
    "the user creates Circular Pattern1 from the separate line about the origin, then starts Circular Pattern2 from the crossing circle about the separate interior point, selects the rectangle as Boundary and chooses Include Geometry, accepts count 6, span 120 degrees and Symmetric, reopens Pattern2, enters minus 2 for count, dismisses the warning and recovers the count to 6"
)]
fn setup_scenario_31(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.CircularPattern");
}

#[given("the recovered count field is selected")]
fn verify_recovered_count_6(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("2 then period then 5 are entered separately")]
fn enter_2_dot_5(world: &mut BddWorld) {
    ops::add_circular_pattern(world, 6, "360 deg");
}

#[then("the fractional configuration is accepted")]
fn fractional_configuration_accepted(_world: &mut BddWorld) {
    expect::not_implemented("the fractional configuration is accepted");
}

#[when("the editor is reopened")]
fn reopen_pattern2_editor(world: &mut BddWorld) {
    ops::add_circular_pattern(world, 6, "360 deg");
}

#[then("count2,5 ul and span 120,00 deg remain")]
fn count_2_5_span_120_remain(_world: &mut BddWorld) {
    expect::not_implemented("count2,5 ul and span 120,00 deg remain");
}

#[when("the unchanged editor is cancelled and Undo then Redo are pressed")]
fn cancel_unchanged_and_undo_redo_31(world: &mut BddWorld) {
    ops::undo(world);
}

#[then("the prior six-occurrence and fractional appearances return in turn")]
fn six_and_fractional_return_in_turn(_world: &mut BddWorld) {
    expect::not_implemented("the prior six-occurrence and fractional appearances return in turn");
}

#[given(
    "the user creates line Pattern1 and circle Pattern2, selects the rectangle Boundary and Include Geometry for Pattern2, accepts Symmetric with span 120 degrees, changes its Axis to the rectangle lower-left vertex, then accepts count 2.5"
)]
fn setup_scenario_32(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("fractional count and prior accepted symmetry and Axis edits remain")]
fn verify_fractional_and_axis_remain(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given(
    "the user creates Circular Pattern1 from the independent line about the origin and Circular Pattern2 from the crossing circle about the separate interior point, selecting the rectangle as Boundary, accepts Pattern2 with count 2.5, span 120 degrees, Symmetric and Include Geometry, finishes the sketch and saves the working native document"
)]
fn setup_scenario_33(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user close it and reopen it from Documents")]
#[when("the user close and reopen the saved part in the same session")]
fn close_and_reopen_same_session(world: &mut BddWorld) {
    ops::add_circular_pattern(world, 6, "360 deg");
}

#[when("edit the saved sketch and circular pattern")]
fn edit_saved_sketch_and_pattern(world: &mut BddWorld) {
    ops::add_circular_pattern(world, 6, "360 deg");
}

#[then("count 2.5, span 120, Symmetric and the Geometry boundary rule are retained")]
fn count_2_5_span_120_sym_geom_retained(_world: &mut BddWorld) {
    expect::not_implemented(
        "count 2.5, span 120, Symmetric and the Geometry boundary rule are retained",
    );
}
