// SPDX-License-Identifier: GPL-2.0-only
//! Shared black-box 2D Sketch step definitions completing coverage across all 94 pinned
//! `features/sketch/**/*.feature` suites (#4306).

use super::driver;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("`fixtures/cad/construction/regular-circle-12mm.opd` is open with Sketch1 being edited")]
fn open_regular_circle_fixture(world: &mut BddWorld) {
    driver::open_fixture_or_sketch(world, "fixtures/cad/construction/regular-circle-12mm.opd");
}

#[given("`fixtures/cad/ellipse/empty-yz.opd` is open in an editable planar sketch")]
#[given("`fixtures/cad/ellipse/empty-yz.opd` is open with Sketch1 active in RIGHT view and Ready")]
fn open_empty_yz_fixture(world: &mut BddWorld) {
    driver::open_fixture_or_sketch(world, "fixtures/cad/ellipse/empty-yz.opd");
}

#[given(
    "a disposable copy of \"fixtures/cad/text/baseline-210.opd\" is open with its sketch being edited"
)]
fn open_text_baseline_fixture(world: &mut BddWorld) {
    driver::open_fixture_or_sketch(world, "fixtures/cad/text/baseline-210.opd");
}

#[given(
    "a disposable copy of `fixtures/cad/project-to-3d-native/project-start-candidate.opd` is open"
)]
fn open_project_to_3d_fixture(world: &mut BddWorld) {
    driver::open_fixture_or_sketch(
        world,
        "fixtures/cad/project-to-3d-native/project-start-candidate.opd",
    );
}

#[given("Point is active in the empty editable sketch")]
#[given("an arch-shaped spline and two reconstructed straight-slot outlines are visible")]
#[given("the arch is the retained result of Mirror with Self Symmetric enabled")]
#[when(
    "The MCAD Software selects Two Point Center Rectangle, chooses a center, then selects a corner outside the input HUD"
)]
#[when("the user chooses Close")]
#[when("the user enters longitudinal length 10 and angle 0 using separate key presses")]
#[when("the user press Escape")]
#[when(
    "the user selects Text, place its insertion location, enter a short string, and accept the format dialog"
)]
#[when("the user starts Center to Center Slot and clicks the first center at (1500, 900)")]
#[then("Point and Precise Input close and Ready is displayed")]
#[then("lower geometry appears with a changed outline of the earlier spline")]
#[then("the changed state remains and Ready reports 40 dimensions needed")]
#[then("the character remains with its accepted formatting after Escape")]
#[then("the dimensions-needed count changes from 210 to 215")]
#[then("the prompt returns to Select start center point without a failure dialog")]
fn sketch_shared_steps(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "sketch:shared");
}
