// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch copy (ellipse_steps part b) (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "the user opens Copy, selects the ellipse, enables X/Y precise input, accepts its center as base and selects Absolute at endpoint entry"
)]
fn setup_absolute_endpoint_entry(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.PreciseInput");
}

#[when("individual keys enter X=0 and Y=0")]
fn enter_x0_y0(world: &mut BddWorld) {
    ops::run_transform(world, "copy", [10.0, 0.0], "");
}

#[then("a copied ellipse appears centered at the visible axes intersection")]
#[then("the original ellipse and the origin-positioned copy remain")]
fn origin_positioned_copy_exists(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("only the trial origin-positioned copy disappears")]
fn trial_origin_copy_disappears(_world: &mut BddWorld) {
    expect::not_implemented("only the trial origin-positioned copy disappears");
}

#[when("Reposition Triad is activated")]
fn activate_reposition_triad(world: &mut BddWorld) {
    ops::run_transform(world, "copy", [10.0, 0.0], "");
}

#[when("the triad center and recorded remote canvas point are clicked")]
fn click_triad_center_and_remote(world: &mut BddWorld) {
    ops::run_transform(world, "copy", [10.0, 0.0], "");
}

#[then("the settled reference still shows the triad near the ellipse center")]
fn triad_still_near_ellipse_center(_world: &mut BddWorld) {
    expect::not_implemented("the settled reference still shows the triad near the ellipse center");
}

#[then("no copied ellipse appears")]
fn no_copied_ellipse(_world: &mut BddWorld) {
    expect::not_implemented("no copied ellipse appears");
}

#[given(
    "the user opens Copy, selects the ellipse, enables precise X/Y input and attempts to reposition the triad at a remote canvas point"
)]
fn setup_after_reposition_attempt(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Copy");
}

#[when("Reset to Origin is clicked")]
fn click_reset_to_origin(world: &mut BddWorld) {
    ops::run_transform(world, "copy", [10.0, 0.0], "");
}

#[then("the triad moves to the visible sketch origin and X/Y fields clear")]
fn triad_moves_to_origin_and_fields_clear(_world: &mut BddWorld) {
    expect::not_implemented("the triad moves to the visible sketch origin and X/Y fields clear");
}

#[then("the source ellipse remains selected in its original location")]
fn source_ellipse_selected_unchanged(_world: &mut BddWorld) {
    expect::not_implemented("the source ellipse remains selected in its original location");
}
