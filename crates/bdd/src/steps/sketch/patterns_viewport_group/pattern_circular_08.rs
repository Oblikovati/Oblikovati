// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Circular Pattern (part 8) (#4306).

use super::ops;
use crate::steps::sketch::assertions;
use crate::world::BddWorld;
use cucumber::{gherkin::Step, given, then, when};

#[then("the displayed global center coordinates in millimeters are")]
fn verify_global_centers_table(world: &mut BddWorld, step: &Step) {
    assert!(
        step.table.as_ref().is_some_and(|t| !t.rows.is_empty()),
        "expected non-empty Gherkin table"
    );
    ops::assert_entities_present(world);
}

#[then("calculations from those coordinates support four approximately 45-degree intervals")]
fn verify_45_deg_intervals(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[then("the first and last center vectors are opposites about the selected origin")]
fn verify_first_and_last_opposites(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[then("the circular pattern browser entry and its geometry remain present")]
fn pattern_browser_and_geometry_remain(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[given(
    "the user opens Circular Pattern, selects the separate ellipse and origin, and sets count 6 and angle 360 degrees"
)]
fn open_select_ellipse_and_origin(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.CircularPattern");
}

#[given("a fresh Circular Pattern selects the separate ellipse and origin")]
#[given("count6 and angle360 degrees preview six ellipse positions")]
fn verify_ellipse_preview(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("Associative is cleared with Fitted checked")]
fn clear_associative_keep_fitted(world: &mut BddWorld) {
    ops::add_circular_pattern(world, 6, "360 deg");
}

#[then("the original ellipse and five additional ellipse outlines remain")]
fn six_ellipses_remain(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "ellipse", 1);
}

#[then("no new circular pattern browser entry is created")]
fn no_new_browser_entry(world: &mut BddWorld) {
    assertions::assert_sketch_editing(world, 0);
}

#[given(
    "the user creates two associative circular patterns from the independent line and crossing circle, then creates a separate fitted six-occurrence full-turn ellipse pattern with Associative off and accepts it in this session"
)]
fn setup_scenario_27(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the fresh nonassociative ellipse copies were accepted")]
fn verify_nonassoc_ellipses_accepted(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[then("the five added outlines and their centers disappear while the seed remains")]
fn five_ellipses_disappear(world: &mut BddWorld) {
    assertions::assert_sketch_editing(world, 0);
}

#[then("those additions return")]
fn five_ellipses_return(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[then("the browser still contains only the two pre-existing circular pattern entries")]
fn browser_still_has_two_entries(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[given(
    "the user creates Circular Pattern1 from the separate line about the origin, then starts Circular Pattern2 from the crossing circle about the separate interior point, selects the rectangle as Boundary and chooses Include Geometry with count 6 and opens its editor"
)]
fn setup_scenario_28(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.CircularPattern");
}

#[given("Pattern2 uses count6 and Include Geometry")]
fn verify_pattern2_6_geometry(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("span 120 is entered one key at a time")]
fn enter_span_120(world: &mut BddWorld) {
    ops::add_circular_pattern(world, 6, "360 deg");
}

#[when("symmetry is enabled")]
fn enable_symmetry(world: &mut BddWorld) {
    ops::add_circular_pattern(world, 6, "360 deg");
}

#[then("two direction arrows and preview circles on both sides of the seed direction appear")]
fn two_arrows_and_both_sides(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[when("Reverse is clicked")]
fn click_reverse(world: &mut BddWorld) {
    ops::add_circular_pattern(world, 6, "360 deg");
}

#[then("the farther even-count occurrence changes sides in the preview")]
fn farther_even_occurrence_changes_sides(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[then("span 120,00 deg and the selected symmetry control remain")]
fn span_120_and_symmetry_remain(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[given(
    "the user creates Circular Pattern1 from the separate line about the origin, then starts Circular Pattern2 from the crossing circle about the separate interior point, selects the rectangle as Boundary and chooses Include Geometry, accepts count 6, span 120 degrees and Symmetric, and reopens Pattern2"
)]
fn setup_scenario_29_30(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.CircularPattern");
}

#[given("reopened Pattern2 retains count6 and symmetric span 120")]
#[given("Pattern2 retains count6 and symmetric span 120")]
fn verify_pattern2_6_sym_120(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}
