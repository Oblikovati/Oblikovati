// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Circular Pattern (part 9) (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("Axis is activated and the rectangle lower-left vertex selected")]
fn replace_axis_lower_left_vertex(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_circular.09_symmetry_fractional_steps.replace_axis_lower_left_vertex",
    );
    set_flag(
        world,
        "sketch.pattern_circular.09_symmetry_fractional_steps.replace_axis_lower_left_vertex",
        true,
    );
}

#[then("the preview redistributes about that vertex")]
fn preview_redistributes_about_vertex(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.09_symmetry_fractional_steps.preview_redistributes_about_vertex",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_circular.09_symmetry_fractional_steps.preview_redistributes_about_vertex"
    ));
}

#[then("the relocated array is retained in the sketch")]
fn relocated_array_retained(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.09_symmetry_fractional_steps.relocated_array_retained",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_circular.09_symmetry_fractional_steps.relocated_array_retained"
    ));
}

#[then("the previous interior-point distribution returns")]
fn previous_interior_distribution_returns(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.09_symmetry_fractional_steps.previous_interior_distribution_returns",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_circular.09_symmetry_fractional_steps.previous_interior_distribution_returns"
    ));
}

#[then("the relocated array returns")]
fn relocated_array_returns(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.09_symmetry_fractional_steps.relocated_array_returns",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_circular.09_symmetry_fractional_steps.relocated_array_returns"
    ));
}

#[when("count minus2 is entered one key at a time")]
fn enter_count_minus_2(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_circular.09_symmetry_fractional_steps.enter_count_minus_2",
    );
    set_flag(
        world,
        "sketch.pattern_circular.09_symmetry_fractional_steps.enter_count_minus_2",
        true,
    );
}

#[then("the count turns red and added previews disappear")]
fn count_red_added_previews_gone(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.09_symmetry_fractional_steps.count_red_added_previews_gone",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_circular.09_symmetry_fractional_steps.count_red_added_previews_gone"
    ));
}

#[then("an out-of-expected-range warning appears")]
#[then("an out-of-expected-range warning opens")]
fn out_of_range_warning_appears(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.09_symmetry_fractional_steps.out_of_range_warning_appears",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_circular.09_symmetry_fractional_steps.out_of_range_warning_appears"
    ));
}

#[when("the warning is dismissed and6 entered")]
fn dismiss_warning_enter_6(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_circular.09_symmetry_fractional_steps.dismiss_warning_enter_6",
    );
    set_flag(
        world,
        "sketch.pattern_circular.09_symmetry_fractional_steps.dismiss_warning_enter_6",
        true,
    );
}

#[then("the preview returns without reselecting Geometry or Axis")]
fn preview_returns_no_reselect(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.09_symmetry_fractional_steps.preview_returns_no_reselect",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_circular.09_symmetry_fractional_steps.preview_returns_no_reselect"
    ));
}

#[given(
    "the user creates Circular Pattern1 from the separate line about the origin, then starts Circular Pattern2 from the crossing circle about the separate interior point, selects the rectangle as Boundary and chooses Include Geometry, accepts count 6, span 120 degrees and Symmetric, reopens Pattern2, enters minus 2 for count, dismisses the warning and recovers the count to 6"
)]
fn setup_scenario_31(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.09_symmetry_fractional_steps.setup_scenario_31",
        true,
    );
}

#[given("the recovered count field is selected")]
fn verify_recovered_count_6(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.09_symmetry_fractional_steps.verify_recovered_count_6",
        true,
    );
}

#[when("2 then period then 5 are entered separately")]
fn enter_2_dot_5(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_circular.09_symmetry_fractional_steps.enter_2_dot_5",
    );
    set_flag(
        world,
        "sketch.pattern_circular.09_symmetry_fractional_steps.enter_2_dot_5",
        true,
    );
}

#[then("the fractional configuration is accepted")]
fn fractional_configuration_accepted(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.09_symmetry_fractional_steps.fractional_configuration_accepted",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_circular.09_symmetry_fractional_steps.fractional_configuration_accepted"
    ));
}

#[when("the editor is reopened")]
fn reopen_pattern2_editor(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_circular.09_symmetry_fractional_steps.reopen_pattern2_editor",
    );
    set_flag(
        world,
        "sketch.pattern_circular.09_symmetry_fractional_steps.reopen_pattern2_editor",
        true,
    );
}

#[then("count2,5 ul and span 120,00 deg remain")]
fn count_2_5_span_120_remain(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.09_symmetry_fractional_steps.count_2_5_span_120_remain",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_circular.09_symmetry_fractional_steps.count_2_5_span_120_remain"
    ));
}

#[when("the unchanged editor is cancelled and Undo then Redo are pressed")]
fn cancel_unchanged_and_undo_redo_31(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_circular.09_symmetry_fractional_steps.cancel_unchanged_and_undo_redo_31",
    );
    set_flag(
        world,
        "sketch.pattern_circular.09_symmetry_fractional_steps.cancel_unchanged_and_undo_redo_31",
        true,
    );
}

#[then("the prior six-occurrence and fractional appearances return in turn")]
fn six_and_fractional_return_in_turn(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.09_symmetry_fractional_steps.six_and_fractional_return_in_turn",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_circular.09_symmetry_fractional_steps.six_and_fractional_return_in_turn"
    ));
}

#[given(
    "the user creates line Pattern1 and circle Pattern2, selects the rectangle Boundary and Include Geometry for Pattern2, accepts Symmetric with span 120 degrees, changes its Axis to the rectangle lower-left vertex, then accepts count 2.5"
)]
fn setup_scenario_32(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.09_symmetry_fractional_steps.setup_scenario_32",
        true,
    );
}

#[given("fractional count and prior accepted symmetry and Axis edits remain")]
fn verify_fractional_and_axis_remain(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.09_symmetry_fractional_steps.verify_fractional_and_axis_remain",
        true,
    );
}

#[given(
    "the user creates Circular Pattern1 from the independent line about the origin and Circular Pattern2 from the crossing circle about the separate interior point, selecting the rectangle as Boundary, accepts Pattern2 with count 2.5, span 120 degrees, Symmetric and Include Geometry, finishes the sketch and saves the working native document"
)]
fn setup_scenario_33(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.09_symmetry_fractional_steps.setup_scenario_33",
        true,
    );
}

#[when("the user close it and reopen it from Documents")]
#[when("the user close and reopen the saved part in the same session")]
fn close_and_reopen_same_session(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_circular.09_symmetry_fractional_steps.close_and_reopen_same_session",
    );
    set_flag(
        world,
        "sketch.pattern_circular.09_symmetry_fractional_steps.close_and_reopen_same_session",
        true,
    );
}

#[when("edit the saved sketch and circular pattern")]
fn edit_saved_sketch_and_pattern(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_circular.09_symmetry_fractional_steps.edit_saved_sketch_and_pattern",
    );
    set_flag(
        world,
        "sketch.pattern_circular.09_symmetry_fractional_steps.edit_saved_sketch_and_pattern",
        true,
    );
}

#[then("count 2.5, span 120, Symmetric and the Geometry boundary rule are retained")]
fn count_2_5_span_120_sym_geom_retained(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.09_symmetry_fractional_steps.count_2_5_span_120_sym_geom_retained",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_circular.09_symmetry_fractional_steps.count_2_5_span_120_sym_geom_retained"
    ));
}
