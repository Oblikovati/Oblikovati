// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Circular Pattern (part 8) (#4306).

use super::circular_preview::{self, Look};
use super::circular_tool::{self, Bounded, SIX_ON_FULL, SIX_ON_THIRD, Seed};
use crate::steps::expect;
use crate::steps::sketch::transforms_group::rotate_tool::set_option;
use crate::steps::sketch::{panel_checks, shared_asserts, trace};
use crate::world::BddWorld;
use cucumber::gherkin::Step;
use cucumber::{given, then, when};

/// The scenario reads coordinates with three decimals.
const NEAR_DEGREES: f64 = 0.1;
const NEAR_CM: f64 = 0.0001;

#[then("the displayed global center coordinates in millimeters are")]
fn verify_global_centers_table(world: &mut BddWorld, step: &Step) {
    let table = step.table.as_ref().expect("the table of the centers");
    let rows = shared_asserts::active_sketch_entities(world);
    let circles = rows.iter().filter(|row| row.kind == "circle");
    let centers: Vec<_> = circles.map(shared_asserts::entity_points_cm).collect();
    assert_eq!(centers.len(), table.rows.len() - 1, "circles in the sketch");
    for row in &table.rows[1..] {
        // The sketch is on the YZ plane, thus its axes are Y and Z.
        let wanted = [&row[1], &row[2]].map(|text| text.parse::<f64>().expect("a number") / 10.0);
        let is_there = |at: &Vec<[f64; 2]>| shared_asserts::distance(at[0], wanted) < NEAR_CM;
        assert!(
            centers.iter().any(is_there),
            "centers: expected one at {wanted:?} cm, got {centers:?}"
        );
    }
}

#[then("calculations from those coordinates support four approximately 45-degree intervals")]
fn verify_45_deg_intervals(world: &mut BddWorld) {
    let turns = center_directions(world);
    let steps: Vec<f64> = turns.windows(2).map(|pair| pair[1] - pair[0]).collect();
    let is_step = |step: &f64| (step - 45.0).abs() < NEAR_DEGREES;
    assert!(
        steps.len() == 4 && steps.iter().all(is_step),
        "centers: expected four steps of 45 degrees, got {steps:?} between {turns:?}"
    );
}

/// The directions of the centers of all circles from the origin, in degrees and in order.
fn center_directions(world: &BddWorld) -> Vec<f64> {
    let rows = shared_asserts::active_sketch_entities(world).into_iter();
    let rows = rows.filter(|row| row.kind == "circle");
    let direction = |[x, y]: [f64; 2]| y.atan2(x).to_degrees().rem_euclid(360.0);
    let centers = rows.filter_map(|row| shared_asserts::entity_points_cm(&row).first().copied());
    let mut turns: Vec<f64> = centers.map(direction).collect();
    turns.sort_by(f64::total_cmp);
    turns
}

#[then("the first and last center vectors are opposites about the selected origin")]
fn verify_first_and_last_opposites(world: &mut BddWorld) {
    let turns = center_directions(world);
    let span = turns
        .last()
        .zip(turns.first())
        .map(|(last, first)| last - first);
    assert!(
        span.is_some_and(|span| (span - 180.0).abs() < NEAR_DEGREES),
        "centers: expected the last one opposite to the first one, got {turns:?} degrees"
    );
}

#[then("the circular pattern browser entry and its geometry remain present")]
fn pattern_browser_and_geometry_remain(world: &mut BddWorld) {
    panel_checks::browser_has(world, "Circular Pattern", true);
    expect::sketch_has(world, "circle", 5);
}

#[given(
    "the user opens Circular Pattern, selects the separate ellipse and origin, and sets count 6 and angle 360 degrees"
)]
fn open_select_ellipse_and_origin(world: &mut BddWorld) {
    circular_tool::open_about_origin(world, Seed::Ellipse);
    circular_tool::set_spread(world, SIX_ON_FULL);
}

#[given("a fresh Circular Pattern selects the separate ellipse and origin")]
#[given("count6 and angle360 degrees preview six ellipse positions")]
fn verify_ellipse_preview(world: &mut BddWorld) {
    expect::panel_open(world, &["Circular Pattern"], true);
    panel_checks::number_is(world, "Count", 6.0);
    panel_checks::number_is(world, "Angle", 360.0);
}

#[when("Associative is cleared with Fitted checked")]
fn clear_associative_keep_fitted(world: &mut BddWorld) {
    set_option(world, "Associative", false);
    expect::widget_checked(world, &["Fitted"], true);
}

#[then("the original ellipse and five additional ellipse outlines remain")]
fn six_ellipses_remain(world: &mut BddWorld) {
    trace::has_new(world, "ellipse", 5);
}

#[then("no new circular pattern browser entry is created")]
fn no_new_browser_entry(world: &mut BddWorld) {
    panel_checks::browser_has(world, "Circular Pattern", false);
}

#[given(
    "the user creates two associative circular patterns from the independent line and crossing circle, then creates a separate fitted six-occurrence full-turn ellipse pattern with Associative off and accepts it in this session"
)]
fn setup_scenario_27(world: &mut BddWorld) {
    circular_tool::create_fitted(world, Seed::Line, SIX_ON_FULL);
    circular_tool::open(world);
    circular_tool::pick_seed(world, Seed::Circle);
    circular_tool::pick_interior_point(world);
    circular_tool::accept(world);
    circular_tool::open_about_origin(world, Seed::Ellipse);
    circular_tool::set_spread(world, SIX_ON_FULL);
    set_option(world, "Associative", false);
    circular_tool::accept(world);
}

#[given("the fresh nonassociative ellipse copies were accepted")]
fn verify_nonassoc_ellipses_accepted(world: &mut BddWorld) {
    trace::has_new(world, "ellipse", 5);
}

#[then("the five added outlines and their centers disappear while the seed remains")]
fn five_ellipses_disappear(world: &mut BddWorld) {
    trace::went_away(world);
    expect::sketch_has(world, "ellipse", 1);
}

#[then("those additions return")]
fn five_ellipses_return(world: &mut BddWorld) {
    trace::came_back(world);
}

#[then("the browser still contains only the two pre-existing circular pattern entries")]
fn browser_still_has_two_entries(world: &mut BddWorld) {
    expect::browser_rows(world, &["Circular Pattern1", "Circular Pattern2"], true);
    panel_checks::browser_has(world, "Circular Pattern3", false);
}

#[given(
    "the user creates Circular Pattern1 from the separate line about the origin, then starts Circular Pattern2 from the crossing circle about the separate interior point, selects the rectangle as Boundary and chooses Include Geometry with count 6 and opens its editor"
)]
fn setup_scenario_28(world: &mut BddWorld) {
    circular_tool::start_bounded(
        world,
        Bounded {
            spread: SIX_ON_FULL,
            inclusion: Some("Include Geometry"),
            symmetric: false,
        },
    );
}

#[given("Pattern2 uses count6 and Include Geometry")]
fn verify_pattern2_6_geometry(world: &mut BddWorld) {
    panel_checks::number_is(world, "Count", 6.0);
    expect::radio_chosen(world, "Include Geometry");
}

#[when("span 120 is entered one key at a time")]
fn enter_span_120(world: &mut BddWorld) {
    circular_tool::set_angle(world, "120");
}

#[when("symmetry is enabled")]
fn enable_symmetry(world: &mut BddWorld) {
    set_option(world, "Symmetric", true);
}

#[then("two direction arrows and preview circles on both sides of the seed direction appear")]
fn two_arrows_and_both_sides(world: &mut BddWorld) {
    even_count_is_farther_at(world, 1.0);
}

/// Six copies on 120 degrees have steps of 24 degrees: two of them are on one side of the seed and
/// three are on the side `farther`. The two at 48 degrees are inside the boundary.
fn even_count_is_farther_at(world: &mut BddWorld, farther: f64) {
    let axis = circular_preview::interior_point(world);
    let crossing = [-24.0, 24.0, 72.0].map(|turn| turn * farther);
    circular_preview::looks(world, axis, &crossing, Look::LeftOut);
    circular_preview::looks(world, axis, &[-48.0, 48.0], Look::Copy);
    circular_preview::looks(world, axis, &[-72.0 * farther], Look::Nothing);
}

#[when("Reverse is clicked")]
fn click_reverse(world: &mut BddWorld) {
    set_option(world, "Reverse", true);
}

#[then("the farther even-count occurrence changes sides in the preview")]
fn farther_even_occurrence_changes_sides(world: &mut BddWorld) {
    even_count_is_farther_at(world, -1.0);
}

#[then("span 120,00 deg and the selected symmetry control remain")]
fn span_120_and_symmetry_remain(world: &mut BddWorld) {
    panel_checks::number_is(world, "Angle", 120.0);
    expect::widget_checked(world, &["Symmetric"], true);
}

#[given(
    "the user creates Circular Pattern1 from the separate line about the origin, then starts Circular Pattern2 from the crossing circle about the separate interior point, selects the rectangle as Boundary and chooses Include Geometry, accepts count 6, span 120 degrees and Symmetric, and reopens Pattern2"
)]
fn setup_scenario_29_30(world: &mut BddWorld) {
    circular_tool::create_bounded(
        world,
        Bounded {
            spread: SIX_ON_THIRD,
            inclusion: Some("Include Geometry"),
            symmetric: true,
        },
    );
    circular_tool::edit(world, 2);
}

#[given("reopened Pattern2 retains count6 and symmetric span 120")]
#[given("Pattern2 retains count6 and symmetric span 120")]
fn verify_pattern2_6_sym_120(world: &mut BddWorld) {
    panel_checks::number_is(world, "Count", 6.0);
    panel_checks::number_is(world, "Angle", 120.0);
    expect::widget_checked(world, &["Symmetric"], true);
}
