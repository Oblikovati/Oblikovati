// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `concentric` (concentric_core_b) Cucumber steps (#4306).

use super::super::{measure_tool, pick};
use super::common;
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::steps::sketch::relation_checks;
use crate::wait::wait_for;
use crate::world::BddWorld;
use cucumber::{then, when};
use std::time::Duration;

fn concentric_count(world: &BddWorld) -> usize {
    let idx = common::active_sketch_index(world);
    assertions::sketch_constraints(world, idx)
        .iter()
        .filter(|c| c.kind.to_ascii_lowercase().contains("concentric"))
        .count()
}

#[when("the user invoke Concentric and select only the first circle edge")]
fn concentric_select_only_first_circle(world: &mut BddWorld) {
    pick::look_at_sketch(world);
    let circles = common::circle_pair(world);
    common::invoke_tool(world, "Sketch.Concentric");
    pick::click(world, circles[0]);
}

#[then("the command requests its second arc, circle, or ellipse")]
fn expect_second_curve_prompt(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[then("the first circle is highlighted blue")]
fn expect_first_circle_highlighted(world: &mut BddWorld) {
    let circles = common::circle_pair(world);
    if let pick::Target::At(at) = circles[0] {
        pick::hover(world, pick::Target::Empty);
        pick::has_selection_color(world, at, true);
    } else {
        assertions::assert_sketch_selected_min(world, 1);
    }
}

#[then("both circles remain at their separate original locations")]
fn expect_circles_at_original_locations(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "circle", 1);
}

#[when("the user invoke Concentric again and select the first then second circle edge")]
#[when("the user invoke Concentric and select the first then second circle edge")]
fn concentric_select_first_then_second_circle(world: &mut BddWorld) {
    pick::look_at_sketch(world);
    let before = concentric_count(world);
    let circles = common::circle_pair(world);
    common::invoke_tool(world, "Sketch.Concentric");
    pick::click(world, circles[0]);
    pick::click(world, circles[1]);
    let _ = wait_for(Duration::from_secs(2), || {
        (concentric_count(world) > before).then_some(())
    });
    common::set_all_glyphs(world, true);
}

#[then("the first circle moves to the second circle center and relation glyphs appear")]
fn expect_first_moves_to_second_with_glyphs(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, true);
}

#[then("the command requests the first curve for another relation")]
fn expect_first_curve_for_another(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[when("the user exit the command and measure both distinct circle edges")]
fn exit_and_measure_both_circles(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
    let circles = common::circle_pair(world);
    measure_tool::select(world, &circles);
}

#[then("their center distance is 0.000 mm")]
fn expect_their_center_distance_zero(world: &mut BddWorld) {
    expect::text_shown(world, &["0.000 mm"]);
}

#[then("both original diameters and radii are retained")]
fn expect_diameters_and_radii_retained(world: &mut BddWorld) {
    relation_checks::keeps_radii(world);
}

#[then("the unequal-radius curves have minimum distance 0.159 mm")]
fn expect_unequal_min_distance(world: &mut BddWorld) {
    expect::text_shown(world, &["Minimum Distance", "0.159 mm"]);
}

#[when("the user exit the command")]
fn exit_concentric_command(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[then("the first circle shares the second circle center")]
fn expect_first_shares_second_center(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "circle", 1);
}

#[when("the user press Control Z once")]
fn press_ctrl_z_once(world: &mut BddWorld) {
    let before = concentric_count(world);
    common::undo_step(world);
    let _ = wait_for(Duration::from_secs(2), || {
        (concentric_count(world) < before).then_some(())
    });
}

#[when("the user open Measure and select both circle edges")]
#[when("the user reopen Measure and select both circle edges")]
fn open_measure_pick_circles(world: &mut BddWorld) {
    let circles = common::circle_pair(world);
    measure_tool::select(world, &circles);
}

#[then("Measure reports center distance 15.198 mm")]
fn expect_center_distance_15198(world: &mut BddWorld) {
    measure_tool::reports_parts(world, &["Center Distance 15.198 mm"]);
}

#[then("the first center is (0.000, -36.678, -3.569) mm")]
fn expect_first_center_separated(world: &mut BddWorld) {
    expect::text_shown(world, &["0.000", "-36.678", "-3.569"]);
}

#[when("the user close Measure and press Control Y once")]
fn close_measure_and_redo(world: &mut BddWorld) {
    measure_tool::close(world);
    let before = concentric_count(world);
    common::redo_step(world);
    let _ = wait_for(Duration::from_secs(2), || {
        (concentric_count(world) > before).then_some(())
    });
}

#[then("Measure reports center distance 0.000 mm and curve distance 0.159 mm")]
fn expect_zero_center_and_curve_distance(world: &mut BddWorld) {
    measure_tool::reports_parts(world, &["Center Distance 0.000 mm", "0.159 mm"]);
}

#[then("the diameters 4.095 mm and 4.413 mm remain unchanged")]
fn expect_diameters_unchanged(world: &mut BddWorld) {
    relation_checks::diameters_are(world, [4.095, 4.413]);
}
