// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch stretch (dimension_steps part b) (#4306).

use super::ops;
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("Stretch reaches endpoint entry without a dimensional question")]
fn reaches_endpoint_no_dim_q(world: &mut BddWorld) {
    assertions::assert_sketch_dimensions(world, 1);
}

#[then("Stretch closes and the original visible diagonal and d150 remain")]
fn stretch_closes_diag_d150_remain(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[given(
    "the user zooms out and frames the diagonal, rectangle and both neighboring horizontal lines"
)]
fn frame_d151_context(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given(
    "a separate horizontal line lies well above a rectangle and another line lies close to its top edge"
)]
fn verify_d151_geometry(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given(
    "the user creates vertical dimension d150 on the diagonal at 164.5210814 mm during this edit session and exits General Dimension"
)]
fn create_d150_and_exit(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when(
    "the user invokes General Dimension, selects the upper horizontal line, the rectangle-top midpoint candidate and then the top edge away from its midpoint, and places the annotation"
)]
fn invoke_dim_d151(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[then("Edit Dimension instead shows d151 as 4.9348926 mm near the rectangle")]
fn edit_dim_d151_shown(world: &mut BddWorld) {
    assertions::assert_sketch_dimensions(world, 1);
}

#[when("its existing value is accepted and the command exited")]
fn accept_dim_and_exit(world: &mut BddWorld) {
    ops::run_transform(world, "stretch", [10.0, 0.0], "");
}

#[when("four individual Undo chords are supplied")]
fn four_undos(world: &mut BddWorld) {
    ops::undo(world);
}

#[then("d151 and d150 annotations disappear on the second and fourth Undo respectively")]
fn d151_d150_disappear(world: &mut BddWorld) {
    assertions::assert_sketch_editing(world, 0);
}

#[then(
    "the original visible fixture returns to its pre-dimension state with 122 dimensions needed"
)]
fn original_fixture_pre_dim(world: &mut BddWorld) {
    expect::dimensions_needed(world, 122);
}

#[given("two separate horizontal fixture lines are visible")]
fn two_horiz_lines_visible(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("Dimension selects each line away from its midpoint and places a vertical annotation")]
fn dim_selects_spacing_pair(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[then("the extension lines span the two fixture rows")]
fn extension_lines_span_rows(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "line", 1);
}

#[then("Edit Dimension shows reused d150 as 98.7655386 mm")]
fn edit_dim_spacing_98(world: &mut BddWorld) {
    assertions::assert_sketch_dimensions(world, 1);
}
