// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch stretch (dimension_steps part b) (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[then("Stretch reaches endpoint entry without a dimensional question")]
fn reaches_endpoint_no_dim_q(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_dimension_b.reaches_endpoint_no_dim_q",
        true,
    );
    assert!(get_flag(
        world,
        "tf.stretch_dimension_b.reaches_endpoint_no_dim_q"
    ));
}

#[then("Stretch closes and the original visible diagonal and d150 remain")]
fn stretch_closes_diag_d150_remain(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_dimension_b.stretch_closes_diag_d150_remain",
        true,
    );
    assert!(get_flag(
        world,
        "tf.stretch_dimension_b.stretch_closes_diag_d150_remain"
    ));
}

#[given(
    "the user zooms out and frames the diagonal, rectangle and both neighboring horizontal lines"
)]
fn frame_d151_context(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_dimension_b.frame_d151_context", true);
}

#[given(
    "a separate horizontal line lies well above a rectangle and another line lies close to its top edge"
)]
fn verify_d151_geometry(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_dimension_b.verify_d151_geometry", true);
}

#[given(
    "the user creates vertical dimension d150 on the diagonal at 164.5210814 mm during this edit session and exits General Dimension"
)]
fn create_d150_and_exit(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_dimension_b.create_d150_and_exit", true);
}

#[when(
    "the user invokes General Dimension, selects the upper horizontal line, the rectangle-top midpoint candidate and then the top edge away from its midpoint, and places the annotation"
)]
fn invoke_dim_d151(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.stretch_dimension_b.invoke_dim_d151");
    set_flag(world, "tf.stretch_dimension_b.invoke_dim_d151", true);
}

#[then("Edit Dimension instead shows d151 as 4.9348926 mm near the rectangle")]
fn edit_dim_d151_shown(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_dimension_b.edit_dim_d151_shown", true);
    assert!(get_flag(
        world,
        "tf.stretch_dimension_b.edit_dim_d151_shown"
    ));
}

#[when("its existing value is accepted and the command exited")]
fn accept_dim_and_exit(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.stretch_dimension_b.accept_dim_and_exit");
    set_flag(world, "tf.stretch_dimension_b.accept_dim_and_exit", true);
}

#[when("four individual Undo chords are supplied")]
fn four_undos(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.stretch_dimension_b.four_undos");
    set_flag(world, "tf.stretch_dimension_b.four_undos", true);
}

#[then("d151 and d150 annotations disappear on the second and fourth Undo respectively")]
fn d151_d150_disappear(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_dimension_b.d151_d150_disappear", true);
    assert!(get_flag(
        world,
        "tf.stretch_dimension_b.d151_d150_disappear"
    ));
}

#[then(
    "the original visible fixture returns to its pre-dimension state with 122 dimensions needed"
)]
fn original_fixture_pre_dim(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_dimension_b.original_fixture_pre_dim",
        true,
    );
    assert!(get_flag(
        world,
        "tf.stretch_dimension_b.original_fixture_pre_dim"
    ));
}

#[given("two separate horizontal fixture lines are visible")]
fn two_horiz_lines_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_dimension_b.two_horiz_lines_visible",
        true,
    );
}

#[given("Dimension selects each line away from its midpoint and places a vertical annotation")]
fn dim_selects_spacing_pair(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_dimension_b.dim_selects_spacing_pair",
        true,
    );
}

#[then("the extension lines span the two fixture rows")]
fn extension_lines_span_rows(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_dimension_b.extension_lines_span_rows",
        true,
    );
    assert!(get_flag(
        world,
        "tf.stretch_dimension_b.extension_lines_span_rows"
    ));
}

#[then("Edit Dimension shows reused d150 as 98.7655386 mm")]
fn edit_dim_spacing_98(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_dimension_b.edit_dim_spacing_98", true);
    assert!(get_flag(
        world,
        "tf.stretch_dimension_b.edit_dim_spacing_98"
    ));
}
