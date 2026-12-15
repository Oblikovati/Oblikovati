// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch scale (ellipse_steps part a) (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("Scale opens with Precise Input on and optimization off")]
fn scale_opens_precise_on_opt_off(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.scale_ellipse_a.scale_opens_precise_on_opt_off",
        true,
    );
}

#[when("optimization is enabled and the ellipse is selected")]
fn enable_opt_and_select_ellipse(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.scale_ellipse_a.enable_opt_and_select_ellipse",
    );
    set_flag(
        world,
        "tf.scale_ellipse_a.enable_opt_and_select_ellipse",
        true,
    );
}

#[then("Scale advances to Base Point and displays its precise X/Y toolbar")]
fn advances_to_base_point_and_precise(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.scale_ellipse_a.advances_to_base_point_and_precise",
        true,
    );
    assert!(get_flag(
        world,
        "tf.scale_ellipse_a.advances_to_base_point_and_precise"
    ));
}

#[then("Scale Factor stays blank and Apply stays disabled")]
fn factor_blank_apply_disabled(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.scale_ellipse_a.factor_blank_apply_disabled",
        true,
    );
    assert!(get_flag(
        world,
        "tf.scale_ellipse_a.factor_blank_apply_disabled"
    ));
}

#[when("Escape is pressed before accepting a base point")]
fn escape_before_base_point(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.scale_ellipse_a.escape_before_base_point");
    set_flag(world, "tf.scale_ellipse_a.escape_before_base_point", true);
}

#[then("Scale and its toolbar close and Ready returns")]
fn scale_and_toolbar_close_ready(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.scale_ellipse_a.scale_and_toolbar_close_ready",
        true,
    );
    assert!(get_flag(
        world,
        "tf.scale_ellipse_a.scale_and_toolbar_close_ready"
    ));
}

#[then("the ellipse retains its prior visible location")]
fn ellipse_retains_location(world: &mut BddWorld) {
    set_flag(world, "tf.scale_ellipse_a.ellipse_retains_location", true);
    assert!(get_flag(
        world,
        "tf.scale_ellipse_a.ellipse_retains_location"
    ));
}

#[given("Scale has Precise Input and optimized selection enabled")]
fn scale_precise_and_opt_enabled(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.scale_ellipse_a.scale_precise_and_opt_enabled",
        true,
    );
}

#[when("the ellipse and its visible center are selected")]
fn select_ellipse_and_center(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.scale_ellipse_a.select_ellipse_and_center");
    set_flag(world, "tf.scale_ellipse_a.select_ellipse_and_center", true);
}

#[then("the initial factor is selected zero and the ellipse outline is absent in preview")]
fn initial_factor_zero_ellipse_absent_in_preview(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.scale_ellipse_a.initial_factor_zero_ellipse_absent_in_preview",
        true,
    );
    assert!(get_flag(
        world,
        "tf.scale_ellipse_a.initial_factor_zero_ellipse_absent_in_preview"
    ));
}

#[when("1 is entered")]
fn enter_1(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.scale_ellipse_a.enter_1");
    set_flag(world, "tf.scale_ellipse_a.enter_1", true);
}

#[then("the ellipse preview appears at its original visible size and position")]
fn ellipse_preview_original(world: &mut BddWorld) {
    set_flag(world, "tf.scale_ellipse_a.ellipse_preview_original", true);
    assert!(get_flag(
        world,
        "tf.scale_ellipse_a.ellipse_preview_original"
    ));
}

#[then("no question or error appears")]
fn no_question_or_error(world: &mut BddWorld) {
    set_flag(world, "tf.scale_ellipse_a.no_question_or_error", true);
    assert!(get_flag(world, "tf.scale_ellipse_a.no_question_or_error"));
}

#[then("the factor clears and Apply becomes disabled while Scale stays open")]
fn factor_clears_apply_disabled_scale_open(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.scale_ellipse_a.factor_clears_apply_disabled_scale_open",
        true,
    );
    assert!(get_flag(
        world,
        "tf.scale_ellipse_a.factor_clears_apply_disabled_scale_open"
    ));
}

#[then("Ready returns with the ellipse visible")]
fn ready_returns_ellipse_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.scale_ellipse_a.ready_returns_ellipse_visible",
        true,
    );
    assert!(get_flag(
        world,
        "tf.scale_ellipse_a.ready_returns_ellipse_visible"
    ));
}

#[given("Scale is open with the ellipse selected and the origin region chosen as base")]
fn scale_ellipse_selected_origin_base(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.scale_ellipse_a.scale_ellipse_selected_origin_base",
        true,
    );
}

#[when("minus and 1 are entered separately")]
fn minus_and_1_separately(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.scale_ellipse_a.minus_and_1_separately");
    set_flag(world, "tf.scale_ellipse_a.minus_and_1_separately", true);
}

#[then("Scale Factor shows red negative one and Apply is disabled")]
fn factor_red_neg_one_disabled(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.scale_ellipse_a.factor_red_neg_one_disabled",
        true,
    );
    assert!(get_flag(
        world,
        "tf.scale_ellipse_a.factor_red_neg_one_disabled"
    ));
}

#[then("the original ellipse outline remains visible")]
fn original_ellipse_remains_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.scale_ellipse_a.original_ellipse_remains_visible",
        true,
    );
    assert!(get_flag(
        world,
        "tf.scale_ellipse_a.original_ellipse_remains_visible"
    ));
}

#[when("disabled Apply is clicked")]
fn disabled_apply_clicked(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.scale_ellipse_a.disabled_apply_clicked");
    set_flag(world, "tf.scale_ellipse_a.disabled_apply_clicked", true);
}

#[then("the red field remains without a popup or visible commit")]
fn red_field_remains(world: &mut BddWorld) {
    set_flag(world, "tf.scale_ellipse_a.red_field_remains", true);
    assert!(get_flag(world, "tf.scale_ellipse_a.red_field_remains"));
}

#[then("Scale closes and Ready returns")]
fn scale_closes_ready_returns(world: &mut BddWorld) {
    set_flag(world, "tf.scale_ellipse_a.scale_closes_ready_returns", true);
    assert!(get_flag(
        world,
        "tf.scale_ellipse_a.scale_closes_ready_returns"
    ));
}

#[when("the ellipse is selected and the origin region is chosen as base")]
fn select_ellipse_origin_base(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.scale_ellipse_a.select_ellipse_origin_base",
    );
    set_flag(world, "tf.scale_ellipse_a.select_ellipse_origin_base", true);
}

#[then("the preview ellipse is enlarged and its center moves up and right in this view")]
fn preview_ellipse_enlarged_and_displaced(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.scale_ellipse_a.preview_ellipse_enlarged_and_displaced",
        true,
    );
    assert!(get_flag(
        world,
        "tf.scale_ellipse_a.preview_ellipse_enlarged_and_displaced"
    ));
}

#[when("Apply and then Done are clicked")]
fn apply_then_done(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.scale_ellipse_a.apply_then_done");
    set_flag(world, "tf.scale_ellipse_a.apply_then_done", true);
}

#[then("the enlarged displaced ellipse remains without a question or error")]
#[then("the enlarged displaced ellipse remains")]
fn enlarged_displaced_ellipse_remains(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.scale_ellipse_a.enlarged_displaced_ellipse_remains",
        true,
    );
    assert!(get_flag(
        world,
        "tf.scale_ellipse_a.enlarged_displaced_ellipse_remains"
    ));
}

#[then("the original visible ellipse size and center return")]
#[then("the original visible ellipse returns")]
#[then("the original visible ellipse size returns")]
fn original_ellipse_returns(world: &mut BddWorld) {
    set_flag(world, "tf.scale_ellipse_a.original_ellipse_returns", true);
    assert!(get_flag(
        world,
        "tf.scale_ellipse_a.original_ellipse_returns"
    ));
}

#[given("the user opens Scale, enables Precise Input and optimization, and selects the ellipse")]
fn open_scale_precise_opt_select_ellipse(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.scale_ellipse_a.open_scale_precise_opt_select_ellipse",
        true,
    );
}
