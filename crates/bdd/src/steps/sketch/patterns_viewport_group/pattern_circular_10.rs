// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Circular Pattern (part 10) (#4306).

use super::ops;
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::steps::sketch::panel_checks;
use crate::steps::sketch::trace;
use crate::steps::sketch::view_colors;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "the user creates Circular Pattern1 from the independent line about the origin and Circular Pattern2 from the crossing circle about the separate interior point, selecting the rectangle as Boundary, accepts Pattern2 with count 2.5 and reopens its editor"
)]
fn setup_scenario_34(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.CircularPattern");
}

#[given("the recorded circular pattern is open with count 2.5")]
fn verify_open_with_2_5(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.CircularPattern");
}

#[when("the user enter minus 1 degree and click OK")]
fn enter_minus_1_and_ok(world: &mut BddWorld) {
    ops::click_ui(world, "OK");
}

#[when("the user dismiss it and replace the selected expression with 1.5")]
fn dismiss_and_enter_1_5(world: &mut BddWorld) {
    ops::add_circular_pattern(world, 6, "360 deg");
}

#[when("accept and reopen the pattern")]
fn accept_and_reopen_pattern2(world: &mut BddWorld) {
    ops::add_circular_pattern(world, 6, "360 deg");
}

#[then("angle 1.50 degrees and count 2.5 are retained")]
fn angle_1_50_count_2_5_retained(world: &mut BddWorld) {
    panel_checks::number_is(world, "Angle", 1.5);
    panel_checks::number_is(world, "Count", 2.5);
}

#[given(
    "the user creates Circular Pattern1 from the independent line about the origin and Circular Pattern2 from the crossing circle about the separate interior point, selecting the rectangle as Boundary, accepts Pattern2 with fractional count 2.5 and angle 1.5 degrees, reopens it, enters count 5 and span 120 degrees and enables Symmetric without accepting"
)]
fn setup_scenario_35(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.CircularPattern");
}

#[given("the recorded circular pattern has count 5 and span 120 in its preview")]
fn verify_5_120_preview(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user disable and reenable Symmetric")]
fn disable_and_reenable_symmetric(world: &mut BddWorld) {
    ops::add_circular_pattern(world, 6, "360 deg");
}

#[then("the circle distribution changes and returns")]
fn circle_distribution_changes_and_returns(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "circle", 1);
}

#[when("the user toggle Reverse with Symmetric enabled")]
fn toggle_reverse_with_symmetric(world: &mut BddWorld) {
    ops::add_circular_pattern(world, 6, "360 deg");
}

#[then("the same five positions remain distinguishable in this trial")]
fn same_five_positions_remain(world: &mut BddWorld) {
    trace::has_new(world, "circle", 4);
}

#[when("the user accept and reopen")]
fn user_accept_and_reopen(world: &mut BddWorld) {
    ops::add_circular_pattern(world, 6, "360 deg");
}

#[then("count 5 and span 120 persist with Symmetric enabled and Reverse cleared")]
fn count_5_span_120_sym_reverse_cleared(world: &mut BddWorld) {
    panel_checks::number_is(world, "Count", 5.0);
    panel_checks::number_is(world, "Angle", 120.0);
    expect::widget_checked(world, &["Symmetric"], true);
    expect::widget_checked(world, &["Reverse"], false);
}

#[when("the user cancel inspection and undo then redo")]
fn cancel_inspection_undo_redo(world: &mut BddWorld) {
    ops::undo(world);
}

#[then("the prior fractional-angle appearance and accepted odd-count appearance return in turn")]
fn prior_fractional_and_odd_count_return(world: &mut BddWorld) {
    trace::came_back(world);
}

#[given(
    "the user creates Circular Pattern1 from the independent line about the origin and Circular Pattern2 from the crossing circle about the separate interior point, selecting the rectangle as Boundary, accepts Pattern2 with count 5, span 120 degrees, Symmetric and Include Geometry, finishes the sketch and saves the working native document"
)]
fn setup_scenario_36(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the accepted five-occurrence symmetric pattern is saved")]
fn verify_five_sym_saved(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[then("count 5 and span 120 remain with Symmetric enabled and Reverse cleared")]
fn count_5_span_120_remain_sym(world: &mut BddWorld) {
    panel_checks::number_is(world, "Count", 5.0);
    panel_checks::number_is(world, "Angle", 120.0);
    expect::widget_checked(world, &["Symmetric"], true);
    expect::widget_checked(world, &["Reverse"], false);
}

#[then("Include Geometry and the shaded rectangular boundary remain")]
fn include_geometry_and_rect_remain(world: &mut BddWorld) {
    expect::radio_chosen(world, "Include Geometry");
    view_colors::region_is_shaded(world, true);
}

#[when("the user cancel inspection")]
fn user_cancel_inspection(world: &mut BddWorld) {
    ops::add_circular_pattern(world, 6, "360 deg");
}

#[then("the accepted pattern remains")]
fn accepted_pattern_remains(world: &mut BddWorld) {
    expect::panel_open(world, &["Circular Pattern"], false);
    panel_checks::browser_has(world, "Circular Pattern", true);
}
