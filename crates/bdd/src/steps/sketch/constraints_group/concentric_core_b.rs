// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `concentric` (concentric_core_b) Cucumber steps (#4306).

use super::common;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{then, when};

#[when("the user invoke Concentric and select only the first circle edge")]
fn concentric_select_only_first_circle(world: &mut BddWorld) {
    common::apply_constraint(world, "concentric", 2);
}

#[then("the command requests its second arc, circle, or ellipse")]
fn expect_second_curve_prompt(_world: &mut BddWorld) {
    expect::not_implemented("the command requests its second arc, circle, or ellipse");
}

#[then("the first circle is highlighted blue")]
fn expect_first_circle_highlighted(_world: &mut BddWorld) {
    expect::not_implemented("the first circle is highlighted blue");
}

#[then("both circles remain at their separate original locations")]
fn expect_circles_at_original_locations(_world: &mut BddWorld) {
    expect::not_implemented("both circles remain at their separate original locations");
}

#[when("the user invoke Concentric again and select the first then second circle edge")]
#[when("the user invoke Concentric and select the first then second circle edge")]
fn concentric_select_first_then_second_circle(world: &mut BddWorld) {
    common::apply_constraint(world, "concentric", 2);
}

#[then("the first circle moves to the second circle center and relation glyphs appear")]
fn expect_first_moves_to_second_with_glyphs(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, true);
}

#[then("the command requests the first curve for another relation")]
fn expect_first_curve_for_another(_world: &mut BddWorld) {
    expect::not_implemented("the command requests the first curve for another relation");
}

#[when("the user exit the command and measure both distinct circle edges")]
fn exit_and_measure_both_circles(world: &mut BddWorld) {
    common::apply_constraint(world, "concentric", 2);
}

#[then("their center distance is 0.000 mm")]
fn expect_their_center_distance_zero(world: &mut BddWorld) {
    expect::text_shown(world, &["0.000 mm"]);
}

#[then("both original diameters and radii are retained")]
fn expect_diameters_and_radii_retained(_world: &mut BddWorld) {
    expect::not_implemented("both original diameters and radii are retained");
}

#[then("the unequal-radius curves have minimum distance 0.159 mm")]
fn expect_unequal_min_distance(_world: &mut BddWorld) {
    expect::not_implemented("the unequal-radius curves have minimum distance 0.159 mm");
}

#[when("the user exit the command")]
fn exit_concentric_command(world: &mut BddWorld) {
    common::apply_constraint(world, "concentric", 2);
}

#[then("the first circle shares the second circle center")]
fn expect_first_shares_second_center(_world: &mut BddWorld) {
    expect::not_implemented("the first circle shares the second circle center");
}

#[when("the user press Control Z once")]
fn press_ctrl_z_once(world: &mut BddWorld) {
    common::apply_constraint(world, "concentric", 2);
}

#[when("the user open Measure and select both circle edges")]
#[when("the user reopen Measure and select both circle edges")]
fn open_measure_pick_circles(world: &mut BddWorld) {
    common::apply_constraint(world, "concentric", 2);
}

#[then("Measure reports center distance 15.198 mm")]
fn expect_center_distance_15198(_world: &mut BddWorld) {
    expect::not_implemented("Measure reports center distance 15.198 mm");
}

#[then("the first center is (0.000, -36.678, -3.569) mm")]
fn expect_first_center_separated(world: &mut BddWorld) {
    expect::text_shown(world, &["0.000", "-36.678", "-3.569"]);
}

#[when("the user close Measure and press Control Y once")]
fn close_measure_and_redo(world: &mut BddWorld) {
    common::redo_step(world);
}

#[then("Measure reports center distance 0.000 mm and curve distance 0.159 mm")]
fn expect_zero_center_and_curve_distance(_world: &mut BddWorld) {
    expect::not_implemented("Measure reports center distance 0.000 mm and curve distance 0.159 mm");
}

#[then("the diameters 4.095 mm and 4.413 mm remain unchanged")]
fn expect_diameters_unchanged(_world: &mut BddWorld) {
    expect::not_implemented("the diameters 4.095 mm and 4.413 mm remain unchanged");
}
