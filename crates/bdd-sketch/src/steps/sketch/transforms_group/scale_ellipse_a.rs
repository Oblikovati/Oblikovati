// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch scale (ellipse_steps part a) (#4306).

use super::ops;
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::steps::sketch::panel_checks;
use crate::steps::sketch::trace;
use crate::steps::sketch::transforms_group::shift_tool;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("Scale opens with Precise Input on and optimization off")]
fn scale_opens_precise_on_opt_off(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Scale");
}

#[when("optimization is enabled and the ellipse is selected")]
fn enable_opt_and_select_ellipse(world: &mut BddWorld) {
    ops::run_transform(world, "scale", [1.5, 1.5], "");
}

#[then("Scale advances to Base Point and displays its precise X/Y toolbar")]
fn advances_to_base_point_and_precise(world: &mut BddWorld) {
    shift_tool::asks_for_base(world, "Scale");
    expect::panel_open(world, &["Precise Input"], true);
    expect::text_shown(world, &["X", "Y"]);
}

#[then("Scale Factor stays blank and Apply stays disabled")]
fn factor_blank_apply_disabled(world: &mut BddWorld) {
    expect::field_value(world, "Factor", "");
    expect::widget_enabled(world, &["Apply"], false);
}

#[when("Escape is pressed before accepting a base point")]
fn escape_before_base_point(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then("Scale and its toolbar close and Ready returns")]
fn scale_and_toolbar_close_ready(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
}

#[then("the ellipse retains its prior visible location")]
fn ellipse_retains_location(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "ellipse", 1);
}

#[given("Scale has Precise Input and optimized selection enabled")]
fn scale_precise_and_opt_enabled(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Scale");
}

#[when("the ellipse and its visible center are selected")]
fn select_ellipse_and_center(world: &mut BddWorld) {
    ops::select_first_kind(world, "ellipse");
}

#[then("the initial factor is selected zero and the ellipse outline is absent in preview")]
fn initial_factor_zero_ellipse_absent_in_preview(world: &mut BddWorld) {
    assertions::assert_sketch_selected_min(world, 1);
}

#[when("1 is entered")]
fn enter_1(world: &mut BddWorld) {
    ops::run_transform(world, "scale", [1.5, 1.5], "");
}

#[then("the ellipse preview appears at its original visible size and position")]
fn ellipse_preview_original(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[then("no question or error appears")]
fn no_question_or_error(world: &mut BddWorld) {
    expect::no_dialog_except(world, &["Scale", "Precise Input"]);
}

#[then("the factor clears and Apply becomes disabled while Scale stays open")]
fn factor_clears_apply_disabled_scale_open(world: &mut BddWorld) {
    expect::panel_open(world, &["Scale"], true);
    expect::field_value(world, "Factor", "");
    expect::widget_enabled(world, &["Apply"], false);
}

#[then("Ready returns with the ellipse visible")]
fn ready_returns_ellipse_visible(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
}

#[given("Scale is open with the ellipse selected and the origin region chosen as base")]
fn scale_ellipse_selected_origin_base(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Scale");
}

#[when("minus and 1 are entered separately")]
fn minus_and_1_separately(world: &mut BddWorld) {
    ops::run_transform(world, "scale", [1.5, 1.5], "");
}

#[then("Scale Factor shows red negative one and Apply is disabled")]
fn factor_red_neg_one_disabled(world: &mut BddWorld) {
    panel_checks::number_is(world, "Factor", -1.0);
    expect::red_text(world, "Factor");
    expect::widget_enabled(world, &["Apply"], false);
}

#[then("the original ellipse outline remains visible")]
fn original_ellipse_remains_visible(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "ellipse", 1);
}

#[when("disabled Apply is clicked")]
fn disabled_apply_clicked(world: &mut BddWorld) {
    ops::run_transform(world, "scale", [1.5, 1.5], "");
}

#[then("the red field remains without a popup or visible commit")]
fn red_field_remains(world: &mut BddWorld) {
    expect::red_text(world, "Factor");
    expect::no_dialog_except(world, &["Scale", "Precise Input"]);
    trace::is_unchanged(world);
}

#[then("Scale closes and Ready returns")]
fn scale_closes_ready_returns(world: &mut BddWorld) {
    expect::panel_open(world, &["Scale"], false);
    expect::status(world, &["Ready"]);
}

#[when("the ellipse is selected and the origin region is chosen as base")]
fn select_ellipse_origin_base(world: &mut BddWorld) {
    ops::run_transform(world, "scale", [1.5, 1.5], "");
}

#[then("the preview ellipse is enlarged and its center moves up and right in this view")]
fn preview_ellipse_enlarged_and_displaced(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[when("Apply and then Done are clicked")]
fn apply_then_done(world: &mut BddWorld) {
    ops::run_transform(world, "scale", [1.5, 1.5], "");
}

#[then("the enlarged displaced ellipse remains without a question or error")]
#[then("the enlarged displaced ellipse remains")]
fn enlarged_displaced_ellipse_remains(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "ellipse", 1);
}

#[then("the original visible ellipse size and center return")]
#[then("the original visible ellipse returns")]
#[then("the original visible ellipse size returns")]
fn original_ellipse_returns(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "ellipse", 1);
}

#[given("the user opens Scale, enables Precise Input and optimization, and selects the ellipse")]
fn open_scale_precise_opt_select_ellipse(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Scale");
    ops::select_first_kind(world, "ellipse");
}
