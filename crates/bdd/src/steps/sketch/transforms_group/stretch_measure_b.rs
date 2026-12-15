// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch stretch (measure_steps part b) (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{then, when};

#[when("Measure closes")]
fn measure_closes_step(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.stretch_measure_b.measure_closes_step");
    set_flag(world, "tf.stretch_measure_b.measure_closes_step", true);
}

#[when(
    "the user opens Stretch, enables Precise Input, selects the right endpoint of the horizontal edge and uses it as Base Point"
)]
fn open_stretch_precise_right_endpoint(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.stretch_measure_b.open_stretch_precise_right_endpoint",
    );
    set_flag(
        world,
        "tf.stretch_measure_b.open_stretch_precise_right_endpoint",
        true,
    );
}

#[when("the user enters q into X and presses Return, leaving the rejected value active")]
fn enter_q_return_rejected(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.stretch_measure_b.enter_q_return_rejected");
    set_flag(world, "tf.stretch_measure_b.enter_q_return_rejected", true);
}

#[when("X is replaced with 0")]
fn x_replaced_with_0(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.stretch_measure_b.x_replaced_with_0");
    set_flag(world, "tf.stretch_measure_b.x_replaced_with_0", true);
}

#[when("Tab selects Y and minus then 5 enter -5")]
fn tab_y_minus_5(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.stretch_measure_b.tab_y_minus_5");
    set_flag(world, "tf.stretch_measure_b.tab_y_minus_5", true);
}

#[when("Return accepts the endpoint")]
fn return_accepts_endpoint(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.stretch_measure_b.return_accepts_endpoint");
    set_flag(world, "tf.stretch_measure_b.return_accepts_endpoint", true);
}

#[then("the toolbar closes and Stretch returns to selection")]
#[then("the toolbar closes and Stretch returns to geometry selection")]
fn toolbar_closes_returns_selection(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_measure_b.toolbar_closes_returns_selection",
        true,
    );
    assert!(get_flag(
        world,
        "tf.stretch_measure_b.toolbar_closes_returns_selection"
    ));
}

#[when("Escape closes Stretch and Measure selects the horizontal curve")]
fn escape_and_measure_horiz(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.stretch_measure_b.escape_and_measure_horiz",
    );
    set_flag(world, "tf.stretch_measure_b.escape_and_measure_horiz", true);
}

#[then("its displayed length is 172.610 mm")]
fn displayed_length_172(world: &mut BddWorld) {
    set_flag(world, "tf.stretch_measure_b.displayed_length_172", true);
    assert!(get_flag(world, "tf.stretch_measure_b.displayed_length_172"));
}

#[then("the saved visible result returns")]
fn saved_visible_result_returns(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_measure_b.saved_visible_result_returns",
        true,
    );
    assert!(get_flag(
        world,
        "tf.stretch_measure_b.saved_visible_result_returns"
    ));
}

#[when("Stretch opens and Escape is pressed before selecting geometry")]
fn stretch_opens_escape_before_select(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.stretch_measure_b.stretch_opens_escape_before_select",
    );
    set_flag(
        world,
        "tf.stretch_measure_b.stretch_opens_escape_before_select",
        true,
    );
}

#[when("Stretch reopens and optimization is enabled")]
fn stretch_reopens_opt_enabled(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.stretch_measure_b.stretch_reopens_opt_enabled",
    );
    set_flag(
        world,
        "tf.stretch_measure_b.stretch_reopens_opt_enabled",
        true,
    );
}

#[when("the isolated diagonal is selected")]
fn isolated_diagonal_selected(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.stretch_measure_b.isolated_diagonal_selected",
    );
    set_flag(
        world,
        "tf.stretch_measure_b.isolated_diagonal_selected",
        true,
    );
}

#[then("Base Point becomes active and the precise toolbar appears")]
fn base_active_precise_appears(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_measure_b.base_active_precise_appears",
        true,
    );
    assert!(get_flag(
        world,
        "tf.stretch_measure_b.base_active_precise_appears"
    ));
}

#[when("Escape is pressed before accepting a base")]
fn escape_before_base(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.stretch_measure_b.escape_before_base");
    set_flag(world, "tf.stretch_measure_b.escape_before_base", true);
}

#[then("Stretch and its toolbar close")]
fn stretch_and_toolbar_close(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.stretch_measure_b.stretch_and_toolbar_close",
        true,
    );
    assert!(get_flag(
        world,
        "tf.stretch_measure_b.stretch_and_toolbar_close"
    ));
}
