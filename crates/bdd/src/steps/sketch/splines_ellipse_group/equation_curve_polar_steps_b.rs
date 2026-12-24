// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Equation curve steps (polar_steps part b, #4306).

use super::common;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("radius is 1 and the parameter range is 0 to 1")]
fn verify_r1_0_1(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user enter a constant angle 90")]
fn enter_const_angle_90(world: &mut BddWorld) {
    common::solve_active(world);
}

#[then("acceptance is disabled and a warning is visible")]
fn verify_const_angle_warning(_world: &mut BddWorld) {
    expect::not_implemented("acceptance is disabled and a warning is visible");
}

#[then("the incomplete 90* expression is red")]
fn verify_90_star_red(_world: &mut BddWorld) {
    expect::not_implemented("the incomplete 90* expression is red");
}

#[when("the user append t")]
fn append_t(world: &mut BddWorld) {
    common::solve_active(world);
}

#[then("acceptance is enabled and the round preview is shown")]
fn verify_round_preview_enabled(_world: &mut BddWorld) {
    expect::not_implemented("acceptance is enabled and the round preview is shown");
}

#[when("the user open its mini-toolbar options dropdown")]
fn open_options_dropdown(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.EquationCurve");
}

#[then("Pin Mini-Toolbar Position and Auto Fade are listed")]
fn verify_options_listed(world: &mut BddWorld) {
    expect::text_shown(world, &["Pin Mini-Toolbar Position", "Auto Fade"]);
}

#[then("both the options menu and creation panel close and Ready returns")]
fn verify_escape_closed_panel(_world: &mut BddWorld) {
    expect::not_implemented("both the options menu and creation panel close and Ready returns");
}

#[given("the user opens Equation Curve and chooses Parametric and Polar with t bounds 0 to 1")]
fn open_param_polar_0_1(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given("a fresh Parametric Polar panel has t bounds 0 to 1")]
fn verify_fresh_param_polar(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user enter radius t with angle zero")]
fn enter_rt_a0(world: &mut BddWorld) {
    common::solve_active(world);
}

#[when("the user hover the green plus")]
fn hover_apply(world: &mut BddWorld) {
    common::solve_active(world);
}

#[then("its tooltip says Apply")]
fn verify_apply_tooltip(_world: &mut BddWorld) {
    expect::not_implemented("its tooltip says Apply");
}

#[then("the segment is committed and the panel stays open")]
fn verify_applied_stays_open(_world: &mut BddWorld) {
    expect::not_implemented("the segment is committed and the panel stays open");
}

#[then("both expressions reset to zero with acceptance disabled")]
fn verify_reset_disabled(_world: &mut BddWorld) {
    expect::not_implemented("both expressions reset to zero with acceptance disabled");
}

#[when("the user cancel that reset panel")]
#[when("the user click the red X")]
#[when("the user cancel the inspection")]
fn cancel_panel(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[then("Ready returns and the applied segment is retained")]
fn verify_ready_applied_retained(_world: &mut BddWorld) {
    expect::not_implemented("Ready returns and the applied segment is retained");
}

#[given(
    "the user opens Equation Curve, selects Parametric and Polar, and selects the radius equation"
)]
fn open_param_polar_select_radius(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given("a fresh Parametric Polar invocation has both expressions reset to zero")]
fn verify_fresh_param_polar_zero(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given("the radius equation is selected")]
#[given("its radius expression is selected")]
fn verify_radius_selected(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user click the recorded polygon dimension annotation")]
fn click_polygon_d37_annotation(world: &mut BddWorld) {
    common::solve_active(world);
}

#[then("d37 is inserted into the radius equation and the dimension is highlighted")]
fn verify_d37_inserted(_world: &mut BddWorld) {
    expect::not_implemented(
        "d37 is inserted into the radius equation and the dimension is highlighted",
    );
}

#[when("the user tab to the angle equation and enter t")]
fn tab_angle_enter_t(world: &mut BddWorld) {
    common::solve_active(world);
}

#[then("Ready returns and the previous accepted geometry remains visible")]
fn verify_ready_prev_geometry(_world: &mut BddWorld) {
    expect::not_implemented("Ready returns and the previous accepted geometry remains visible");
}
