// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch scale (ellipse_steps part a) (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("Scale opens with Precise Input on and optimization off")]
fn scale_opens_precise_on_opt_off(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.PreciseInput");
}

#[when("optimization is enabled and the ellipse is selected")]
fn enable_opt_and_select_ellipse(world: &mut BddWorld) {
    ops::run_transform(world, "scale", [1.5, 1.5], "");
}

#[then("Scale advances to Base Point and displays its precise X/Y toolbar")]
fn advances_to_base_point_and_precise(_world: &mut BddWorld) {
    expect::not_implemented("Scale advances to Base Point and displays its precise X/Y toolbar");
}

#[then("Scale Factor stays blank and Apply stays disabled")]
fn factor_blank_apply_disabled(_world: &mut BddWorld) {
    expect::not_implemented("Scale Factor stays blank and Apply stays disabled");
}

#[when("Escape is pressed before accepting a base point")]
fn escape_before_base_point(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then("Scale and its toolbar close and Ready returns")]
fn scale_and_toolbar_close_ready(_world: &mut BddWorld) {
    expect::not_implemented("Scale and its toolbar close and Ready returns");
}

#[then("the ellipse retains its prior visible location")]
fn ellipse_retains_location(_world: &mut BddWorld) {
    expect::not_implemented("the ellipse retains its prior visible location");
}

#[given("Scale has Precise Input and optimized selection enabled")]
fn scale_precise_and_opt_enabled(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the ellipse and its visible center are selected")]
fn select_ellipse_and_center(world: &mut BddWorld) {
    ops::run_transform(world, "scale", [1.5, 1.5], "");
}

#[then("the initial factor is selected zero and the ellipse outline is absent in preview")]
fn initial_factor_zero_ellipse_absent_in_preview(_world: &mut BddWorld) {
    expect::not_implemented(
        "the initial factor is selected zero and the ellipse outline is absent in preview",
    );
}

#[when("1 is entered")]
fn enter_1(world: &mut BddWorld) {
    ops::run_transform(world, "scale", [1.5, 1.5], "");
}

#[then("the ellipse preview appears at its original visible size and position")]
fn ellipse_preview_original(_world: &mut BddWorld) {
    expect::not_implemented(
        "the ellipse preview appears at its original visible size and position",
    );
}

#[then("no question or error appears")]
fn no_question_or_error(_world: &mut BddWorld) {
    expect::not_implemented("no question or error appears");
}

#[then("the factor clears and Apply becomes disabled while Scale stays open")]
fn factor_clears_apply_disabled_scale_open(_world: &mut BddWorld) {
    expect::not_implemented("the factor clears and Apply becomes disabled while Scale stays open");
}

#[then("Ready returns with the ellipse visible")]
fn ready_returns_ellipse_visible(_world: &mut BddWorld) {
    expect::not_implemented("Ready returns with the ellipse visible");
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
fn factor_red_neg_one_disabled(_world: &mut BddWorld) {
    expect::not_implemented("Scale Factor shows red negative one and Apply is disabled");
}

#[then("the original ellipse outline remains visible")]
fn original_ellipse_remains_visible(_world: &mut BddWorld) {
    expect::not_implemented("the original ellipse outline remains visible");
}

#[when("disabled Apply is clicked")]
fn disabled_apply_clicked(world: &mut BddWorld) {
    ops::run_transform(world, "scale", [1.5, 1.5], "");
}

#[then("the red field remains without a popup or visible commit")]
fn red_field_remains(_world: &mut BddWorld) {
    expect::not_implemented("the red field remains without a popup or visible commit");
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
fn preview_ellipse_enlarged_and_displaced(_world: &mut BddWorld) {
    expect::not_implemented(
        "the preview ellipse is enlarged and its center moves up and right in this view",
    );
}

#[when("Apply and then Done are clicked")]
fn apply_then_done(world: &mut BddWorld) {
    ops::run_transform(world, "scale", [1.5, 1.5], "");
}

#[then("the enlarged displaced ellipse remains without a question or error")]
#[then("the enlarged displaced ellipse remains")]
fn enlarged_displaced_ellipse_remains(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the original visible ellipse size and center return")]
#[then("the original visible ellipse returns")]
#[then("the original visible ellipse size returns")]
fn original_ellipse_returns(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[given("the user opens Scale, enables Precise Input and optimization, and selects the ellipse")]
fn open_scale_precise_opt_select_ellipse(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.PreciseInput");
}
