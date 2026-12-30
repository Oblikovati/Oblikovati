// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `concentric` (concentric_core_b) Cucumber steps (#4306).

use super::concentric_tool::{self, CONCENTRIC, MARKS};
use super::{common, relation_flow, relation_tool};
use crate::steps::sketch::dimensions_group::round_tool;
use crate::steps::sketch::pick::{self, Target};
use crate::steps::sketch::{measure_tool, relation_checks, trace};
use crate::world::BddWorld;
use cucumber::{then, when};

const CIRCLES: [&str; 2] = ["circle", "circle"];

#[when("the user invoke Concentric and select only the first circle edge")]
fn concentric_select_only_first_circle(world: &mut BddWorld) {
    let [first, _] = common::circle_pair(world);
    relation_tool::select(world, CONCENTRIC, &[first]);
}

#[then("the command requests its second arc, circle, or ellipse")]
fn expect_second_curve_prompt(world: &mut BddWorld) {
    relation_tool::asks_second(world);
}

#[then("the first circle is highlighted blue")]
fn expect_first_circle_highlighted(world: &mut BddWorld) {
    let [first, second] = common::circle_pair(world);
    pick::hover(world, Target::Empty);
    pick::target_has_selection_color(world, first, true);
    pick::target_has_selection_color(world, second, false);
}

#[then("both circles remain at their separate original locations")]
fn expect_circles_at_original_locations(world: &mut BddWorld) {
    trace::is_unchanged(world);
    concentric_tool::are_separate(world, CIRCLES);
}

#[when("the user invoke Concentric again and select the first then second circle edge")]
#[when("the user invoke Concentric and select the first then second circle edge")]
fn concentric_select_first_then_second_circle(world: &mut BddWorld) {
    let circles = common::circle_pair(world);
    relation_flow::relate(world, CONCENTRIC, &circles);
}

#[then("the first circle moves to the second circle center and relation glyphs appear")]
fn expect_first_moves_to_second_with_glyphs(world: &mut BddWorld) {
    concentric_tool::first_came_to_second(world, CIRCLES);
    relation_flow::marks_are(world, CONCENTRIC, MARKS);
}

#[then("the command requests the first curve for another relation")]
fn expect_first_curve_for_another(world: &mut BddWorld) {
    relation_tool::asks_first(world);
}

#[when("the user exit the command and measure both distinct circle edges")]
fn exit_and_measure_both_circles(world: &mut BddWorld) {
    round_tool::leave(world);
    open_measure_pick_circles(world);
}

#[then("their center distance is 0.000 mm")]
fn expect_their_center_distance_zero(world: &mut BddWorld) {
    measure_tool::reports(world, &["Center Distance 0.000 mm"]);
}

#[then("both original diameters and radii are retained")]
fn expect_diameters_and_radii_retained(world: &mut BddWorld) {
    relation_checks::keeps_radii(world);
    measure_tool::reports(
        world,
        &[
            "Diameter 4.095 mm",
            "Radius 2.048 mm",
            "Diameter 4.413 mm",
            "Radius 2.207 mm",
        ],
    );
}

#[then("the unequal-radius curves have minimum distance 0.159 mm")]
fn expect_unequal_min_distance(world: &mut BddWorld) {
    measure_tool::reports(world, &["Minimum Distance 0.159 mm"]);
}

#[when("the user exit the command")]
fn exit_concentric_command(world: &mut BddWorld) {
    round_tool::leave(world);
}

#[then("the first circle shares the second circle center")]
fn expect_first_shares_second_center(world: &mut BddWorld) {
    concentric_tool::first_came_to_second(world, CIRCLES);
}

#[when("the user press Control Z once")]
fn press_ctrl_z_once(world: &mut BddWorld) {
    common::undo_step(world);
    relation_flow::has(world, CONCENTRIC, 0);
}

#[when("the user open Measure and select both circle edges")]
#[when("the user reopen Measure and select both circle edges")]
fn open_measure_pick_circles(world: &mut BddWorld) {
    let circles = common::circle_pair(world);
    measure_tool::select(world, &circles);
}

#[then("Measure reports center distance 15.198 mm")]
fn expect_center_distance_15198(world: &mut BddWorld) {
    measure_tool::reports(world, &["Center Distance 15.198 mm"]);
}

#[then("the first center is (0.000, -36.678, -3.569) mm")]
fn expect_first_center_separated(world: &mut BddWorld) {
    measure_tool::first_center_is(world, "(0.000, -36.678, -3.569) mm");
}

#[when("the user close Measure and press Control Y once")]
fn close_measure_and_redo(world: &mut BddWorld) {
    measure_tool::close(world);
    common::redo_step(world);
    relation_flow::has(world, CONCENTRIC, 1);
}

#[then("Measure reports center distance 0.000 mm and curve distance 0.159 mm")]
fn expect_zero_center_and_curve_distance(world: &mut BddWorld) {
    let rows = ["Center Distance 0.000 mm", "Minimum Distance 0.159 mm"];
    measure_tool::reports(world, &rows);
}

#[then("the diameters 4.095 mm and 4.413 mm remain unchanged")]
fn expect_diameters_unchanged(world: &mut BddWorld) {
    measure_tool::reports(world, &["Diameter 4.095 mm", "Diameter 4.413 mm"]);
    relation_checks::diameters_are(world, [4.095, 4.413]);
}
