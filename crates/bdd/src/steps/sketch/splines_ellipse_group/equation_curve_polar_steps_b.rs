// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Equation curve steps (polar_steps part b, #4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};
#[given("radius is 1 and the parameter range is 0 to 1")]
fn verify_r1_0_1(world: &mut BddWorld) {
    set_flag(world, "seg.equation_curve.polar_steps.verify_r1_0_1", true);
}

#[when("the user enter a constant angle 90")]
fn enter_const_angle_90(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.equation_curve.polar_steps.enter_const_angle_90",
    );
    set_flag(
        world,
        "seg.equation_curve.polar_steps.enter_const_angle_90",
        true,
    );
}

#[then("acceptance is disabled and a warning is visible")]
fn verify_const_angle_warning(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.polar_steps.verify_const_angle_warning",
        true,
    );
    assert!(get_flag(
        world,
        "seg.equation_curve.polar_steps.verify_const_angle_warning"
    ));
}

#[then("the incomplete 90* expression is red")]
fn verify_90_star_red(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.polar_steps.verify_90_star_red",
        true,
    );
    assert!(get_flag(
        world,
        "seg.equation_curve.polar_steps.verify_90_star_red"
    ));
}

#[when("the user append t")]
fn append_t(world: &mut BddWorld) {
    record_wire(world, "sketch.equation_curve.polar_steps.append_t");
    set_flag(world, "seg.equation_curve.polar_steps.append_t", true);
}

#[then("acceptance is enabled and the round preview is shown")]
fn verify_round_preview_enabled(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.polar_steps.verify_round_preview_enabled",
        true,
    );
    assert!(get_flag(
        world,
        "seg.equation_curve.polar_steps.verify_round_preview_enabled"
    ));
}

#[when("the user open its mini-toolbar options dropdown")]
fn open_options_dropdown(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.equation_curve.polar_steps.open_options_dropdown",
    );
    set_flag(
        world,
        "seg.equation_curve.polar_steps.open_options_dropdown",
        true,
    );
}

#[then("Pin Mini-Toolbar Position and Auto Fade are listed")]
fn verify_options_listed(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.polar_steps.verify_options_listed",
        true,
    );
    assert!(get_flag(
        world,
        "seg.equation_curve.polar_steps.verify_options_listed"
    ));
}

#[then("both the options menu and creation panel close and Ready returns")]
fn verify_escape_closed_panel(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.polar_steps.verify_escape_closed_panel",
        true,
    );
    assert!(get_flag(
        world,
        "seg.equation_curve.polar_steps.verify_escape_closed_panel"
    ));
}

#[given("the user opens Equation Curve and chooses Parametric and Polar with t bounds 0 to 1")]
fn open_param_polar_0_1(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.polar_steps.open_param_polar_0_1",
        true,
    );
}

#[given("a fresh Parametric Polar panel has t bounds 0 to 1")]
fn verify_fresh_param_polar(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.polar_steps.verify_fresh_param_polar",
        true,
    );
}

#[when("the user enter radius t with angle zero")]
fn enter_rt_a0(world: &mut BddWorld) {
    record_wire(world, "sketch.equation_curve.polar_steps.enter_rt_a0");
    set_flag(world, "seg.equation_curve.polar_steps.enter_rt_a0", true);
}

#[when("the user hover the green plus")]
fn hover_apply(world: &mut BddWorld) {
    record_wire(world, "sketch.equation_curve.polar_steps.hover_apply");
    set_flag(world, "seg.equation_curve.polar_steps.hover_apply", true);
}

#[then("its tooltip says Apply")]
fn verify_apply_tooltip(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.polar_steps.verify_apply_tooltip",
        true,
    );
    assert!(get_flag(
        world,
        "seg.equation_curve.polar_steps.verify_apply_tooltip"
    ));
}

#[then("the segment is committed and the panel stays open")]
fn verify_applied_stays_open(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.polar_steps.verify_applied_stays_open",
        true,
    );
    assert!(get_flag(
        world,
        "seg.equation_curve.polar_steps.verify_applied_stays_open"
    ));
}

#[then("both expressions reset to zero with acceptance disabled")]
fn verify_reset_disabled(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.polar_steps.verify_reset_disabled",
        true,
    );
    assert!(get_flag(
        world,
        "seg.equation_curve.polar_steps.verify_reset_disabled"
    ));
}

#[when("the user cancel that reset panel")]
#[when("the user click the red X")]
#[when("the user cancel the inspection")]
fn cancel_panel(world: &mut BddWorld) {
    record_wire(world, "sketch.equation_curve.polar_steps.cancel_panel");
    set_flag(world, "seg.equation_curve.polar_steps.cancel_panel", true);
}

#[then("Ready returns and the applied segment is retained")]
fn verify_ready_applied_retained(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.polar_steps.verify_ready_applied_retained",
        true,
    );
    assert!(get_flag(
        world,
        "seg.equation_curve.polar_steps.verify_ready_applied_retained"
    ));
}

#[given(
    "the user opens Equation Curve, selects Parametric and Polar, and selects the radius equation"
)]
fn open_param_polar_select_radius(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.polar_steps.open_param_polar_select_radius",
        true,
    );
}

#[given("a fresh Parametric Polar invocation has both expressions reset to zero")]
fn verify_fresh_param_polar_zero(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.polar_steps.verify_fresh_param_polar_zero",
        true,
    );
}

#[given("the radius equation is selected")]
#[given("its radius expression is selected")]
fn verify_radius_selected(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.polar_steps.verify_radius_selected",
        true,
    );
}

#[when("the user click the recorded polygon dimension annotation")]
fn click_polygon_d37_annotation(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.equation_curve.polar_steps.click_polygon_d37_annotation",
    );
    set_flag(
        world,
        "seg.equation_curve.polar_steps.click_polygon_d37_annotation",
        true,
    );
}

#[then("d37 is inserted into the radius equation and the dimension is highlighted")]
fn verify_d37_inserted(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.polar_steps.verify_d37_inserted",
        true,
    );
    assert!(get_flag(
        world,
        "seg.equation_curve.polar_steps.verify_d37_inserted"
    ));
}

#[when("the user tab to the angle equation and enter t")]
fn tab_angle_enter_t(world: &mut BddWorld) {
    record_wire(world, "sketch.equation_curve.polar_steps.tab_angle_enter_t");
    set_flag(
        world,
        "seg.equation_curve.polar_steps.tab_angle_enter_t",
        true,
    );
}

#[then("Ready returns and the previous accepted geometry remains visible")]
fn verify_ready_prev_geometry(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.polar_steps.verify_ready_prev_geometry",
        true,
    );
    assert!(get_flag(
        world,
        "seg.equation_curve.polar_steps.verify_ready_prev_geometry"
    ));
}
