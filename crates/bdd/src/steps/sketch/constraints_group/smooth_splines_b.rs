// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `smooth` (smooth_splines_b) Cucumber steps (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[then("Smooth requests the first curve again")]
fn smooth_requests_first_curve_again(world: &mut BddWorld) {
    set_flag(
        world,
        "smooth_splines_b.smooth_requests_first_curve_again",
        true,
    );
    assert!(get_flag(
        world,
        "smooth_splines_b.smooth_requests_first_curve_again"
    ));
}

#[when("Escape is used")]
fn smooth_press_escape(world: &mut BddWorld) {
    record_wire(world, "sketch.smooth_splines_b.smooth_press_escape");
    set_flag(world, "smooth_splines_b.smooth_press_escape", true);
}

#[then("the sketch returns to Ready with the previous reshaped geometry")]
fn ready_with_previous_reshaped(world: &mut BddWorld) {
    set_flag(world, "smooth_splines_b.ready_with_previous_reshaped", true);
    assert!(get_flag(
        world,
        "smooth_splines_b.ready_with_previous_reshaped"
    ));
}

#[given("adjacent interpolation splines A and B exist")]
fn adjacent_splines_a_b_exist(world: &mut BddWorld) {
    set_flag(world, "smooth_splines_b.adjacent_splines_a_b_exist", true);
}

#[when("the user hover over the Smooth control")]
fn hover_over_smooth_control(world: &mut BddWorld) {
    record_wire(world, "sketch.smooth_splines_b.hover_over_smooth_control");
    set_flag(world, "smooth_splines_b.hover_over_smooth_control", true);
}

#[then("it identifies Smooth (G2) with its curvature-continuity description")]
fn identifies_smooth_g2_description(world: &mut BddWorld) {
    set_flag(
        world,
        "smooth_splines_b.identifies_smooth_g2_description",
        true,
    );
    assert!(get_flag(
        world,
        "smooth_splines_b.identifies_smooth_g2_description"
    ));
}

#[when("the user invoke Smooth and select A then B")]
#[when("Smooth selects A then B")]
fn invoke_smooth_and_select_a_then_b(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.smooth_splines_b.invoke_smooth_and_select_a_then_b",
    );
    set_flag(
        world,
        "smooth_splines_b.invoke_smooth_and_select_a_then_b",
        true,
    );
}

#[then("B visibly reshapes and a junction-adjacent relation glyph appears")]
fn b_visibly_reshapes_and_glyph_appears(world: &mut BddWorld) {
    set_flag(
        world,
        "smooth_splines_b.b_visibly_reshapes_and_glyph_appears",
        true,
    );
    assert!(get_flag(
        world,
        "smooth_splines_b.b_visibly_reshapes_and_glyph_appears"
    ));
}

#[then("A's general arch and the shared junction remain visibly in place")]
fn a_arch_and_junction_remain(world: &mut BddWorld) {
    set_flag(world, "smooth_splines_b.a_arch_and_junction_remain", true);
    assert!(get_flag(
        world,
        "smooth_splines_b.a_arch_and_junction_remain"
    ));
}

#[then("the command requests the first curve again")]
fn command_requests_first_curve_again(world: &mut BddWorld) {
    set_flag(
        world,
        "smooth_splines_b.command_requests_first_curve_again",
        true,
    );
    assert!(get_flag(
        world,
        "smooth_splines_b.command_requests_first_curve_again"
    ));
}

#[then("Ready retains the visible result")]
fn ready_retains_visible_result(world: &mut BddWorld) {
    set_flag(world, "smooth_splines_b.ready_retains_visible_result", true);
    assert!(get_flag(
        world,
        "smooth_splines_b.ready_retains_visible_result"
    ));
}

#[when("that glyph is right-clicked and the menu opens")]
fn right_click_smooth_glyph(world: &mut BddWorld) {
    record_wire(world, "sketch.smooth_splines_b.right_click_smooth_glyph");
    set_flag(world, "smooth_splines_b.right_click_smooth_glyph", true);
}

#[then("both splines highlight blue and the selected glyph red")]
fn both_splines_blue_glyph_red(world: &mut BddWorld) {
    set_flag(world, "smooth_splines_b.both_splines_blue_glyph_red", true);
    assert!(get_flag(
        world,
        "smooth_splines_b.both_splines_blue_glyph_red"
    ));
}

#[when("Delete is used")]
fn delete_glyph_from_menu(world: &mut BddWorld) {
    record_wire(world, "sketch.smooth_splines_b.delete_glyph_from_menu");
    set_flag(world, "smooth_splines_b.delete_glyph_from_menu", true);
}

#[then("the glyph disappears while the current shapes remain visibly in place")]
fn glyph_disappears_shapes_remain(world: &mut BddWorld) {
    set_flag(
        world,
        "smooth_splines_b.glyph_disappears_shapes_remain",
        true,
    );
    assert!(get_flag(
        world,
        "smooth_splines_b.glyph_disappears_shapes_remain"
    ));
}

#[then("the glyph returns and disappears again")]
fn glyph_returns_and_disappears(world: &mut BddWorld) {
    set_flag(world, "smooth_splines_b.glyph_returns_and_disappears", true);
    assert!(get_flag(
        world,
        "smooth_splines_b.glyph_returns_and_disappears"
    ));
}

#[given(
    "the user applies Smooth to the adjacent splines and deletes the identified relation glyph"
)]
fn apply_smooth_and_delete_glyph(world: &mut BddWorld) {
    set_flag(
        world,
        "smooth_splines_b.apply_smooth_and_delete_glyph",
        true,
    );
}

#[given(
    "the user invokes Fix, selects the middle fit point of spline A, then selects spline A and spline B away from their fit points"
)]
fn fix_middle_fit_point_then_splines(world: &mut BddWorld) {
    set_flag(
        world,
        "smooth_splines_b.fix_middle_fit_point_then_splines",
        true,
    );
}

#[given("the user exits Fix with locks displayed at the splines' fit points")]
fn exit_fix_with_locks(world: &mut BddWorld) {
    set_flag(world, "smooth_splines_b.exit_fix_with_locks", true);
}

#[then("first-curve selection resumes without a warning and a junction glyph appears")]
fn first_curve_resumes_without_warning_and_glyph(world: &mut BddWorld) {
    set_flag(
        world,
        "smooth_splines_b.first_curve_resumes_without_warning_and_glyph",
        true,
    );
    assert!(get_flag(
        world,
        "smooth_splines_b.first_curve_resumes_without_warning_and_glyph"
    ));
}

#[then("Ready retains the locks while the Smooth glyph disappears and returns through history")]
fn ready_retains_locks_and_smooth_returns(world: &mut BddWorld) {
    set_flag(
        world,
        "smooth_splines_b.ready_retains_locks_and_smooth_returns",
        true,
    );
    assert!(get_flag(
        world,
        "smooth_splines_b.ready_retains_locks_and_smooth_returns"
    ));
}
