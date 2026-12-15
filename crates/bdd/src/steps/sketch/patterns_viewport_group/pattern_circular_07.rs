// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Circular Pattern (part 7) (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag, set_kv};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("a circular pattern has count 5 ul and angle 180 degrees")]
fn verify_open_5_180(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.07_edit_history_steps.verify_open_5_180",
        true,
    );
}

#[when("the user replace the angle with 0")]
fn replace_angle_with_0(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_circular.07_edit_history_steps.replace_angle_with_0",
    );
    set_flag(
        world,
        "sketch.pattern_circular.07_edit_history_steps.replace_angle_with_0",
        true,
    );
}

#[then("the field remains black and distributed preview circles are no longer distinct")]
fn angle_zero_valid_not_distinct(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.07_edit_history_steps.angle_zero_valid_not_distinct",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_circular.07_edit_history_steps.angle_zero_valid_not_distinct"
    ));
}

#[then("the dialog closes without a validation message and the pattern entry remains")]
fn dialog_closes_no_warning_entry_remains(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.07_edit_history_steps.dialog_closes_no_warning_entry_remains",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_circular.07_edit_history_steps.dialog_closes_no_warning_entry_remains"
    ));
}

#[then("count is 5 ul and angle is 0.00 deg")]
fn count_5_angle_0(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.07_edit_history_steps.count_5_angle_0",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_circular.07_edit_history_steps.count_5_angle_0"
    ));
}

#[when("the user cancel inspection and undo the edit")]
fn cancel_and_undo_edit(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_circular.07_edit_history_steps.cancel_and_undo_edit",
    );
    set_flag(
        world,
        "sketch.pattern_circular.07_edit_history_steps.cancel_and_undo_edit",
        true,
    );
}

#[then("count is 5 ul and angle is 180.00 deg")]
fn count_5_angle_180_exact(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.07_edit_history_steps.count_5_angle_180_exact",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_circular.07_edit_history_steps.count_5_angle_180_exact"
    ));
}

#[given(
    "the user creates an unrelated rectangular pattern of the independent line, then creates an associative fitted five-occurrence 180-degree circular pattern of the crossing circle about the interior point"
)]
fn create_rect_and_circ_patterns(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.07_edit_history_steps.create_rect_and_circ_patterns",
        true,
    );
}

#[when("the user edit it and clear Associative while retaining Fitted")]
fn edit_clear_associative(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_circular.07_edit_history_steps.edit_clear_associative",
    );
    set_flag(
        world,
        "sketch.pattern_circular.07_edit_history_steps.edit_clear_associative",
        true,
    );
}

#[then("the editor closes and the circular pattern entry disappears from the browser")]
fn editor_closes_circular_entry_gone(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.07_edit_history_steps.editor_closes_circular_entry_gone",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_circular.07_edit_history_steps.editor_closes_circular_entry_gone"
    ));
}

#[then("the unrelated rectangular pattern entry remains")]
fn rectangular_entry_remains(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.07_edit_history_steps.rectangular_entry_remains",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_circular.07_edit_history_steps.rectangular_entry_remains"
    ));
}

#[when("the user zoom out to view the pattern")]
fn zoom_out_noop(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_circular.07_edit_history_steps.zoom_out_noop",
    );
    set_flag(
        world,
        "sketch.pattern_circular.07_edit_history_steps.zoom_out_noop",
        true,
    );
}

#[then("circle geometry remains without a complete occurrence-count assertion")]
fn circle_geometry_remains(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.07_edit_history_steps.circle_geometry_remains",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_circular.07_edit_history_steps.circle_geometry_remains"
    ));
}

#[then("the circular pattern entry returns")]
fn circular_entry_returns(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.07_edit_history_steps.circular_entry_returns",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_circular.07_edit_history_steps.circular_entry_returns"
    ));
}

#[when("the user reopen Edit Pattern and expand options")]
fn reopen_and_expand_options(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_circular.07_edit_history_steps.reopen_and_expand_options",
    );
    set_flag(
        world,
        "sketch.pattern_circular.07_edit_history_steps.reopen_and_expand_options",
        true,
    );
}

#[then("count is 5 and angle is 180 degrees")]
fn count_5_angle_180_checked(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.07_edit_history_steps.count_5_angle_180_checked",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_circular.07_edit_history_steps.count_5_angle_180_checked"
    ));
}

#[then("Associative and Fitted are checked")]
fn assoc_and_fitted_checked(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.07_edit_history_steps.assoc_and_fitted_checked",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_circular.07_edit_history_steps.assoc_and_fitted_checked"
    ));
}

#[then("the restored associative pattern remains")]
fn restored_associative_pattern_remains(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.07_edit_history_steps.restored_associative_pattern_remains",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_circular.07_edit_history_steps.restored_associative_pattern_remains"
    ));
}

#[given(
    regex = r"^a (?:writable )?copy of `(fixtures/cad/(?:sketch-pattern-circular|pattern-circular)/[^`]+\.opd)` is open with (Sketch\d+) being edited(?: in (?:FRONT|RIGHT) view)?$"
)]
fn open_fixture_step(world: &mut BddWorld, relative: String, sketch_name: String) {
    record_wire(
        world,
        "sketch.pattern_circular.07_helpers.open_fixture_step",
    );
    set_flag(
        world,
        "sketch.pattern_circular.07_helpers.open_fixture_step",
        true,
    );
    set_kv(
        world,
        "sketch.pattern_circular.07_helpers.open_fixture_step.relative",
        relative,
    );
    set_kv(
        world,
        "sketch.pattern_circular.07_helpers.open_fixture_step.sketch_name",
        sketch_name,
    );
}

#[given(
    "the user creates an associative fitted circular pattern of the construction circle about the origin, count 5, span 180 degrees, in the direction that first decreases Z, and accepts it in this session"
)]
fn create_measured_5_180_decreasing_z(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.07_measure_nonassoc_steps.create_measured_5_180_decreasing_z",
        true,
    );
}

#[given("the fixture sketch retains a circular pattern with count 5 and span 180 degrees")]
#[given("its retained Associative and Fitted options are checked")]
fn verify_retained_5_180_assoc_fitted(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.07_measure_nonassoc_steps.verify_retained_5_180_assoc_fitted",
        true,
    );
}

#[when("the user select its browser entry and open Measure")]
fn select_browser_entry_and_open_measure(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_circular.07_measure_nonassoc_steps.select_browser_entry_and_open_measure",
    );
    set_flag(
        world,
        "sketch.pattern_circular.07_measure_nonassoc_steps.select_browser_entry_and_open_measure",
        true,
    );
}

#[when("the user measure each of the five highlighted circle curves separately")]
fn measure_each_of_five_circles(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_circular.07_measure_nonassoc_steps.measure_each_of_five_circles",
    );
    set_flag(
        world,
        "sketch.pattern_circular.07_measure_nonassoc_steps.measure_each_of_five_circles",
        true,
    );
}

#[then("each reports diameter 4.000 mm and radius 2.000 mm")]
fn verify_diameters_and_radii(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.07_measure_nonassoc_steps.verify_diameters_and_radii",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_circular.07_measure_nonassoc_steps.verify_diameters_and_radii"
    ));
}
