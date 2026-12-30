// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `coincident` (coincident_fixtures) Cucumber steps (#4306).

use super::{coincident_points, common};
use crate::steps::expect;
use crate::steps::sketch::dimensions_group::round_tool;
use crate::steps::sketch::pick::{self, Target};
use crate::steps::sketch::shared_asserts::{active_sketch_entities, distance, entity_points_cm};
use crate::steps::sketch::{assertions, relation_checks, trace, widget_state};
use crate::wait::wait_for;
use crate::world::BddWorld;
use cucumber::{given, then, when};
use std::time::Duration;

const SOLVE_TIME: Duration = Duration::from_millis(3000);

/// Shared endpoint of two joined lines in centimeters, or the end of the first line.
pub(super) fn joint_point_cm(world: &BddWorld) -> [f64; 2] {
    let lines: Vec<Vec<[f64; 2]>> = active_sketch_entities(world)
        .iter()
        .filter(|e| e.kind == "line")
        .map(entity_points_cm)
        .filter(|pts| pts.len() >= 2)
        .collect();
    for (i, a) in lines.iter().enumerate() {
        for b in lines.iter().skip(i + 1) {
            for &pa in [a.first(), a.last()].into_iter().flatten() {
                for &pb in [b.first(), b.last()].into_iter().flatten() {
                    if (pa[0] - pb[0]).hypot(pa[1] - pb[1]) < 1e-3 {
                        return pa;
                    }
                }
            }
        }
    }
    lines
        .first()
        .and_then(|pts| pts.last().copied())
        .unwrap_or([0.0, 0.0])
}

/// Interior midpoint of the `index`-th line (or last line if out of range) in centimeters.
pub(super) fn line_midpoint_cm(world: &BddWorld, index: usize) -> [f64; 2] {
    let lines: Vec<Vec<[f64; 2]>> = active_sketch_entities(world)
        .iter()
        .filter(|e| e.kind == "line")
        .map(entity_points_cm)
        .filter(|pts| pts.len() >= 2)
        .collect();
    let pts = lines
        .get(index)
        .or_else(|| lines.last())
        .expect("expected at least one line in active sketch");
    let a = pts[0];
    let b = pts[pts.len() - 1];
    [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5]
}

fn free_point_cm(world: &BddWorld) -> [f64; 2] {
    active_sketch_entities(world)
        .iter()
        .filter(|e| e.kind == "point")
        .filter_map(|e| entity_points_cm(e).first().copied())
        // The first point of each sketch is its origin.
        .find(|at| *at != [0.0; 2])
        .expect("expected a standalone point in active sketch")
}

fn circle_center_cm(world: &BddWorld) -> [f64; 2] {
    let rows = active_sketch_entities(world);
    let circle = rows.iter().find(|row| row.kind == "circle");
    let center = circle.and_then(|row| entity_points_cm(row).first().copied());
    center.unwrap_or_else(|| panic!("sketch: expected a circle, got {rows:?}"))
}

/// The first two points of the sketch that are not its origin, in centimeters.
pub(super) fn separate_points_cm(world: &BddWorld) -> [[f64; 2]; 2] {
    let rows = active_sketch_entities(world);
    let points = rows.iter().filter(|row| row.kind == "point");
    let places = points.filter_map(|row| entity_points_cm(row).first().copied());
    let places: Vec<_> = places.filter(|at| *at != [0.0; 2]).take(2).collect();
    let found = <[[f64; 2]; 2]>::try_from(places);
    found.unwrap_or_else(|places| panic!("sketch: expected two free points, got {places:?} (cm)"))
}

fn click_both_points(world: &mut BddWorld) {
    for at in separate_points_cm(world) {
        pick::click(world, Target::At(at));
    }
}

#[given(
    regex = r"^`fixtures/cad/coincident/(overlap|overlap-related|points|oblique-separate|oblique-joined|circle-point)\.opd` is open with Sketch1 being edited$"
)]
fn open_named_coincident_fixture(world: &mut BddWorld, fixture_name: String) {
    common::open_sketch_fixture(
        world,
        &format!("fixtures/cad/coincident/{}.opd", fixture_name),
    );
}

#[given("two separate free points appear in an upper-left and lower-right arrangement")]
#[given("the two separated points are not yet constrained")]
fn verify_two_free_points(world: &mut BddWorld) {
    pick::look_at_sketch(world);
    let [upper, lower] = coincident_points::corner_points_cm(world);
    assert!(
        upper[0] < lower[0] && upper[1] > lower[1],
        "points: expected one at the upper left of the other, got {upper:?} and {lower:?} (cm)"
    );
    relation_checks::relation_count(world, "coincident", 0);
}

#[given("the two oblique segments have separate unconstrained endpoints")]
fn verify_oblique_separate(world: &mut BddWorld) {
    pick::look_at_sketch(world);
    relation_checks::has_gap(world);
    relation_checks::relation_count(world, "coincident", 0);
}

#[given("the two oblique line endpoints share a Coincident relation")]
fn verify_oblique_joined(world: &mut BddWorld) {
    pick::look_at_sketch(world);
    relation_checks::ends_overlap(world);
    relation_checks::relation_count(world, "coincident", 1);
    // The scenario starts with the mark of the joint in the view.
    common::tap_key_step(world, "F8");
    relation_checks::joint_is_there(world, true);
}

#[when("the user invoke Fix and select each point")]
fn fix_both_points(world: &mut BddWorld) {
    pick::look_at_sketch(world);
    common::invoke_tool(world, "Sketch.Fix");
    click_both_points(world);
}

#[then("lock glyphs appear beside both points")]
fn lock_glyphs_appear(world: &mut BddWorld) {
    widget_state::label_count(world, "Fix constraint", 2);
    assertions::assert_sketch_constraint_kind(world, "fix", 2);
}

#[when("the user exit Fix and invoke Coincident")]
fn exit_fix_and_invoke_coincident(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
    common::invoke_tool(world, "Sketch.Coincident");
}

#[when("the user select the first point followed by the second")]
fn select_both_fixed_points(world: &mut BddWorld) {
    click_both_points(world);
}

#[then("both points remain separate")]
fn both_points_remain_separate(world: &mut BddWorld) {
    let [first, second] = separate_points_cm(world);
    assert!(
        distance(first, second) > 1.0e-3,
        "points: expected two places, got {first:?} and {second:?} (cm)"
    );
}

#[when("the user click Cancel in the feedback window")]
fn cancel_feedback_window(world: &mut BddWorld) {
    common::click_ui(world, "Cancel");
}

#[then("Coincident returns to its first-selection prompt")]
fn coincident_returns_to_first_prompt(world: &mut BddWorld) {
    expect::text_absent(world, &["Create Constraint"]);
    expect::status(world, &["Select sketch entities to constrain"]);
}

#[then("Ready returns and the separate points remain")]
fn ready_returns_with_separate_points(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    both_points_remain_separate(world);
}

#[given("the user applies Fix to the circle")]
fn apply_fix_to_circle(world: &mut BddWorld) {
    pick::look_at_sketch(world);
    common::invoke_tool(world, "Sketch.Fix");
    pick::click(world, Target::CirclePerimeter);
    round_tool::leave(world);
}

#[given("the circle is fixed and its center is a separate selectable point")]
fn verify_fixed_circle(world: &mut BddWorld) {
    relation_checks::relation_count(world, "fix", 1);
    assertions::assert_sketch_kind(world, "circle", 1);
}

#[given("one free sketch point is away from that center")]
fn verify_free_point_away_from_center(world: &mut BddWorld) {
    let apart = distance(free_point_cm(world), circle_center_cm(world));
    assert!(
        apart > 0.1,
        "free point: expected away from the circle center, got {apart} cm"
    );
}

#[when("the user invoke Coincident and select the free point")]
fn invoke_coincident_select_free_point(world: &mut BddWorld) {
    pick::look_at_sketch(world);
    let pt = free_point_cm(world);
    common::invoke_tool(world, "Sketch.Coincident");
    pick::click(world, Target::At(pt));
}

#[when("the user select the fixed circle center")]
fn select_fixed_circle_center(world: &mut BddWorld) {
    pick::click(world, Target::CircleCenter);
}

#[then("the free point moves onto the center")]
#[then("the free point returns to the fixed circle center")]
fn free_point_at_circle_center(world: &mut BddWorld) {
    let gap = || distance(free_point_cm(world), circle_center_cm(world));
    let joined = wait_for(SOLVE_TIME, || (gap() < 1.0e-6).then_some(()));
    assert!(
        joined.is_some(),
        "free point: expected on the circle center, got {} cm away",
        gap()
    );
    relation_checks::relation_count(world, "fix", 1);
}

#[then("the first-selection prompt remains in the recorded state")]
fn first_selection_or_ready(world: &mut BddWorld) {
    expect::status(world, &["Select sketch entities to constrain"]);
}

#[then("the free point returns to its earlier position")]
fn free_point_returns_to_earlier_position(world: &mut BddWorld) {
    trace::is_reverted(world);
    verify_free_point_away_from_center(world);
}

#[given("the joined line endpoints and visible constraints")]
fn joined_lines(world: &mut BddWorld) {
    common::set_all_glyphs(world, true);
}

#[when("I right-click the joint")]
#[when("the user right-click the joint")]
fn right_click_joint(world: &mut BddWorld) {
    pick::look_at_sketch(world);
    let at = joint_point_cm(world);
    pick::right_click(world, Target::At(at));
}

#[then("a Point context menu opens with Repeat Coincident and general point commands")]
fn point_menu(world: &mut BddWorld) {
    expect::text_shown(world, &["Repeat Coincident"]);
}

#[then("marking-menu Delete is disabled")]
fn delete_is_disabled(world: &mut BddWorld) {
    expect::menu_open(world, true);
    expect::widget_enabled(world, &["Delete"], false);
}

#[when("I select the joint point and right-click it again")]
#[when("the user select the joint point and right-click it again")]
fn select_and_open(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
    let at = joint_point_cm(world);
    pick::click(world, Target::At(at));
    pick::right_click(world, Target::At(at));
}

#[then("the point context menu appears without an identified constraint-removal command")]
#[then("the point context menu appears without an identified relation-removal command")]
fn no_constraint_removal(world: &mut BddWorld) {
    expect::menu_open(world, true);
    expect::text_absent(world, &["Delete Coincident Constraint"]);
}

#[then("the menu closes and both joined segments remain")]
fn geometry_remains(world: &mut BddWorld) {
    expect::menu_open(world, false);
    expect::sketch_has(world, "line", 2);
    relation_checks::ends_overlap(world);
    relation_checks::relation_count(world, "coincident", 1);
}
