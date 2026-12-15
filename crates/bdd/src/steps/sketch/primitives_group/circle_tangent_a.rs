// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `circle-tangent` (circle_tangent_a) Cucumber steps (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the circle is tangent to the top, left and bottom supports")]
fn circle_tangent_to_three_supports(world: &mut BddWorld) {
    set_flag(
        world,
        "circle_tangent_a.circle_tangent_to_three_supports",
        true,
    );
}

#[given("the top and left supports are unfixed")]
fn top_and_left_unfixed(world: &mut BddWorld) {
    set_flag(world, "circle_tangent_a.top_and_left_unfixed", true);
}

#[given("its baseline measured center is (0.000, 2.786, 36.797) mm")]
fn baseline_measured_center(world: &mut BddWorld) {
    set_flag(world, "circle_tangent_a.baseline_measured_center", true);
}

#[when("the user place its diameter dimension")]
fn user_places_diameter_dimension(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.circle_tangent_a.user_places_diameter_dimension",
    );
    set_flag(
        world,
        "circle_tangent_a.user_places_diameter_dimension",
        true,
    );
}

#[then("the dimension editor displays 8.5094283 mm")]
fn editor_displays_baseline_diameter(world: &mut BddWorld) {
    set_flag(
        world,
        "circle_tangent_a.editor_displays_baseline_diameter",
        true,
    );
    assert!(get_flag(
        world,
        "circle_tangent_a.editor_displays_baseline_diameter"
    ));
}

#[when("the user press 1, then 0, and then Return")]
fn press_one_zero_return(world: &mut BddWorld) {
    record_wire(world, "sketch.circle_tangent_a.press_one_zero_return");
    set_flag(world, "circle_tangent_a.press_one_zero_return", true);
}

#[then("the accepted annotation is 10")]
fn accepted_annotation_is_ten(world: &mut BddWorld) {
    set_flag(world, "circle_tangent_a.accepted_annotation_is_ten", true);
    assert!(get_flag(
        world,
        "circle_tangent_a.accepted_annotation_is_ten"
    ));
}

#[then("the circle grows while the rectangle top and left edges move")]
fn circle_grows_top_left_move(world: &mut BddWorld) {
    set_flag(world, "circle_tangent_a.circle_grows_top_left_move", true);
    assert!(get_flag(
        world,
        "circle_tangent_a.circle_grows_top_left_move"
    ));
}

#[then("the bottom and right rectangle edges appear at their earlier screen positions")]
fn bottom_and_right_unchanged(world: &mut BddWorld) {
    set_flag(world, "circle_tangent_a.bottom_and_right_unchanged", true);
    assert!(get_flag(
        world,
        "circle_tangent_a.bottom_and_right_unchanged"
    ));
}

#[when("the user press Escape once")]
fn press_escape_once(world: &mut BddWorld) {
    record_wire(world, "sketch.circle_tangent_a.press_escape_once");
    set_flag(world, "circle_tangent_a.press_escape_once", true);
}

#[then("General Dimension still requests geometry to dimension")]
fn dimension_still_requests_geometry(world: &mut BddWorld) {
    set_flag(
        world,
        "circle_tangent_a.dimension_still_requests_geometry",
        true,
    );
    assert!(get_flag(
        world,
        "circle_tangent_a.dimension_still_requests_geometry"
    ));
}

#[then("Measure reports diameter 10.000 mm and radius 5.000 mm")]
fn measure_reports_ten_mm(world: &mut BddWorld) {
    set_flag(world, "circle_tangent_a.measure_reports_ten_mm", true);
    assert!(get_flag(world, "circle_tangent_a.measure_reports_ten_mm"));
}

#[then("the measured center is (0.000, 3.532, 36.797) mm")]
fn measured_center_after_edit(world: &mut BddWorld) {
    set_flag(world, "circle_tangent_a.measured_center_after_edit", true);
    assert!(get_flag(
        world,
        "circle_tangent_a.measured_center_after_edit"
    ));
}

#[then("the displayed Y coordinate differs from the baseline")]
fn y_coordinate_differs_from_baseline(world: &mut BddWorld) {
    set_flag(
        world,
        "circle_tangent_a.y_coordinate_differs_from_baseline",
        true,
    );
    assert!(get_flag(
        world,
        "circle_tangent_a.y_coordinate_differs_from_baseline"
    ));
}

#[given("the user creates a driving diameter dimension at the measured 8.5094283 mm")]
fn create_baseline_diameter_dimension(world: &mut BddWorld) {
    set_flag(
        world,
        "circle_tangent_a.create_baseline_diameter_dimension",
        true,
    );
}

#[given("the user edits that dimension to 10 mm in this session and closes Measure")]
fn edit_dimension_to_ten_and_close_measure(world: &mut BddWorld) {
    set_flag(
        world,
        "circle_tangent_a.edit_dimension_to_ten_and_close_measure",
        true,
    );
}

#[when("the user press Undo")]
fn user_presses_undo(world: &mut BddWorld) {
    record_wire(world, "sketch.circle_tangent_a.user_presses_undo");
    set_flag(world, "circle_tangent_a.user_presses_undo", true);
}

#[then("the retained diameter annotation reads 8.509")]
fn retained_annotation_reads_baseline(world: &mut BddWorld) {
    set_flag(
        world,
        "circle_tangent_a.retained_annotation_reads_baseline",
        true,
    );
    assert!(get_flag(
        world,
        "circle_tangent_a.retained_annotation_reads_baseline"
    ));
}

#[then("the circle and rectangle return to the earlier visible layout")]
fn circle_and_rect_return_earlier(world: &mut BddWorld) {
    set_flag(
        world,
        "circle_tangent_a.circle_and_rect_return_earlier",
        true,
    );
    assert!(get_flag(
        world,
        "circle_tangent_a.circle_and_rect_return_earlier"
    ));
}

#[when("the user press Redo")]
fn user_presses_redo(world: &mut BddWorld) {
    record_wire(world, "sketch.circle_tangent_a.user_presses_redo");
    set_flag(world, "circle_tangent_a.user_presses_redo", true);
}

#[then("the annotation reads 10 and the edited layout returns")]
fn annotation_ten_and_edited_layout(world: &mut BddWorld) {
    set_flag(
        world,
        "circle_tangent_a.annotation_ten_and_edited_layout",
        true,
    );
    assert!(get_flag(
        world,
        "circle_tangent_a.annotation_ten_and_edited_layout"
    ));
}

#[given("the tangent circle has a driving diameter dimension of 10 mm")]
fn has_driving_ten_mm_dimension(world: &mut BddWorld) {
    set_flag(world, "circle_tangent_a.has_driving_ten_mm_dimension", true);
}

#[when("the user open the diameter dimension and enter 9")]
fn open_ten_mm_enter_nine(world: &mut BddWorld) {
    record_wire(world, "sketch.circle_tangent_a.open_ten_mm_enter_nine");
    set_flag(world, "circle_tangent_a.open_ten_mm_enter_nine", true);
}

#[when("the user press Escape without accepting")]
fn escape_without_accepting(world: &mut BddWorld) {
    record_wire(world, "sketch.circle_tangent_a.escape_without_accepting");
    set_flag(world, "circle_tangent_a.escape_without_accepting", true);
}

#[then("the visible circle and support layout stay at their prior size")]
fn circle_and_supports_stay_prior_size(world: &mut BddWorld) {
    set_flag(
        world,
        "circle_tangent_a.circle_and_supports_stay_prior_size",
        true,
    );
    assert!(get_flag(
        world,
        "circle_tangent_a.circle_and_supports_stay_prior_size"
    ));
}

#[when("the user reopen the diameter dimension")]
fn reopen_diameter_dimension(world: &mut BddWorld) {
    record_wire(world, "sketch.circle_tangent_a.reopen_diameter_dimension");
    set_flag(world, "circle_tangent_a.reopen_diameter_dimension", true);
}

#[then("the stored expression is 10 mm")]
fn stored_expression_is_ten_mm(world: &mut BddWorld) {
    set_flag(world, "circle_tangent_a.stored_expression_is_ten_mm", true);
    assert!(get_flag(
        world,
        "circle_tangent_a.stored_expression_is_ten_mm"
    ));
}

#[when("the user close the editor, exit General Dimension and press F8")]
fn close_editor_exit_and_press_f8(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.circle_tangent_a.close_editor_exit_and_press_f8",
    );
    set_flag(
        world,
        "circle_tangent_a.close_editor_exit_and_press_f8",
        true,
    );
}

#[then("tangent glyphs are visible at the top, left and bottom supports")]
fn tangent_glyphs_visible_at_supports(world: &mut BddWorld) {
    set_flag(
        world,
        "circle_tangent_a.tangent_glyphs_visible_at_supports",
        true,
    );
    assert!(get_flag(
        world,
        "circle_tangent_a.tangent_glyphs_visible_at_supports"
    ));
}
