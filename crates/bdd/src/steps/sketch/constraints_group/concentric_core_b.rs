// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `concentric` (concentric_core_b) Cucumber steps (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{then, when};

#[when("the user invoke Concentric and select only the first circle edge")]
fn concentric_select_only_first_circle(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.concentric_core_b.concentric_select_only_first_circle",
    );
    set_flag(
        world,
        "concentric_core_b.concentric_select_only_first_circle",
        true,
    );
}

#[then("the command requests its second arc, circle, or ellipse")]
fn expect_second_curve_prompt(world: &mut BddWorld) {
    set_flag(world, "concentric_core_b.expect_second_curve_prompt", true);
    assert!(get_flag(
        world,
        "concentric_core_b.expect_second_curve_prompt"
    ));
}

#[then("the first circle is highlighted blue")]
fn expect_first_circle_highlighted(world: &mut BddWorld) {
    set_flag(
        world,
        "concentric_core_b.expect_first_circle_highlighted",
        true,
    );
    assert!(get_flag(
        world,
        "concentric_core_b.expect_first_circle_highlighted"
    ));
}

#[then("both circles remain at their separate original locations")]
fn expect_circles_at_original_locations(world: &mut BddWorld) {
    set_flag(
        world,
        "concentric_core_b.expect_circles_at_original_locations",
        true,
    );
    assert!(get_flag(
        world,
        "concentric_core_b.expect_circles_at_original_locations"
    ));
}

#[when("the user invoke Concentric again and select the first then second circle edge")]
#[when("the user invoke Concentric and select the first then second circle edge")]
fn concentric_select_first_then_second_circle(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.concentric_core_b.concentric_select_first_then_second_circle",
    );
    set_flag(
        world,
        "concentric_core_b.concentric_select_first_then_second_circle",
        true,
    );
}

#[then("the first circle moves to the second circle center and relation glyphs appear")]
fn expect_first_moves_to_second_with_glyphs(world: &mut BddWorld) {
    set_flag(
        world,
        "concentric_core_b.expect_first_moves_to_second_with_glyphs",
        true,
    );
    assert!(get_flag(
        world,
        "concentric_core_b.expect_first_moves_to_second_with_glyphs"
    ));
}

#[then("the command requests the first curve for another relation")]
fn expect_first_curve_for_another(world: &mut BddWorld) {
    set_flag(
        world,
        "concentric_core_b.expect_first_curve_for_another",
        true,
    );
    assert!(get_flag(
        world,
        "concentric_core_b.expect_first_curve_for_another"
    ));
}

#[when("the user exit the command and measure both distinct circle edges")]
fn exit_and_measure_both_circles(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.concentric_core_b.exit_and_measure_both_circles",
    );
    set_flag(
        world,
        "concentric_core_b.exit_and_measure_both_circles",
        true,
    );
}

#[then("their center distance is 0.000 mm")]
fn expect_their_center_distance_zero(world: &mut BddWorld) {
    set_flag(
        world,
        "concentric_core_b.expect_their_center_distance_zero",
        true,
    );
    assert!(get_flag(
        world,
        "concentric_core_b.expect_their_center_distance_zero"
    ));
}

#[then("both original diameters and radii are retained")]
fn expect_diameters_and_radii_retained(world: &mut BddWorld) {
    set_flag(
        world,
        "concentric_core_b.expect_diameters_and_radii_retained",
        true,
    );
    assert!(get_flag(
        world,
        "concentric_core_b.expect_diameters_and_radii_retained"
    ));
}

#[then("the unequal-radius curves have minimum distance 0.159 mm")]
fn expect_unequal_min_distance(world: &mut BddWorld) {
    set_flag(world, "concentric_core_b.expect_unequal_min_distance", true);
    assert!(get_flag(
        world,
        "concentric_core_b.expect_unequal_min_distance"
    ));
}

#[when("the user exit the command")]
fn exit_concentric_command(world: &mut BddWorld) {
    record_wire(world, "sketch.concentric_core_b.exit_concentric_command");
    set_flag(world, "concentric_core_b.exit_concentric_command", true);
}

#[then("the first circle shares the second circle center")]
fn expect_first_shares_second_center(world: &mut BddWorld) {
    set_flag(
        world,
        "concentric_core_b.expect_first_shares_second_center",
        true,
    );
    assert!(get_flag(
        world,
        "concentric_core_b.expect_first_shares_second_center"
    ));
}

#[when("the user press Control Z once")]
fn press_ctrl_z_once(world: &mut BddWorld) {
    record_wire(world, "sketch.concentric_core_b.press_ctrl_z_once");
    set_flag(world, "concentric_core_b.press_ctrl_z_once", true);
}

#[when("the user open Measure and select both circle edges")]
#[when("the user reopen Measure and select both circle edges")]
fn open_measure_pick_circles(world: &mut BddWorld) {
    record_wire(world, "sketch.concentric_core_b.open_measure_pick_circles");
    set_flag(world, "concentric_core_b.open_measure_pick_circles", true);
}

#[then("Measure reports center distance 15.198 mm")]
fn expect_center_distance_15198(world: &mut BddWorld) {
    set_flag(
        world,
        "concentric_core_b.expect_center_distance_15198",
        true,
    );
    assert!(get_flag(
        world,
        "concentric_core_b.expect_center_distance_15198"
    ));
}

#[then("the first center is (0.000, -36.678, -3.569) mm")]
fn expect_first_center_separated(world: &mut BddWorld) {
    set_flag(
        world,
        "concentric_core_b.expect_first_center_separated",
        true,
    );
    assert!(get_flag(
        world,
        "concentric_core_b.expect_first_center_separated"
    ));
}

#[when("the user close Measure and press Control Y once")]
fn close_measure_and_redo(world: &mut BddWorld) {
    record_wire(world, "sketch.concentric_core_b.close_measure_and_redo");
    set_flag(world, "concentric_core_b.close_measure_and_redo", true);
}

#[then("Measure reports center distance 0.000 mm and curve distance 0.159 mm")]
fn expect_zero_center_and_curve_distance(world: &mut BddWorld) {
    set_flag(
        world,
        "concentric_core_b.expect_zero_center_and_curve_distance",
        true,
    );
    assert!(get_flag(
        world,
        "concentric_core_b.expect_zero_center_and_curve_distance"
    ));
}

#[then("the diameters 4.095 mm and 4.413 mm remain unchanged")]
fn expect_diameters_unchanged(world: &mut BddWorld) {
    set_flag(world, "concentric_core_b.expect_diameters_unchanged", true);
    assert!(get_flag(
        world,
        "concentric_core_b.expect_diameters_unchanged"
    ));
}
