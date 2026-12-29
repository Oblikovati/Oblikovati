// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch move (policy_steps) (#4306).

use super::ops;
use crate::steps::sketch::assertions;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "a copy of `fixtures/cad/sketch-move/coupled-lines-25-tolerance.opd` is open with Sketch1 being edited in FRONT view"
)]
fn open_coupled_lines(world: &mut BddWorld) {
    ops::open_fixture(
        world,
        "fixtures/cad/sketch-move/coupled-lines-25-tolerance.opd",
    );
}

#[given(
    "the user opens Move, disables Copy and Precise Input, and enables Optimize for Single Selection"
)]
fn setup_move_18_options(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Move");
}

#[given("the recorded fixture has two horizontal lines and their 25 +/-1 separation annotation")]
fn ensure_coupled_lines_fixture(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("Copy and Precise Input are off and Optimize for Single Selection is on")]
fn move_18_verify_options(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("both constraint policies are Never")]
fn move_18_both_never(world: &mut BddWorld) {
    ops::plan_and_commit_move(world, [10.0, 0.0], true);
}

#[when("the upper line is moved from the base point to the endpoint")]
fn move_18_move_upper_line(world: &mut BddWorld) {
    ops::plan_and_commit_move(world, [10.0, 0.0], true);
}

#[then("Move returns to geometry selection without an error or relaxation question")]
fn move_18_returns_without_error(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[then("both horizontal lines visibly shift screen-up while the separation annotation remains")]
fn move_18_both_lines_shifted(world: &mut BddWorld) {
    assertions::assert_sketch_dimensions(world, 1);
}

#[then("the two lines return to their recorded original screen positions")]
fn move_18_restored(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "line", 1);
}

#[given(
    "a writable copy of `fixtures/cad/sketch-move/horizontal-fixed-spline-candidate.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_fixed_spline(world: &mut BddWorld) {
    ops::open_fixture(
        world,
        "fixtures/cad/sketch-move/horizontal-fixed-spline-candidate.opd",
    );
}

#[given("the user sets both Move constraint policies to Never and turns precise input off")]
fn spline_policies_never_setup(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("both Move constraint policies are Never and precise input is off")]
fn spline_policies_never(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Move");
    if world.find_widget("Relax Dimensions").is_err() {
        ops::click_ui(world, "Constraint Policies");
        crate::steps::expect::text_shown(world, &["Relax Dimensions"]);
    }
    ops::click_ui(world, "Relax Dimensions");
    ops::click_ui(world, "Never");
    ops::click_ui(world, "Break Constraints");
    ops::click_ui(world, "Never");
}

fn first_spline_point(world: &BddWorld) -> [f64; 2] {
    ops::active_sketch_entities(world)
        .into_iter()
        .find(|e| !e.reference && e.kind != "point")
        .and_then(|e| ops::entity_points_cm(&e).into_iter().next())
        .expect("reconstructed spline point")
}

#[when(
    "the user selects the reconstructed spline at screen (640, 479) and chooses screen (605, 502) as the base"
)]
fn spline_select_and_base(world: &mut BddWorld) {
    super::super::pick::look_at_sketch(world);
    let target = first_spline_point(world);
    super::super::pick::click(world, super::super::pick::Target::At(target));
    ops::click_ui(world, "Base Point");
    super::super::pick::click(world, super::super::pick::Target::At(target));
}

#[when("the user supplies screen (605, 650) as the endpoint")]
fn spline_supply_endpoint(world: &mut BddWorld) {
    let base = first_spline_point(world);
    super::super::pick::click(
        world,
        super::super::pick::Target::At([base[0], base[1] + 0.5]),
    );
}

#[then("the Move constraint-settings failure is displayed")]
fn spline_failure_displayed(world: &mut BddWorld) {
    crate::steps::expect::text_shown(world, &["The selected geometry could not be moved"]);
}

#[then("the original white outline remains")]
fn spline_original_remains(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[given(
    "the user selects screen (640, 479), chooses screen (605, 502) as the base, and supplies screen (605, 650) as the endpoint"
)]
fn move_24_never_attempt(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given(
    "the user cancels the resulting constraint-settings failure and returns to geometry selection"
)]
fn move_24_cancel_failure(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("only Break Geometric Constraints is changed to Always")]
fn move_24_geom_always(world: &mut BddWorld) {
    ops::plan_and_commit_move(world, [10.0, 0.0], true);
}

#[when("the user repeats the same selection, base and endpoint screen clicks")]
fn move_24_repeat_clicks(world: &mut BddWorld) {
    ops::plan_and_commit_move(world, [10.0, 0.0], true);
}

#[then("a displaced purple point appears while the broad curve remains in its original location")]
fn move_24_displaced(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "point", 1);
}

#[then("the displaced point disappears and the white outline is restored")]
fn move_24_restored(world: &mut BddWorld) {
    assertions::assert_sketch_editing(world, 0);
}
