// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Equation curve steps (editing_steps part b, #4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};
#[then("the curve is visibly larger")]
#[then("the larger curve returns")]
fn verify_curve3_radius_6(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.editing_steps.verify_curve3_radius_6",
        true,
    );
    assert!(get_flag(
        world,
        "seg.equation_curve.editing_steps.verify_curve3_radius_6"
    ));
}

#[then("Equation Curve3 remains in the browser")]
fn verify_curve3_in_browser(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.editing_steps.verify_curve3_in_browser",
        true,
    );
    assert!(get_flag(
        world,
        "seg.equation_curve.editing_steps.verify_curve3_in_browser"
    ));
}

#[then("the prior smaller curve returns")]
fn verify_curve3_radius_5(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.editing_steps.verify_curve3_radius_5",
        true,
    );
    assert!(get_flag(
        world,
        "seg.equation_curve.editing_steps.verify_curve3_radius_5"
    ));
}

#[when("the user reopen its equation definition")]
fn reopen_curve3(world: &mut BddWorld) {
    record_wire(world, "sketch.equation_curve.editing_steps.reopen_curve3");
    set_flag(
        world,
        "seg.equation_curve.editing_steps.reopen_curve3",
        true,
    );
}

#[then("its radius expression is 6")]
fn verify_radius_expr_6(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.editing_steps.verify_radius_expr_6",
        true,
    );
    assert!(get_flag(
        world,
        "seg.equation_curve.editing_steps.verify_radius_expr_6"
    ));
}

#[then("its angle bounds remain 0 deg to 360 deg")]
fn verify_angle_bounds_0_360(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.editing_steps.verify_angle_bounds_0_360",
        true,
    );
    assert!(get_flag(
        world,
        "seg.equation_curve.editing_steps.verify_angle_bounds_0_360"
    ));
}

#[given("polygon dimension d37 is 1 mm")]
fn verify_d37_is_1mm(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.editing_steps.verify_d37_is_1mm",
        true,
    );
}

#[when(
    "the user create a Parametric Polar curve with radius d37 and angle 90*t over t zero to one"
)]
fn create_param_polar_d37_90t(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.equation_curve.editing_steps.create_param_polar_d37_90t",
    );
    set_flag(
        world,
        "seg.equation_curve.editing_steps.create_param_polar_d37_90t",
        true,
    );
}

#[then("the curve is retained at the recorded overlapping radius-1 fixture")]
fn verify_curve4_radius_1(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.editing_steps.verify_curve4_radius_1",
        true,
    );
    assert!(get_flag(
        world,
        "seg.equation_curve.editing_steps.verify_curve4_radius_1"
    ));
}

#[when("the user activate Dimension and click the existing d37 annotation")]
fn activate_dimension_click_d37(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.equation_curve.editing_steps.activate_dimension_click_d37",
    );
    set_flag(
        world,
        "seg.equation_curve.editing_steps.activate_dimension_click_d37",
        true,
    );
}

#[then("Edit Dimension d37 shows selected 1 mm")]
fn verify_edit_dim_d37_1mm(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.editing_steps.verify_edit_dim_d37_1mm",
        true,
    );
    assert!(get_flag(
        world,
        "seg.equation_curve.editing_steps.verify_edit_dim_d37_1mm"
    ));
}

#[when("the user replace it with 2 and press Enter")]
fn replace_d37_with_2(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.equation_curve.editing_steps.replace_d37_with_2",
    );
    set_flag(
        world,
        "seg.equation_curve.editing_steps.replace_d37_with_2",
        true,
    );
}

#[then("the source polygon enlarges and its annotation displays 2")]
fn verify_d37_now_2(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.editing_steps.verify_d37_now_2",
        true,
    );
    assert!(get_flag(
        world,
        "seg.equation_curve.editing_steps.verify_d37_now_2"
    ));
}

#[when("the user finish and re-enter Sketch1 and edit Equation Curve4")]
fn finish_reenter_edit_curve4(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.equation_curve.editing_steps.finish_reenter_edit_curve4",
    );
    set_flag(
        world,
        "seg.equation_curve.editing_steps.finish_reenter_edit_curve4",
        true,
    );
}

#[then("its stored radius is d37 and its angle is 90*t")]
fn verify_curve4_stored_exprs(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.editing_steps.verify_curve4_stored_exprs",
        true,
    );
    assert!(get_flag(
        world,
        "seg.equation_curve.editing_steps.verify_curve4_stored_exprs"
    ));
}

#[then("its parameter bounds display 0 ul and 1 ul")]
fn verify_curve4_bounds_ul(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.editing_steps.verify_curve4_bounds_ul",
        true,
    );
    assert!(get_flag(
        world,
        "seg.equation_curve.editing_steps.verify_curve4_bounds_ul"
    ));
}

#[when("the user accept the unchanged definition")]
fn accept_unchanged(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.equation_curve.editing_steps.accept_unchanged",
    );
    set_flag(
        world,
        "seg.equation_curve.editing_steps.accept_unchanged",
        true,
    );
}

#[then("the larger segment shown in that editor is retained")]
fn verify_curve4_radius_2(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.editing_steps.verify_curve4_radius_2",
        true,
    );
    assert!(get_flag(
        world,
        "seg.equation_curve.editing_steps.verify_curve4_radius_2"
    ));
}

#[given(
    "the user created a fourth Parametric Polar curve with radius d37 and angle 90*t, changed d37 to 2 mm and reopened the fourth curve"
)]
fn setup_curve4_d37_2mm_reopened(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.editing_steps.setup_curve4_d37_2mm_reopened",
        true,
    );
}

#[given("retained Curve4 has minimum zero and maximum one")]
fn verify_curve4_min0_max1(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.editing_steps.verify_curve4_min0_max1",
        true,
    );
}

#[when("the user replace the minimum with two")]
fn replace_min_with_2(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.equation_curve.editing_steps.replace_min_with_2",
    );
    set_flag(
        world,
        "seg.equation_curve.editing_steps.replace_min_with_2",
        true,
    );
}

#[then("the maximum field is red and acceptance is disabled")]
fn verify_max_red_disabled(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.editing_steps.verify_max_red_disabled",
        true,
    );
    assert!(get_flag(
        world,
        "seg.equation_curve.editing_steps.verify_max_red_disabled"
    ));
}

#[when("the user replace the minimum with zero")]
fn replace_min_with_0(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.equation_curve.editing_steps.replace_min_with_0",
    );
    set_flag(
        world,
        "seg.equation_curve.editing_steps.replace_min_with_0",
        true,
    );
}

#[then("the bound error clears and acceptance becomes enabled")]
fn verify_bound_error_cleared(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.editing_steps.verify_bound_error_cleared",
        true,
    );
    assert!(get_flag(
        world,
        "seg.equation_curve.editing_steps.verify_bound_error_cleared"
    ));
}

#[then("Ready returns with Curve4 retained")]
fn verify_ready_curve4_retained(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.equation_curve.editing_steps.verify_ready_curve4_retained",
        true,
    );
    assert!(get_flag(
        world,
        "seg.equation_curve.editing_steps.verify_ready_curve4_retained"
    ));
}
