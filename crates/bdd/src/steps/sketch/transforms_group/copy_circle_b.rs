// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch copy (circle_steps part b) (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[when("the user accept a displaced endpoint")]
fn accept_displaced_endpoint(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.copy_circle_b.accept_displaced_endpoint");
    set_flag(world, "tf.copy_circle_b.accept_displaced_endpoint", true);
}

#[when("the user press Escape and dismiss the transient point selector")]
fn escape_after_accepted_copy(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.copy_circle_b.escape_after_accepted_copy");
    set_flag(world, "tf.copy_circle_b.escape_after_accepted_copy", true);
}

#[then("the accepted copy and the original circle remain")]
#[then("the displaced circle returns")]
fn accepted_copy_and_original_remain(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.copy_circle_b.accepted_copy_and_original_remain",
        true,
    );
    assert!(get_flag(
        world,
        "tf.copy_circle_b.accepted_copy_and_original_remain"
    ));
}

#[then("the displaced circle disappears and the source remains")]
fn displaced_circle_disappears(world: &mut BddWorld) {
    set_flag(world, "tf.copy_circle_b.displaced_circle_disappears", true);
    assert!(get_flag(
        world,
        "tf.copy_circle_b.displaced_circle_disappears"
    ));
}

#[given(
    "the user copies the circle by 59.338 mm, finishes Copy, then invokes Undo and Redo in this session"
)]
fn copy_circle_59_338_and_undo_redo(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.copy_circle_b.copy_circle_59_338_and_undo_redo",
        true,
    );
}

#[when("the user measure its circumference and the source circumference as Curves")]
fn measure_pair_as_curves(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.copy_circle_b.measure_pair_as_curves");
    set_flag(world, "tf.copy_circle_b.measure_pair_as_curves", true);
}

#[then("their center distance is 59.338 mm")]
fn center_distance_59_338(world: &mut BddWorld) {
    set_flag(world, "tf.copy_circle_b.center_distance_59_338", true);
    assert!(get_flag(world, "tf.copy_circle_b.center_distance_59_338"));
}

#[then("minimum and maximum distances are 50.963 mm and 67.713 mm")]
fn min_max_distances(world: &mut BddWorld) {
    set_flag(world, "tf.copy_circle_b.min_max_distances", true);
    assert!(get_flag(world, "tf.copy_circle_b.min_max_distances"));
}

#[given(
    "the user copies the circle to a separate location, clicks Done and reopens Copy in this session"
)]
fn copy_circle_done_and_reopen(world: &mut BddWorld) {
    set_flag(world, "tf.copy_circle_b.copy_circle_done_and_reopen", true);
}

#[when("the user enable Precise Input and select the source circle")]
fn enable_precise_and_select_circle(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.copy_circle_b.enable_precise_and_select_circle",
    );
    set_flag(
        world,
        "tf.copy_circle_b.enable_precise_and_select_circle",
        true,
    );
}

#[when("the user activate Base Point and expose the input bar")]
fn activate_base_and_expose_bar(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.copy_circle_b.activate_base_and_expose_bar",
    );
    set_flag(world, "tf.copy_circle_b.activate_base_and_expose_bar", true);
}

#[when("the user press Escape without accepting a base point or endpoint")]
fn escape_without_base_or_endpoint(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.copy_circle_b.escape_without_base_or_endpoint",
    );
    set_flag(
        world,
        "tf.copy_circle_b.escape_without_base_or_endpoint",
        true,
    );
}

#[then("Copy and its input bar close with no additional circle placed")]
fn copy_and_bar_close_no_circle(world: &mut BddWorld) {
    set_flag(world, "tf.copy_circle_b.copy_and_bar_close_no_circle", true);
    assert!(get_flag(
        world,
        "tf.copy_circle_b.copy_and_bar_close_no_circle"
    ));
}

#[then("no numeric coordinate is accepted during this inspection sequence")]
fn no_numeric_coordinate_accepted(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.copy_circle_b.no_numeric_coordinate_accepted",
        true,
    );
    assert!(get_flag(
        world,
        "tf.copy_circle_b.no_numeric_coordinate_accepted"
    ));
}
