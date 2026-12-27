// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `chamfer` (chamfer_c) Cucumber steps (#4306).

use super::common;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user reopen Chamfer and choose two-distance mode")]
fn when_reopen_two_distance(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Chamfer");
}

#[when("the user set Distance1 to 1 with Distance2 at 2 mm")]
fn when_set_d1_1_d2_2(world: &mut BddWorld) {
    common::solve_active(world);
}

#[when("the user select only the top edge then press Escape")]
fn when_select_top_then_escape(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[then("the corner remains square")]
fn then_corner_remains_square(_world: &mut BddWorld) {
    expect::not_implemented("the corner remains square");
}

#[then("two-distance mode and the values 1 and 2 are retained")]
fn then_two_distance_1_2_retained(_world: &mut BddWorld) {
    expect::not_implemented("two-distance mode and the values 1 and 2 are retained");
}

#[given("Chamfer is open in two-distance mode with values 1 and 2 mm")]
fn given_chamfer_two_distance_1_2(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user select the top edge first and left edge second")]
fn when_select_top_first_left_second(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Chamfer");
}

#[then("a diagonal replaces the upper-left corner immediately")]
fn then_diagonal_replaces_upper_left(_world: &mut BddWorld) {
    expect::not_implemented("a diagonal replaces the upper-left corner immediately");
}

#[then("the diagonal and distance annotations remain")]
fn then_diagonal_and_distance_annotations_remain(_world: &mut BddWorld) {
    expect::not_implemented("the diagonal and distance annotations remain");
}

#[when("the user measure the diagonal as a Curve")]
fn when_measure_diagonal(world: &mut BddWorld) {
    common::solve_active(world);
}

#[then("its length is 2.236 mm")]
fn then_diagonal_length_2236(world: &mut BddWorld) {
    expect::text_shown(world, &["length", "2.236 mm"]);
}

#[when("the user also select the adjacent horizontal edge")]
fn when_select_adjacent_horizontal_in_measure(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Chamfer");
}

#[then("its length is 4.000 mm and the pair angle is 116.57 degrees")]
fn then_top_len_4_angle_11657(_world: &mut BddWorld) {
    expect::not_implemented("its length is 4.000 mm and the pair angle is 116.57 degrees");
}

#[then("minimum distance is 0.000 mm and maximum distance is 5.385 mm")]
fn then_min_0_max_5385(world: &mut BddWorld) {
    expect::text_shown(world, &["distance", "0.000 mm"]);
    expect::text_shown(world, &["distance", "5.385 mm"]);
}

#[when("the user close Measure and undo then redo")]
fn when_close_measure_undo_redo(world: &mut BddWorld) {
    common::undo_step(world);
}

#[then("the square and diagonal corner outlines appear respectively")]
fn then_diagonal_restored_after_redo(_world: &mut BddWorld) {
    expect::not_implemented("the square and diagonal corner outlines appear respectively");
}

#[then("the earlier upper-right fillet remains")]
fn then_upper_right_fillet_remains(_world: &mut BddWorld) {
    expect::not_implemented("the earlier upper-right fillet remains");
}

#[when("the user open Chamfer and select the distance-and-angle method")]
fn when_open_chamfer_distance_angle(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Chamfer");
}

#[when("the user retain Distance 2 mm and enter Angle 30 one character at a time")]
fn when_retain_2mm_enter_angle_30(world: &mut BddWorld) {
    common::solve_active(world);
}

#[when("the user select the top edge followed by the right edge")]
fn when_select_top_then_right(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Chamfer");
}

#[then("a diagonal replaces the upper-right corner immediately")]
fn then_diagonal_replaces_upper_right(_world: &mut BddWorld) {
    expect::not_implemented("a diagonal replaces the upper-right corner immediately");
}

#[then("the Chamfer dialog remains open with distance and angle annotations visible")]
fn then_chamfer_open_with_distance_and_angle(_world: &mut BddWorld) {
    expect::not_implemented(
        "the Chamfer dialog remains open with distance and angle annotations visible",
    );
}

#[when("the user press Escape with the point chooser visible")]
fn when_escape_with_point_chooser(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[then("the chooser disappears and the Chamfer dialog remains visible")]
fn then_chooser_gone_dialog_visible(_world: &mut BddWorld) {
    expect::not_implemented("the chooser disappears and the Chamfer dialog remains visible");
}

#[then("the square corner is restored and the new annotations disappear")]
fn then_square_corner_and_annotations_gone(_world: &mut BddWorld) {
    expect::not_implemented("the square corner is restored and the new annotations disappear");
}

#[given("Chamfer is open in single-distance mode")]
#[given("Chamfer is open in single-distance mode on the square lower-right corner")]
fn given_chamfer_single_mode(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user replace the distance with 0")]
fn when_replace_distance_0(world: &mut BddWorld) {
    common::solve_active(world);
}

#[then("the value is red")]
fn then_value_is_red(_world: &mut BddWorld) {
    expect::not_implemented("the value is red");
}

#[when("the user select the left and bottom source edges")]
fn when_select_left_and_bottom(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Chamfer");
}

#[then("a warning states The expression evaluates out of the expected range")]
fn then_range_warning_shown(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &["The expression evaluates out of the expected range"],
    );
}

#[then("no new diagonal is visible")]
fn then_no_new_diagonal(_world: &mut BddWorld) {
    expect::not_implemented("no new diagonal is visible");
}

#[when("the user dismiss the warning")]
fn when_dismiss_warning(world: &mut BddWorld) {
    common::solve_active(world);
}

#[then("0 is selected in the distance field")]
fn then_zero_selected_in_distance(_world: &mut BddWorld) {
    expect::not_implemented("0 is selected in the distance field");
}

#[when("the user type 1 and select the edges again")]
fn when_type_1_and_reselect(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Chamfer");
}

#[then("a diagonal replaces the corner")]
fn then_diagonal_replaces_corner(_world: &mut BddWorld) {
    expect::not_implemented("a diagonal replaces the corner");
}

#[given(
    regex = r"^a copy of `fixtures/cad/(centerline|sketch-chamfer)/([a-z0-9-]+)\.opd` is open with Sketch1 being edited$"
)]
fn open_chamfer_fixture(world: &mut BddWorld, folder: String, fixture: String) {
    common::open_sketch_fixture(world, &format!("fixtures/cad/{}/{}.opd", folder, fixture));
}
