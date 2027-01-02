// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch copy (circle_steps part b) (#4306, #4430).

use super::{
    ops, rotate_state, shift_precise,
    shift_tool::{self, COPY},
};
use crate::steps::expect;
use crate::steps::sketch::{
    format_text_group::precise_tool,
    measure_tool,
    pick::{self, Target},
};
use crate::world::BddWorld;
use cucumber::{given, then, when};

const CIRCLE: &str = "circle";
/// Both circles are in the view at this scale, in pixels for each millimeter.
const PAIR_SCALE: f64 = 6.0;

#[when("the user press Escape and dismiss the transient point selector")]
fn escape_after_accepted_copy(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then("the accepted copy and the original circle remain")]
#[then("the displaced circle returns")]
fn accepted_copy_and_original_remain(world: &mut BddWorld) {
    rotate_state::is_at(world, 0);
}

#[then("the displaced circle disappears and the source remains")]
fn displaced_circle_disappears(world: &mut BddWorld) {
    rotate_state::is_at(world, 1);
}

/// The scenario gives the distance with three decimals, thus the user types it.
#[given(
    "the user copies the circle by 59.338 mm, finishes Copy, then invokes Undo and Redo in this session"
)]
fn copy_circle_59_338_and_undo_redo(world: &mut BddWorld) {
    shift_tool::open(world, COPY);
    shift_tool::pick_round(world, CIRCLE);
    let center = shift_tool::center_of(world, CIRCLE);
    shift_tool::pick_base(world, COPY, center);
    shift_precise::switch_on(world, COPY);
    shift_precise::choose_mode(world, shift_precise::XY);
    shift_precise::accept_pair(world, shift_precise::XY, ["59.338", "0"]);
    shift_tool::typed(world, [5.9338, 0.0]);
    shift_tool::is_copied(world);
    shift_tool::finish(world);
    ops::undo(world);
    rotate_state::is_at(world, 1);
    ops::redo(world);
    rotate_state::is_at(world, 0);
}

#[when("the user measure its circumference and the source circumference as Curves")]
fn measure_pair_as_curves(world: &mut BddWorld) {
    let pair = ops::circle_pair(world);
    let [Target::At(source), Target::At(copy)] = pair else {
        panic!("circles: expected two places on them, got {pair:?}");
    };
    measure_tool::open(world);
    // The copy is outside the view at the usual scale, thus the user turns the mouse wheel.
    let middle = [0, 1].map(|axis| f64::midpoint(source[axis], copy[axis]));
    pick::look_at_scale(world, middle, PAIR_SCALE);
    measure_tool::select(world, &pair);
}

#[then("their center distance is 59.338 mm")]
fn center_distance_59_338(world: &mut BddWorld) {
    expect::text_shown(world, &["59.338 mm"]);
}

#[then("minimum and maximum distances are 50.963 mm and 67.713 mm")]
fn min_max_distances(world: &mut BddWorld) {
    expect::text_shown(world, &["50.963 mm", "67.713 mm"]);
}

#[given(
    "the user copies the circle to a separate location, clicks Done and reopens Copy in this session"
)]
fn copy_circle_done_and_reopen(world: &mut BddWorld) {
    shift_tool::open(world, COPY);
    shift_tool::place_round(world, COPY, CIRCLE, [1.5, 0.0]);
    shift_tool::is_copied(world);
    shift_tool::finish(world);
    shift_tool::open(world, COPY);
}

#[when("the user enable Precise Input and select the source circle")]
fn enable_precise_and_select_circle(world: &mut BddWorld) {
    shift_precise::switch_on(world, COPY);
    shift_tool::pick_round(world, CIRCLE);
}

#[when("the user activate Base Point and expose the input bar")]
fn activate_base_and_expose_bar(world: &mut BddWorld) {
    shift_tool::request_base(world, COPY);
    precise_tool::press(world, "Coordinate mode");
}

#[when("the user press Escape without accepting a base point or endpoint")]
fn escape_without_base_or_endpoint(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then("Copy and its input bar close with no additional circle placed")]
fn copy_and_bar_close_no_circle(world: &mut BddWorld) {
    shift_tool::ended_unchanged(world, COPY);
}

#[then("no numeric coordinate is accepted during this inspection sequence")]
fn no_numeric_coordinate_accepted(world: &mut BddWorld) {
    rotate_state::is_at(world, 0);
}
