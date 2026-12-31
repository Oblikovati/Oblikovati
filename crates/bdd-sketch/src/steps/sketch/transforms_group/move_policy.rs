// SPDX-License-Identifier: GPL-2.0-only
//! Move with the constraint policies (move-18, move-23, move-24) (#4306, #4430).

use super::super::{
    dimensions_group::{annotation, line_tool},
    pick::{self, Target},
};
use super::{
    move_setup::{self, PLAIN},
    ops, rotate_state,
    rotate_tool::{self, RELATIONS},
    shift_tool::{self, MOVE},
};
use crate::{steps::expect, wait::wait_for, world::BddWorld};
use cucumber::{given, then, when};
use std::time::Duration;

/// The displacement of the line, in centimeters: up in the front view.
const UPWARD: [f64; 2] = [0.0, 0.8];
/// The displacement of the spline, in centimeters: down in the right view.
const DOWNWARD: [f64; 2] = [-0.5, 0.0];
/// The upper line of the fixture; the lower one is the line 1.
const UPPER: usize = 0;
/// A click gives a place with this error, in centimeters.
const NEAR_CM: f64 = 0.05; // tol:test
const FAILURE: &str = "The selected geometry could not be moved";
/// The dimension between the lines, with its tolerance.
const SEPARATION: &str = "25 ± 1";
const POINT_TIME: Duration = Duration::from_millis(3000);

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
fn open_plain(world: &mut BddWorld) {
    move_setup::open(world, PLAIN);
}

#[given("the recorded fixture has two horizontal lines and their 25 +/-1 separation annotation")]
fn fixture_has_two_lines(world: &mut BddWorld) {
    expect::sketch_has(world, "line", 2);
    for line in [0, 1] {
        let [from, to] = line_tool::ends(world, line);
        assert!(
            (from[1] - to[1]).abs() < 1.0e-6,
            "line {line}: {from:?} to {to:?}"
        ); // tol:test
    }
    annotation::shown(world, &[SEPARATION]);
}

#[given("Copy and Precise Input are off and Optimize for Single Selection is on")]
fn plain_options(world: &mut BddWorld) {
    shift_tool::move_has(world, PLAIN);
}

#[when("both constraint policies are Never")]
fn both_never(world: &mut BddWorld) {
    rotate_tool::set_policies(world, "Never");
}

#[when("the upper line is moved from the base point to the endpoint")]
fn move_upper_line(world: &mut BddWorld) {
    rotate_tool::pick_lines(world, &[UPPER]);
    let [base, _] = line_tool::ends(world, UPPER);
    shift_tool::pick_base(world, MOVE, base);
    shift_tool::pick_end(world, UPWARD);
}

/// The dimension joins the lines, thus the lower line moves together with the selected one.
#[then("both horizontal lines visibly shift screen-up while the separation annotation remains")]
fn both_lines_shifted(world: &mut BddWorld) {
    let before = rotate_state::noted_curves(world);
    shift_tool::is_moved_with_others(world);
    let after = rotate_state::noted_curves(world);
    for (line, (old, new)) in before.iter().zip(&after).enumerate() {
        let shift = [0, 1].map(|axis| new.points[0][axis] - old.points[0][axis]);
        let gap = (shift[0] - UPWARD[0]).hypot(shift[1] - UPWARD[1]);
        assert!(
            gap < NEAR_CM,
            "line {line}: expected {UPWARD:?}, moved by {shift:?} (cm)"
        );
    }
    annotation::shown(world, &[SEPARATION]);
}

#[then("the two lines return to their recorded original screen positions")]
fn lines_restored(world: &mut BddWorld) {
    rotate_state::is_at(world, 1);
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
#[given("both Move constraint policies are Never and precise input is off")]
fn open_with_never(world: &mut BddWorld) {
    move_setup::open(world, PLAIN);
    rotate_tool::set_policies(world, "Never");
}

/// The first fit point of the spline. The pixels of the scenario belong to a different window.
fn first_fit_point(world: &BddWorld) -> [f64; 2] {
    let curves = rotate_state::curves(world);
    let spline = curves.iter().find(|curve| curve.points.len() > 2);
    spline.expect("sketch: expected a spline").points[0]
}

/// Select the spline and give its first fit point as the base.
#[when(
    "the user selects the reconstructed spline at screen (640, 479) and chooses screen (605, 502) as the base"
)]
fn select_spline_and_base(world: &mut BddWorld) {
    let base = first_fit_point(world);
    pick::click(world, Target::At(base));
    let rows = ops::active_sketch_entities(world);
    let spline = rows.iter().find(|row| ops::entity_points_cm(row).len() > 2);
    let kind = spline.expect("sketch: expected a spline").kind.clone();
    rotate_tool::keep_kind(world, &kind);
    shift_tool::pick_base(world, MOVE, base);
}

#[when("the user supplies screen (605, 650) as the endpoint")]
fn supply_endpoint(world: &mut BddWorld) {
    shift_tool::pick_end(world, DOWNWARD);
}

#[when("the user repeats the same selection, base and endpoint screen clicks")]
fn try_displacement(world: &mut BddWorld) {
    select_spline_and_base(world);
    supply_endpoint(world);
}

#[then("the Move constraint-settings failure is displayed")]
fn failure_displayed(world: &mut BddWorld) {
    expect::text_shown(world, &[FAILURE]);
}

#[then("the original white outline remains")]
fn spline_unchanged(world: &mut BddWorld) {
    rotate_state::is_at(world, 0);
}

#[given(
    "the user selects screen (640, 479), chooses screen (605, 502) as the base, and supplies screen (605, 650) as the endpoint"
)]
fn attempt_with_never(world: &mut BddWorld) {
    try_displacement(world);
}

#[given(
    "the user cancels the resulting constraint-settings failure and returns to geometry selection"
)]
fn cancel_failure(world: &mut BddWorld) {
    expect::text_shown(world, &[FAILURE]);
    ops::click_ui(world, "Cancel");
    expect::text_absent(world, &[FAILURE]);
    shift_tool::asks_for_geometry(world, MOVE);
}

#[when("only Break Geometric Constraints is changed to Always")]
fn relations_always(world: &mut BddWorld) {
    rotate_tool::set_policy(world, RELATIONS, "Always");
    expect::field_value(world, rotate_tool::DIMENSIONS, "Never");
}

/// The end point of the displacement has a point of the sketch, or it has none. A fit point is
/// not an entity of its own: it is in the points of its spline, thus this reads all rows.
fn point_at_end(world: &BddWorld, shown: bool) {
    let base = rotate_state::picks(world).center;
    let end = [base[0] + DOWNWARD[0], base[1] + DOWNWARD[1]];
    let is_near = |at: &[f64; 2]| (at[0] - end[0]).hypot(at[1] - end[1]) < NEAR_CM;
    let found = || {
        let mut rows = ops::active_sketch_entities(world).into_iter();
        rows.any(|row| ops::entity_points_cm(&row).iter().any(is_near))
    };
    let settled = wait_for(POINT_TIME, || (found() == shown).then_some(()));
    assert!(
        settled.is_some(),
        "point at {end:?} (cm): expected shown = {shown}"
    );
}

#[then("a displaced purple point appears while the broad curve remains in its original location")]
fn point_displaced(world: &mut BddWorld) {
    point_at_end(world, true);
    rotate_state::is_at(world, 0);
}

#[then("the displaced point disappears and the white outline is restored")]
fn point_removed(world: &mut BddWorld) {
    point_at_end(world, false);
    rotate_state::is_at(world, 0);
}
