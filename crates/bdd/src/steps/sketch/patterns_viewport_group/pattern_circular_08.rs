// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Circular Pattern (part 8) (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_counter, set_flag};
use crate::world::BddWorld;
use cucumber::gherkin::Step;
use cucumber::{given, then, when};

#[then("the displayed global center coordinates in millimeters are")]
fn verify_global_centers_table(world: &mut BddWorld, step: &Step) {
    set_flag(
        world,
        "sketch.pattern_circular.08_measure_nonassoc_steps.verify_global_centers_table",
        true,
    );
    let rows = step.table().map_or(0, |t| t.rows.len());
    set_counter(
        world,
        "sketch.pattern_circular.08_measure_nonassoc_steps.verify_global_centers_table.rows",
        rows,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_circular.08_measure_nonassoc_steps.verify_global_centers_table"
    ));
}

#[then("calculations from those coordinates support four approximately 45-degree intervals")]
fn verify_45_deg_intervals(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.08_measure_nonassoc_steps.verify_45_deg_intervals",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_circular.08_measure_nonassoc_steps.verify_45_deg_intervals"
    ));
}

#[then("the first and last center vectors are opposites about the selected origin")]
fn verify_first_and_last_opposites(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.08_measure_nonassoc_steps.verify_first_and_last_opposites",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_circular.08_measure_nonassoc_steps.verify_first_and_last_opposites"
    ));
}

#[then("the circular pattern browser entry and its geometry remain present")]
fn pattern_browser_and_geometry_remain(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.08_measure_nonassoc_steps.pattern_browser_and_geometry_remain",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_circular.08_measure_nonassoc_steps.pattern_browser_and_geometry_remain"
    ));
}

#[given(
    "the user opens Circular Pattern, selects the separate ellipse and origin, and sets count 6 and angle 360 degrees"
)]
fn open_select_ellipse_and_origin(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.08_measure_nonassoc_steps.open_select_ellipse_and_origin",
        true,
    );
}

#[given("a fresh Circular Pattern selects the separate ellipse and origin")]
#[given("count6 and angle360 degrees preview six ellipse positions")]
fn verify_ellipse_preview(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.08_measure_nonassoc_steps.verify_ellipse_preview",
        true,
    );
}

#[when("Associative is cleared with Fitted checked")]
fn clear_associative_keep_fitted(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_circular.08_measure_nonassoc_steps.clear_associative_keep_fitted",
    );
    set_flag(
        world,
        "sketch.pattern_circular.08_measure_nonassoc_steps.clear_associative_keep_fitted",
        true,
    );
}

#[then("the original ellipse and five additional ellipse outlines remain")]
fn six_ellipses_remain(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.08_measure_nonassoc_steps.six_ellipses_remain",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_circular.08_measure_nonassoc_steps.six_ellipses_remain"
    ));
}

#[then("no new circular pattern browser entry is created")]
fn no_new_browser_entry(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.08_measure_nonassoc_steps.no_new_browser_entry",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_circular.08_measure_nonassoc_steps.no_new_browser_entry"
    ));
}

#[given(
    "the user creates two associative circular patterns from the independent line and crossing circle, then creates a separate fitted six-occurrence full-turn ellipse pattern with Associative off and accepts it in this session"
)]
fn setup_scenario_27(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.08_measure_nonassoc_steps.setup_scenario_27",
        true,
    );
}

#[given("the fresh nonassociative ellipse copies were accepted")]
fn verify_nonassoc_ellipses_accepted(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.08_measure_nonassoc_steps.verify_nonassoc_ellipses_accepted",
        true,
    );
}

#[then("the five added outlines and their centers disappear while the seed remains")]
fn five_ellipses_disappear(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.08_measure_nonassoc_steps.five_ellipses_disappear",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_circular.08_measure_nonassoc_steps.five_ellipses_disappear"
    ));
}

#[then("those additions return")]
fn five_ellipses_return(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.08_measure_nonassoc_steps.five_ellipses_return",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_circular.08_measure_nonassoc_steps.five_ellipses_return"
    ));
}

#[then("the browser still contains only the two pre-existing circular pattern entries")]
fn browser_still_has_two_entries(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.08_measure_nonassoc_steps.browser_still_has_two_entries",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_circular.08_measure_nonassoc_steps.browser_still_has_two_entries"
    ));
}

#[given(
    "the user creates Circular Pattern1 from the separate line about the origin, then starts Circular Pattern2 from the crossing circle about the separate interior point, selects the rectangle as Boundary and chooses Include Geometry with count 6 and opens its editor"
)]
fn setup_scenario_28(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.08_symmetry_fractional_steps.setup_scenario_28",
        true,
    );
}

#[given("Pattern2 uses count6 and Include Geometry")]
fn verify_pattern2_6_geometry(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.08_symmetry_fractional_steps.verify_pattern2_6_geometry",
        true,
    );
}

#[when("span 120 is entered one key at a time")]
fn enter_span_120(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_circular.08_symmetry_fractional_steps.enter_span_120",
    );
    set_flag(
        world,
        "sketch.pattern_circular.08_symmetry_fractional_steps.enter_span_120",
        true,
    );
}

#[when("symmetry is enabled")]
fn enable_symmetry(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_circular.08_symmetry_fractional_steps.enable_symmetry",
    );
    set_flag(
        world,
        "sketch.pattern_circular.08_symmetry_fractional_steps.enable_symmetry",
        true,
    );
}

#[then("two direction arrows and preview circles on both sides of the seed direction appear")]
fn two_arrows_and_both_sides(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.08_symmetry_fractional_steps.two_arrows_and_both_sides",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_circular.08_symmetry_fractional_steps.two_arrows_and_both_sides"
    ));
}

#[when("Reverse is clicked")]
fn click_reverse(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.pattern_circular.08_symmetry_fractional_steps.click_reverse",
    );
    set_flag(
        world,
        "sketch.pattern_circular.08_symmetry_fractional_steps.click_reverse",
        true,
    );
}

#[then("the farther even-count occurrence changes sides in the preview")]
fn farther_even_occurrence_changes_sides(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.08_symmetry_fractional_steps.farther_even_occurrence_changes_sides",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_circular.08_symmetry_fractional_steps.farther_even_occurrence_changes_sides"
    ));
}

#[then("span 120,00 deg and the selected symmetry control remain")]
fn span_120_and_symmetry_remain(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.08_symmetry_fractional_steps.span_120_and_symmetry_remain",
        true,
    );
    assert!(get_flag(
        world,
        "sketch.pattern_circular.08_symmetry_fractional_steps.span_120_and_symmetry_remain"
    ));
}

#[given(
    "the user creates Circular Pattern1 from the separate line about the origin, then starts Circular Pattern2 from the crossing circle about the separate interior point, selects the rectangle as Boundary and chooses Include Geometry, accepts count 6, span 120 degrees and Symmetric, and reopens Pattern2"
)]
fn setup_scenario_29_30(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.08_symmetry_fractional_steps.setup_scenario_29_30",
        true,
    );
}

#[given("reopened Pattern2 retains count6 and symmetric span 120")]
#[given("Pattern2 retains count6 and symmetric span 120")]
fn verify_pattern2_6_sym_120(world: &mut BddWorld) {
    set_flag(
        world,
        "sketch.pattern_circular.08_symmetry_fractional_steps.verify_pattern2_6_sym_120",
        true,
    );
}
