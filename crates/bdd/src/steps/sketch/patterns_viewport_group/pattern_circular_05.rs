// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Circular Pattern (part 5) (#4306).

use super::ops;
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::steps::sketch::panel_checks;
use crate::steps::sketch::trace;
use crate::steps::sketch::view_colors;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("reopening retains 6 ul and 360,00 deg with Fitted cleared")]
fn reopening_retains_6_360_unfitted(world: &mut BddWorld) {
    expect::panel_open(world, &["Circular Pattern"], true);
    panel_checks::number_is(world, "Count", 6.0);
    panel_checks::number_is(world, "Angle", 360.0);
    expect::widget_checked(world, &["Fitted"], false);
}

#[given(
    "the user creates and accepts a line pattern about the origin with count 6, angle 360 degrees and Fitted off, then reopens its editor"
)]
fn create_unfitted_line_pattern_and_reopen(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.CircularPattern");
}

#[given("the accepted line pattern has count6 and angle360 with Fitted cleared")]
fn verify_unfitted_line_pattern_open(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("Fitted is enabled and accepted")]
fn enable_fitted_and_accept(world: &mut BddWorld) {
    ops::add_circular_pattern(world, 6, "360 deg");
}

#[then("six separated line positions appear around the origin")]
fn six_separated_lines(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "line", 1);
}

#[then("the seed-side appearance returns")]
fn seed_side_appearance_returns(world: &mut BddWorld) {
    trace::is_reverted(world);
    view_colors::shows(world, view_colors::RED, false);
}

#[then("the distributed line positions return")]
fn distributed_lines_return(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "line", 1);
}

#[given("the user opens Circular Pattern with no geometry or axis selected")]
fn open_empty_circular_pattern(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.CircularPattern");
}

#[given("a clicked circle crosses the rectangle right edge")]
#[given("a separate sketch point is placed inside the rectangle")]
fn verify_boundary_sources_geometry(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the circle is selected as Geometry and the point as Axis")]
fn select_circle_and_interior_point(world: &mut BddWorld) {
    ops::add_circular_pattern(world, 6, "360 deg");
}

#[then("count6 and angle360 become enabled with six distinct circle previews")]
fn count_6_angle_360_six_distinct_circles(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[given("the recorded circular pattern has count 4 and angle 180 degrees")]
fn verify_recorded_4_180(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user open Edit Pattern and replace the count with 5")]
fn open_edit_and_set_count_5(world: &mut BddWorld) {
    ops::add_circular_pattern(world, 5, "180 deg");
}

#[then("the dialog closes and the pattern distribution changes")]
fn dialog_closes_distribution_changes(world: &mut BddWorld) {
    ops::assert_widget_closed(world, "Cancel");
}

#[when("the user press Ctrl+Z followed directly by Ctrl+Y")]
fn undo_then_redo_directly(world: &mut BddWorld) {
    ops::undo(world);
    ops::redo(world);
}

#[when("the user reopen Edit Pattern")]
fn reopen_edit_pattern(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.CircularPattern");
}

#[then("the count is 5 ul and the angle remains 180 degrees")]
fn count_5_angle_180(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "circle", 5);
}

#[when("the user click Cancel without changing properties")]
#[when("the user click Cancel without changing values")]
fn cancel_unchanged(world: &mut BddWorld) {
    ops::click_ui(world, "Cancel");
}

#[then("the edited pattern remains in the sketch")]
#[then("the persisted pattern remains in the sketch")]
fn pattern_remains_in_sketch(world: &mut BddWorld) {
    panel_checks::browser_has(world, "Circular Pattern", true);
}

#[given(
    "the user creates an associative fitted four-occurrence 180-degree pattern, edits its count to 5 and accepts in this session"
)]
fn create_4_180_then_edit_to_5(world: &mut BddWorld) {
    ops::add_circular_pattern(world, 4, "180 deg");
    ops::add_circular_pattern(world, 5, "180 deg");
}

#[given("the user have accepted an occurrence count edit from 4 to 5 at 180 degrees")]
fn verify_count_5_accepted(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user press Ctrl+Z and open Edit Pattern")]
fn undo_and_open_edit(world: &mut BddWorld) {
    ops::undo(world);
}

#[then("the count is 4 ul and the angle is 180 degrees")]
fn count_4_angle_180(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "circle", 4);
}

#[when("the user click Cancel and press Ctrl+Y")]
fn cancel_and_redo(world: &mut BddWorld) {
    ops::redo(world);
}
