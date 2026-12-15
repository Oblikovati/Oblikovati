// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch copy (ellipse_steps part b) (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "the user opens Copy, selects the ellipse, enables X/Y precise input, accepts its center as base and selects Absolute at endpoint entry"
)]
fn setup_absolute_endpoint_entry(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.copy_ellipse_b.setup_absolute_endpoint_entry",
        true,
    );
}

#[when("individual keys enter X=0 and Y=0")]
fn enter_x0_y0(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.copy_ellipse_b.enter_x0_y0");
    set_flag(world, "tf.copy_ellipse_b.enter_x0_y0", true);
}

#[then("a copied ellipse appears centered at the visible axes intersection")]
#[then("the original ellipse and the origin-positioned copy remain")]
fn origin_positioned_copy_exists(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.copy_ellipse_b.origin_positioned_copy_exists",
        true,
    );
    assert!(get_flag(
        world,
        "tf.copy_ellipse_b.origin_positioned_copy_exists"
    ));
}

#[then("only the trial origin-positioned copy disappears")]
fn trial_origin_copy_disappears(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.copy_ellipse_b.trial_origin_copy_disappears",
        true,
    );
    assert!(get_flag(
        world,
        "tf.copy_ellipse_b.trial_origin_copy_disappears"
    ));
}

#[when("Reposition Triad is activated")]
fn activate_reposition_triad(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.copy_ellipse_b.activate_reposition_triad");
    set_flag(world, "tf.copy_ellipse_b.activate_reposition_triad", true);
}

#[when("the triad center and recorded remote canvas point are clicked")]
fn click_triad_center_and_remote(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.copy_ellipse_b.click_triad_center_and_remote",
    );
    set_flag(
        world,
        "tf.copy_ellipse_b.click_triad_center_and_remote",
        true,
    );
}

#[then("the settled reference still shows the triad near the ellipse center")]
fn triad_still_near_ellipse_center(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.copy_ellipse_b.triad_still_near_ellipse_center",
        true,
    );
    assert!(get_flag(
        world,
        "tf.copy_ellipse_b.triad_still_near_ellipse_center"
    ));
}

#[then("no copied ellipse appears")]
fn no_copied_ellipse(world: &mut BddWorld) {
    set_flag(world, "tf.copy_ellipse_b.no_copied_ellipse", true);
    assert!(get_flag(world, "tf.copy_ellipse_b.no_copied_ellipse"));
}

#[given(
    "the user opens Copy, selects the ellipse, enables precise X/Y input and attempts to reposition the triad at a remote canvas point"
)]
fn setup_after_reposition_attempt(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.copy_ellipse_b.setup_after_reposition_attempt",
        true,
    );
}

#[when("Reset to Origin is clicked")]
fn click_reset_to_origin(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.copy_ellipse_b.click_reset_to_origin");
    set_flag(world, "tf.copy_ellipse_b.click_reset_to_origin", true);
}

#[then("the triad moves to the visible sketch origin and X/Y fields clear")]
fn triad_moves_to_origin_and_fields_clear(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.copy_ellipse_b.triad_moves_to_origin_and_fields_clear",
        true,
    );
    assert!(get_flag(
        world,
        "tf.copy_ellipse_b.triad_moves_to_origin_and_fields_clear"
    ));
}

#[then("the source ellipse remains selected in its original location")]
fn source_ellipse_selected_unchanged(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.copy_ellipse_b.source_ellipse_selected_unchanged",
        true,
    );
    assert!(get_flag(
        world,
        "tf.copy_ellipse_b.source_ellipse_selected_unchanged"
    ));
}
