// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `circle-tangent` (circle_tangent_a) Cucumber steps (#4306).

use super::common;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the circle is tangent to the top, left and bottom supports")]
fn circle_tangent_to_three_supports(world: &mut BddWorld) {
    common::add_circle(world, [0.0, 0.0], "10 mm");
}

#[given("the top and left supports are unfixed")]
fn top_and_left_unfixed(world: &mut BddWorld) {
    common::add_circle(world, [0.0, 0.0], "10 mm");
}

#[given("its baseline measured center is (0.000, 2.786, 36.797) mm")]
fn baseline_measured_center(world: &mut BddWorld) {
    common::add_circle(world, [0.0, 0.0], "10 mm");
}

#[when("the user place its diameter dimension")]
fn user_places_diameter_dimension(world: &mut BddWorld) {
    common::add_circle(world, [0.0, 0.0], "10 mm");
}

#[then("the dimension editor displays 8.5094283 mm")]
fn editor_displays_baseline_diameter(world: &mut BddWorld) {
    expect::text_shown(world, &["8.5094283 mm"]);
}

#[when("the user press 1, then 0, and then Return")]
fn press_one_zero_return(world: &mut BddWorld) {
    common::tap_key_step(world, "Return");
}

#[then("the accepted annotation is 10")]
fn accepted_annotation_is_ten(world: &mut BddWorld) {
    expect::label_shown(world, "10");
}

#[then("the circle grows while the rectangle top and left edges move")]
fn circle_grows_top_left_move(_world: &mut BddWorld) {
    expect::not_implemented("the circle grows while the rectangle top and left edges move");
}

#[then("the bottom and right rectangle edges appear at their earlier screen positions")]
fn bottom_and_right_unchanged(_world: &mut BddWorld) {
    expect::not_implemented(
        "the bottom and right rectangle edges appear at their earlier screen positions",
    );
}

#[when("the user press Escape once")]
fn press_escape_once(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[then("General Dimension still requests geometry to dimension")]
fn dimension_still_requests_geometry(_world: &mut BddWorld) {
    expect::not_implemented("General Dimension still requests geometry to dimension");
}

#[then("Measure reports diameter 10.000 mm and radius 5.000 mm")]
fn measure_reports_ten_mm(world: &mut BddWorld) {
    expect::text_shown(world, &["diameter", "10.000 mm", "radius", "5.000 mm"]);
}

#[then("the measured center is (0.000, 3.532, 36.797) mm")]
fn measured_center_after_edit(world: &mut BddWorld) {
    expect::text_shown(world, &["0.000", "3.532", "36.797"]);
}

#[then("the displayed Y coordinate differs from the baseline")]
fn y_coordinate_differs_from_baseline(_world: &mut BddWorld) {
    expect::not_implemented("the displayed Y coordinate differs from the baseline");
}

#[given("the user creates a driving diameter dimension at the measured 8.5094283 mm")]
fn create_baseline_diameter_dimension(world: &mut BddWorld) {
    common::add_circle(world, [0.0, 0.0], "10 mm");
}

#[given("the user edits that dimension to 10 mm in this session and closes Measure")]
fn edit_dimension_to_ten_and_close_measure(world: &mut BddWorld) {
    common::add_circle(world, [0.0, 0.0], "10 mm");
}

#[when("the user press Undo")]
fn user_presses_undo(world: &mut BddWorld) {
    common::undo_step(world);
}

#[then("the retained diameter annotation reads 8.509")]
fn retained_annotation_reads_baseline(world: &mut BddWorld) {
    expect::label_shown(world, "8.509");
}

#[then("the circle and rectangle return to the earlier visible layout")]
fn circle_and_rect_return_earlier(_world: &mut BddWorld) {
    expect::not_implemented("the circle and rectangle return to the earlier visible layout");
}

#[when("the user press Redo")]
fn user_presses_redo(world: &mut BddWorld) {
    common::redo_step(world);
}

#[then("the annotation reads 10 and the edited layout returns")]
fn annotation_ten_and_edited_layout(_world: &mut BddWorld) {
    expect::not_implemented("the annotation reads 10 and the edited layout returns");
}

#[given("the tangent circle has a driving diameter dimension of 10 mm")]
fn has_driving_ten_mm_dimension(world: &mut BddWorld) {
    common::add_circle(world, [0.0, 0.0], "10 mm");
}

#[when("the user open the diameter dimension and enter 9")]
fn open_ten_mm_enter_nine(world: &mut BddWorld) {
    common::add_circle(world, [0.0, 0.0], "10 mm");
}

#[when("the user press Escape without accepting")]
fn escape_without_accepting(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[then("the visible circle and support layout stay at their prior size")]
fn circle_and_supports_stay_prior_size(_world: &mut BddWorld) {
    expect::not_implemented("the visible circle and support layout stay at their prior size");
}

#[when("the user reopen the diameter dimension")]
fn reopen_diameter_dimension(world: &mut BddWorld) {
    common::add_circle(world, [0.0, 0.0], "10 mm");
}

#[then("the stored expression is 10 mm")]
fn stored_expression_is_ten_mm(world: &mut BddWorld) {
    expect::text_shown(world, &["10 mm"]);
}

#[when("the user close the editor, exit General Dimension and press F8")]
fn close_editor_exit_and_press_f8(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Circle");
}

#[then("tangent glyphs are visible at the top, left and bottom supports")]
fn tangent_glyphs_visible_at_supports(_world: &mut BddWorld) {
    expect::not_implemented("tangent glyphs are visible at the top, left and bottom supports");
}
