// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `coincident` (coincident_fixtures) Cucumber steps (#4306).

use super::common;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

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
    common::ensure_active_sketch(world);
}

#[given("the two oblique segments have separate unconstrained endpoints")]
fn verify_oblique_separate(world: &mut BddWorld) {
    common::seed_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[given("the two oblique line endpoints share a Coincident relation")]
fn verify_oblique_joined(world: &mut BddWorld) {
    common::seed_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[when("the user invoke Fix and select each point")]
fn fix_both_points(world: &mut BddWorld) {
    common::apply_constraint(world, "coincident", 2);
}

#[then("lock glyphs appear beside both points")]
fn lock_glyphs_appear(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, true);
}

#[when("the user exit Fix and invoke Coincident")]
fn exit_fix_and_invoke_coincident(world: &mut BddWorld) {
    common::apply_constraint(world, "coincident", 2);
}

#[when("the user select the first point followed by the second")]
fn select_both_fixed_points(world: &mut BddWorld) {
    common::apply_constraint(world, "coincident", 2);
}

#[then("both points remain separate")]
fn both_points_remain_separate(_world: &mut BddWorld) {
    expect::not_implemented("both points remain separate");
}

#[when("the user click Cancel in the feedback window")]
fn cancel_feedback_window(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[then("Coincident returns to its first-selection prompt")]
fn coincident_returns_to_first_prompt(_world: &mut BddWorld) {
    expect::not_implemented("Coincident returns to its first-selection prompt");
}

#[then("Ready returns and the separate points remain")]
fn ready_returns_with_separate_points(_world: &mut BddWorld) {
    expect::not_implemented("Ready returns and the separate points remain");
}

#[given("the user applies Fix to the circle")]
fn apply_fix_to_circle(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given("the circle is fixed and its center is a separate selectable point")]
fn verify_fixed_circle(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given("one free sketch point is away from that center")]
fn verify_free_point_away_from_center(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user invoke Coincident and select the free point")]
fn invoke_coincident_select_free_point(world: &mut BddWorld) {
    common::apply_constraint(world, "coincident", 2);
}

#[when("the user select the fixed circle center")]
fn select_fixed_circle_center(world: &mut BddWorld) {
    common::apply_constraint(world, "coincident", 2);
}

#[then("the free point moves onto the center")]
#[then("the free point returns to the fixed circle center")]
fn free_point_at_circle_center(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the first-selection prompt remains in the recorded state")]
fn first_selection_or_ready(_world: &mut BddWorld) {
    expect::not_implemented("the first-selection prompt remains in the recorded state");
}

#[then("the free point returns to its earlier position")]
fn free_point_returns_to_earlier_position(_world: &mut BddWorld) {
    expect::not_implemented("the free point returns to its earlier position");
}

#[given("the joined line endpoints and visible constraints")]
fn joined_lines(world: &mut BddWorld) {
    common::seed_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[when("I right-click the joint")]
#[when("the user right-click the joint")]
fn right_click_joint(world: &mut BddWorld) {
    common::apply_constraint(world, "coincident", 2);
}

#[then("a Point context menu opens with Repeat Coincident and general point commands")]
fn point_menu(_world: &mut BddWorld) {
    expect::not_implemented(
        "a Point context menu opens with Repeat Coincident and general point commands",
    );
}

#[then("marking-menu Delete is disabled")]
fn delete_is_disabled(_world: &mut BddWorld) {
    expect::not_implemented("marking-menu Delete is disabled");
}

#[when("I select the joint point and right-click it again")]
#[when("the user select the joint point and right-click it again")]
fn select_and_open(world: &mut BddWorld) {
    common::apply_constraint(world, "coincident", 2);
}

#[then("the point context menu appears without an identified constraint-removal command")]
#[then("the point context menu appears without an identified relation-removal command")]
fn no_constraint_removal(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the menu closes and both joined segments remain")]
fn geometry_remains(_world: &mut BddWorld) {
    expect::not_implemented("the menu closes and both joined segments remain");
}
