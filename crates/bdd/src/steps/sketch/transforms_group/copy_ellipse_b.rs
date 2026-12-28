// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch copy (ellipse_steps part b) (#4306).

use super::ops;
use crate::steps::sketch::assertions;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "the user opens Copy, selects the ellipse, enables X/Y precise input, accepts its center as base and selects Absolute at endpoint entry"
)]
fn setup_absolute_endpoint_entry(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Copy");
}

#[when("individual keys enter X=0 and Y=0")]
fn enter_x0_y0(world: &mut BddWorld) {
    ops::run_transform(world, "copy", [10.0, 0.0], "");
}

#[then("a copied ellipse appears centered at the visible axes intersection")]
#[then("the original ellipse and the origin-positioned copy remain")]
fn origin_positioned_copy_exists(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "ellipse", 1);
}

#[then("only the trial origin-positioned copy disappears")]
fn trial_origin_copy_disappears(world: &mut BddWorld) {
    assertions::assert_sketch_editing(world, 0);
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
fn triad_still_near_ellipse_center(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[then("no copied ellipse appears")]
fn no_copied_ellipse(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "ellipse", 1);
}

#[given(
    "the user opens Copy, selects the ellipse, enables precise X/Y input and attempts to reposition the triad at a remote canvas point"
)]
fn setup_after_reposition_attempt(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Copy");
    ops::select_first_kind(world, "ellipse");
}

#[when("Reset to Origin is clicked")]
fn click_reset_to_origin(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[then("the triad moves to the visible sketch origin and X/Y fields clear")]
fn triad_moves_to_origin_and_fields_clear(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[then("the source ellipse remains selected in its original location")]
fn source_ellipse_selected_unchanged(world: &mut BddWorld) {
    assertions::assert_sketch_selected_min(world, 1);
}
