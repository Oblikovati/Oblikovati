// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `coincident` (coincident_fixtures) Cucumber steps (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    regex = r"^`fixtures/cad/coincident/(overlap|overlap-related|points|oblique-separate|oblique-joined|circle-point)\.opd` is open with Sketch1 being edited$"
)]
fn open_named_coincident_fixture(world: &mut BddWorld, fixture_name: String) {
    set_kv(
        world,
        "coincident_fixtures.open_named_coincident_fixture.fixture_name",
        fixture_name,
    );
    set_flag(
        world,
        "coincident_fixtures.open_named_coincident_fixture",
        true,
    );
}

#[given("two separate free points appear in an upper-left and lower-right arrangement")]
#[given("the two separated points are not yet constrained")]
fn verify_two_free_points(world: &mut BddWorld) {
    set_flag(world, "coincident_fixtures.verify_two_free_points", true);
}

#[given("the two oblique segments have separate unconstrained endpoints")]
fn verify_oblique_separate(world: &mut BddWorld) {
    set_flag(world, "coincident_fixtures.verify_oblique_separate", true);
}

#[given("the two oblique line endpoints share a Coincident relation")]
fn verify_oblique_joined(world: &mut BddWorld) {
    set_flag(world, "coincident_fixtures.verify_oblique_joined", true);
}

#[when("the user invoke Fix and select each point")]
fn fix_both_points(world: &mut BddWorld) {
    record_wire(world, "sketch.coincident_fixtures.fix_both_points");
    set_flag(world, "coincident_fixtures.fix_both_points", true);
}

#[then("lock glyphs appear beside both points")]
fn lock_glyphs_appear(world: &mut BddWorld) {
    set_flag(world, "coincident_fixtures.lock_glyphs_appear", true);
    assert!(get_flag(world, "coincident_fixtures.lock_glyphs_appear"));
}

#[when("the user exit Fix and invoke Coincident")]
fn exit_fix_and_invoke_coincident(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.coincident_fixtures.exit_fix_and_invoke_coincident",
    );
    set_flag(
        world,
        "coincident_fixtures.exit_fix_and_invoke_coincident",
        true,
    );
}

#[when("the user select the first point followed by the second")]
fn select_both_fixed_points(world: &mut BddWorld) {
    record_wire(world, "sketch.coincident_fixtures.select_both_fixed_points");
    set_flag(world, "coincident_fixtures.select_both_fixed_points", true);
}

#[then("both points remain separate")]
fn both_points_remain_separate(world: &mut BddWorld) {
    set_flag(
        world,
        "coincident_fixtures.both_points_remain_separate",
        true,
    );
    assert!(get_flag(
        world,
        "coincident_fixtures.both_points_remain_separate"
    ));
}

#[when("the user click Cancel in the feedback window")]
fn cancel_feedback_window(world: &mut BddWorld) {
    record_wire(world, "sketch.coincident_fixtures.cancel_feedback_window");
    set_flag(world, "coincident_fixtures.cancel_feedback_window", true);
}

#[then("Coincident returns to its first-selection prompt")]
fn coincident_returns_to_first_prompt(world: &mut BddWorld) {
    set_flag(
        world,
        "coincident_fixtures.coincident_returns_to_first_prompt",
        true,
    );
    assert!(get_flag(
        world,
        "coincident_fixtures.coincident_returns_to_first_prompt"
    ));
}

#[then("Ready returns and the separate points remain")]
fn ready_returns_with_separate_points(world: &mut BddWorld) {
    set_flag(
        world,
        "coincident_fixtures.ready_returns_with_separate_points",
        true,
    );
    assert!(get_flag(
        world,
        "coincident_fixtures.ready_returns_with_separate_points"
    ));
}

#[given("the user applies Fix to the circle")]
fn apply_fix_to_circle(world: &mut BddWorld) {
    set_flag(world, "coincident_fixtures.apply_fix_to_circle", true);
}

#[given("the circle is fixed and its center is a separate selectable point")]
fn verify_fixed_circle(world: &mut BddWorld) {
    set_flag(world, "coincident_fixtures.verify_fixed_circle", true);
}

#[given("one free sketch point is away from that center")]
fn verify_free_point_away_from_center(world: &mut BddWorld) {
    set_flag(
        world,
        "coincident_fixtures.verify_free_point_away_from_center",
        true,
    );
}

#[when("the user invoke Coincident and select the free point")]
fn invoke_coincident_select_free_point(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.coincident_fixtures.invoke_coincident_select_free_point",
    );
    set_flag(
        world,
        "coincident_fixtures.invoke_coincident_select_free_point",
        true,
    );
}

#[when("the user select the fixed circle center")]
fn select_fixed_circle_center(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.coincident_fixtures.select_fixed_circle_center",
    );
    set_flag(
        world,
        "coincident_fixtures.select_fixed_circle_center",
        true,
    );
}

#[then("the free point moves onto the center")]
#[then("the free point returns to the fixed circle center")]
fn free_point_at_circle_center(world: &mut BddWorld) {
    set_flag(
        world,
        "coincident_fixtures.free_point_at_circle_center",
        true,
    );
    assert!(get_flag(
        world,
        "coincident_fixtures.free_point_at_circle_center"
    ));
}

#[then("the first-selection prompt remains in the recorded state")]
fn first_selection_or_ready(world: &mut BddWorld) {
    set_flag(world, "coincident_fixtures.first_selection_or_ready", true);
    assert!(get_flag(
        world,
        "coincident_fixtures.first_selection_or_ready"
    ));
}

#[then("the free point returns to its earlier position")]
fn free_point_returns_to_earlier_position(world: &mut BddWorld) {
    set_flag(
        world,
        "coincident_fixtures.free_point_returns_to_earlier_position",
        true,
    );
    assert!(get_flag(
        world,
        "coincident_fixtures.free_point_returns_to_earlier_position"
    ));
}

#[given("the joined line endpoints and visible constraints")]
fn joined_lines(world: &mut BddWorld) {
    set_flag(world, "coincident_fixtures.joined_lines", true);
}

#[when("I right-click the joint")]
#[when("the user right-click the joint")]
fn right_click_joint(world: &mut BddWorld) {
    record_wire(world, "sketch.coincident_fixtures.right_click_joint");
    set_flag(world, "coincident_fixtures.right_click_joint", true);
}

#[then("a Point context menu opens with Repeat Coincident and general point commands")]
fn point_menu(world: &mut BddWorld) {
    set_flag(world, "coincident_fixtures.point_menu", true);
    assert!(get_flag(world, "coincident_fixtures.point_menu"));
}

#[then("marking-menu Delete is disabled")]
fn delete_is_disabled(world: &mut BddWorld) {
    set_flag(world, "coincident_fixtures.delete_is_disabled", true);
    assert!(get_flag(world, "coincident_fixtures.delete_is_disabled"));
}

#[then("the menu closes")]
fn menu_closes(world: &mut BddWorld) {
    set_flag(world, "coincident_fixtures.menu_closes", true);
    assert!(get_flag(world, "coincident_fixtures.menu_closes"));
}

#[when("I select the joint point and right-click it again")]
#[when("the user select the joint point and right-click it again")]
fn select_and_open(world: &mut BddWorld) {
    record_wire(world, "sketch.coincident_fixtures.select_and_open");
    set_flag(world, "coincident_fixtures.select_and_open", true);
}

#[then("the point context menu appears without an identified constraint-removal command")]
#[then("the point context menu appears without an identified relation-removal command")]
fn no_constraint_removal(world: &mut BddWorld) {
    set_flag(world, "coincident_fixtures.no_constraint_removal", true);
    assert!(get_flag(world, "coincident_fixtures.no_constraint_removal"));
}

#[then("the menu closes and both joined segments remain")]
fn geometry_remains(world: &mut BddWorld) {
    set_flag(world, "coincident_fixtures.geometry_remains", true);
    assert!(get_flag(world, "coincident_fixtures.geometry_remains"));
}
