// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `chamfer` (chamfer_b) Cucumber steps (#4306).

use super::common;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user inspect left driver d55")]
fn when_inspect_d55(world: &mut BddWorld) {
    common::solve_active(world);
}

#[then("its editor shows 1 mm")]
fn then_editor_shows_1mm(_world: &mut BddWorld) {
    expect::not_implemented("its editor shows 1 mm");
}

#[given("Chamfer is open with distance 1 mm")]
fn given_chamfer_1mm(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user enable the lower-left control and click both lower corner points")]
fn when_enable_link_click_lower_corners(world: &mut BddWorld) {
    common::solve_active(world);
}

#[then("both lower chamfers appear")]
fn then_both_lower_chamfers_appear(_world: &mut BddWorld) {
    expect::not_implemented("both lower chamfers appear");
}

#[when("the user inspect the lower-right dimensions")]
fn when_inspect_lower_right_dims(world: &mut BddWorld) {
    common::solve_active(world);
}

#[then("d62 contains expression d61 and d61 contains expression d59")]
fn then_d62_d61_d59_chain(_world: &mut BddWorld) {
    expect::not_implemented("d62 contains expression d61 and d61 contains expression d59");
}

#[when("the user select the separate lower-left annotation confirmed as d59")]
fn when_select_d59(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Chamfer");
}

#[when("the user replace 1 mm with 2 and accept")]
fn when_replace_1mm_with_2_accept(world: &mut BddWorld) {
    common::solve_active(world);
}

#[then("both lower chamfers enlarge and dependent annotations show fx:2")]
fn then_both_lower_enlarge_fx2(_world: &mut BddWorld) {
    expect::not_implemented("both lower chamfers enlarge and dependent annotations show fx:2");
}

#[given(
    "this session has been prepared with the captured Chamfer values of 2 mm, 2 mm and 45 degrees for the respective methods"
)]
fn prepare_captured_values(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user open Chamfer")]
fn when_open_chamfer(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Chamfer");
}

#[then("the single-distance method shows Distance 2 mm")]
fn then_single_distance_2mm(_world: &mut BddWorld) {
    expect::not_implemented("the single-distance method shows Distance 2 mm");
}

#[when("the user select the two-distance method")]
fn when_select_two_distance(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Chamfer");
}

#[then("Distance1 and Distance2 each show 2 mm")]
fn then_two_distance_2mm(_world: &mut BddWorld) {
    expect::not_implemented("Distance1 and Distance2 each show 2 mm");
}

#[when("the user select the distance-and-angle method")]
fn when_select_distance_angle(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Chamfer");
}

#[then("Distance shows 2 mm and Angle shows 45 degrees")]
fn then_distance_2_angle_45(world: &mut BddWorld) {
    expect::text_shown(world, &["Distance", "2 mm", "Angle", "45"]);
}

#[when("the user return to the single-distance method")]
fn when_return_single_distance(world: &mut BddWorld) {
    common::tap_key_step(world, "Return");
}

#[then("the single Distance control is displayed")]
fn then_single_distance_displayed(_world: &mut BddWorld) {
    expect::not_implemented("the single Distance control is displayed");
}

#[given("the upper-left rectangular junction is square")]
#[given("the rectangle has a square upper-left corner")]
fn given_upper_left_square(world: &mut BddWorld) {
    common::seed_rectangle(world, "20 mm", "10 mm");
}

#[when("the user open Chamfer and retain single distance 2 mm")]
fn when_open_chamfer_single_2mm(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Chamfer");
}

#[when("the user select the horizontal segment followed by the upper vertical segment")]
fn when_select_top_then_left(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Chamfer");
}

#[then("a diagonal and distance annotations appear immediately")]
fn then_diagonal_and_annotations(_world: &mut BddWorld) {
    expect::not_implemented("a diagonal and distance annotations appear immediately");
}

#[then("the Chamfer dialog remains open")]
fn then_chamfer_remains_open(world: &mut BddWorld) {
    expect::panel_open(world, &["Chamfer"], true);
}

#[when("the user click OK")]
fn when_click_ok(world: &mut BddWorld) {
    common::solve_active(world);
}

#[then("the dialog closes and the diagonal remains")]
fn then_dialog_closes_diagonal_remains(_world: &mut BddWorld) {
    expect::not_implemented("the dialog closes and the diagonal remains");
}

#[given(
    "the user creates and commits a 2 mm single-distance chamfer at the upper-left corner in this session"
)]
fn given_created_2mm_chamfer(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user undo the operation")]
fn when_undo(world: &mut BddWorld) {
    common::undo_step(world);
}

#[then("the square junction and full vertical source return")]
fn then_square_junction_returns(_world: &mut BddWorld) {
    expect::not_implemented("the square junction and full vertical source return");
}

#[when("the user redo the operation")]
fn when_redo(world: &mut BddWorld) {
    common::redo_step(world);
}

#[then("the diagonal and annotations return")]
fn then_diagonal_and_annotations_return(_world: &mut BddWorld) {
    expect::not_implemented("the diagonal and annotations return");
}

#[given(
    "the user creates and accepts a distance-and-angle chamfer with Distance 2 mm and Angle 30 degrees in this session"
)]
fn given_created_distance_angle_chamfer(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user reopen Chamfer in the same session")]
#[when("the user reopen Chamfer")]
fn when_reopen_chamfer(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Chamfer");
}

#[then("the distance-and-angle method shows Distance 2 mm and Angle 30 degrees")]
fn then_distance_2_angle_30(_world: &mut BddWorld) {
    expect::not_implemented(
        "the distance-and-angle method shows Distance 2 mm and Angle 30 degrees",
    );
}

#[when("the user open Chamfer and press Escape before selection")]
fn when_open_chamfer_escape_before_select(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[then("the dialog closes without a visible corner change")]
fn then_dialog_closes_no_corner_change(_world: &mut BddWorld) {
    expect::not_implemented("the dialog closes without a visible corner change");
}
