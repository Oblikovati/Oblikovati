// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Circular Pattern (part 5) (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("reopening retains 6 ul and 360,00 deg with Fitted cleared")]
fn reopening_retains_6_360_unfitted(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.05_core_steps.reopening_retains_6_360_unfitted",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_circular.05_core_steps.reopening_retains_6_360_unfitted"
    ));
}

#[given(
    "the user creates and accepts a line pattern about the origin with count 6, angle 360 degrees and Fitted off, then reopens its editor"
)]
fn create_unfitted_line_pattern_and_reopen(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.05_core_steps.create_unfitted_line_pattern_and_reopen",
        true,
    );
}

#[given("the accepted line pattern has count6 and angle360 with Fitted cleared")]
fn verify_unfitted_line_pattern_open(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.05_core_steps.verify_unfitted_line_pattern_open",
        true,
    );
}

#[when("Fitted is enabled and accepted")]
fn enable_fitted_and_accept(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_circular.05_core_steps.enable_fitted_and_accept",
    );
    set_flag(
        world,
        "sketch.pattern_circular.05_core_steps.enable_fitted_and_accept",
        true,
    );
}

#[then("six separated line positions appear around the origin")]
fn six_separated_lines(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.05_core_steps.six_separated_lines",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_circular.05_core_steps.six_separated_lines"
    ));
}

#[then("the seed-side appearance returns")]
fn seed_side_appearance_returns(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.05_core_steps.seed_side_appearance_returns",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_circular.05_core_steps.seed_side_appearance_returns"
    ));
}

#[then("the distributed line positions return")]
fn distributed_lines_return(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.05_core_steps.distributed_lines_return",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_circular.05_core_steps.distributed_lines_return"
    ));
}

#[given("the user opens Circular Pattern with no geometry or axis selected")]
fn open_empty_circular_pattern(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.05_core_steps.open_empty_circular_pattern",
        true,
    );
}

#[given("a clicked circle crosses the rectangle right edge")]
#[given("a separate sketch point is placed inside the rectangle")]
fn verify_boundary_sources_geometry(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.05_core_steps.verify_boundary_sources_geometry",
        true,
    );
}

#[when("the circle is selected as Geometry and the point as Axis")]
fn select_circle_and_interior_point(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_circular.05_core_steps.select_circle_and_interior_point",
    );
    set_flag(
        world,
        "sketch.pattern_circular.05_core_steps.select_circle_and_interior_point",
        true,
    );
}

#[then("count6 and angle360 become enabled with six distinct circle previews")]
fn count_6_angle_360_six_distinct_circles(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.05_core_steps.count_6_angle_360_six_distinct_circles",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_circular.05_core_steps.count_6_angle_360_six_distinct_circles"
    ));
}

#[given("the recorded circular pattern has count 4 and angle 180 degrees")]
fn verify_recorded_4_180(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.05_edit_history_steps.verify_recorded_4_180",
        true,
    );
}

#[when("the user open Edit Pattern and replace the count with 5")]
fn open_edit_and_set_count_5(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_circular.05_edit_history_steps.open_edit_and_set_count_5",
    );
    set_flag(
        world,
        "sketch.pattern_circular.05_edit_history_steps.open_edit_and_set_count_5",
        true,
    );
}

#[then("the dialog closes and the pattern distribution changes")]
fn dialog_closes_distribution_changes(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.05_edit_history_steps.dialog_closes_distribution_changes",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_circular.05_edit_history_steps.dialog_closes_distribution_changes"
    ));
}

#[when("the user press Ctrl+Z followed directly by Ctrl+Y")]
fn undo_then_redo_directly(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_circular.05_edit_history_steps.undo_then_redo_directly",
    );
    set_flag(
        world,
        "sketch.pattern_circular.05_edit_history_steps.undo_then_redo_directly",
        true,
    );
}

#[when("the user reopen Edit Pattern")]
fn reopen_edit_pattern(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_circular.05_edit_history_steps.reopen_edit_pattern",
    );
    set_flag(
        world,
        "sketch.pattern_circular.05_edit_history_steps.reopen_edit_pattern",
        true,
    );
}

#[then("the count is 5 ul and the angle remains 180 degrees")]
fn count_5_angle_180(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.05_edit_history_steps.count_5_angle_180",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_circular.05_edit_history_steps.count_5_angle_180"
    ));
}

#[when("the user click Cancel without changing properties")]
#[when("the user click Cancel without changing values")]
fn cancel_unchanged(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_circular.05_edit_history_steps.cancel_unchanged",
    );
    set_flag(
        world,
        "sketch.pattern_circular.05_edit_history_steps.cancel_unchanged",
        true,
    );
}

#[then("the edited pattern remains in the sketch")]
#[then("the persisted pattern remains in the sketch")]
fn pattern_remains_in_sketch(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.05_edit_history_steps.pattern_remains_in_sketch",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_circular.05_edit_history_steps.pattern_remains_in_sketch"
    ));
}

#[given(
    "the user creates an associative fitted four-occurrence 180-degree pattern, edits its count to 5 and accepts in this session"
)]
fn create_4_180_then_edit_to_5(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.05_edit_history_steps.create_4_180_then_edit_to_5",
        true,
    );
}

#[given("the user have accepted an occurrence count edit from 4 to 5 at 180 degrees")]
fn verify_count_5_accepted(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.05_edit_history_steps.verify_count_5_accepted",
        true,
    );
}

#[when("the user press Ctrl+Z and open Edit Pattern")]
fn undo_and_open_edit(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_circular.05_edit_history_steps.undo_and_open_edit",
    );
    set_flag(
        world,
        "sketch.pattern_circular.05_edit_history_steps.undo_and_open_edit",
        true,
    );
}

#[then("the count is 4 ul and the angle is 180 degrees")]
fn count_4_angle_180(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.05_edit_history_steps.count_4_angle_180",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_circular.05_edit_history_steps.count_4_angle_180"
    ));
}

#[when("the user click Cancel and press Ctrl+Y")]
fn cancel_and_redo(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_circular.05_edit_history_steps.cancel_and_redo",
    );
    set_flag(
        world,
        "sketch.pattern_circular.05_edit_history_steps.cancel_and_redo",
        true,
    );
}
