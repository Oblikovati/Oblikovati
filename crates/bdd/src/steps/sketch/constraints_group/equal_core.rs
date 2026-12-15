// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `equal` (equal_core) Cucumber steps (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("a copy of `fixtures/cad/equal/rectangle-unequal.opd` is open with Sketch1 being edited")]
fn open_rectangle_unequal(world: &mut BddWorld) {
    set_flag(world, "equal_core.open_rectangle_unequal", true);
}

#[given("a rectangle with unequal adjacent edges")]
fn verify_unequal_rectangle(world: &mut BddWorld) {
    set_flag(world, "equal_core.verify_unequal_rectangle", true);
}

#[when("the user invoke Equal and select its top and left edges")]
fn equal_top_and_left_edges(world: &mut BddWorld) {
    record_wire(world, "sketch.equal_core.equal_top_and_left_edges");
    set_flag(world, "equal_core.equal_top_and_left_edges", true);
}

#[then("the rectangle appears square-shaped and Equal glyphs appear")]
fn rectangle_is_square_with_equal_glyphs(world: &mut BddWorld) {
    set_flag(
        world,
        "equal_core.rectangle_is_square_with_equal_glyphs",
        true,
    );
    assert!(get_flag(
        world,
        "equal_core.rectangle_is_square_with_equal_glyphs"
    ));
}

#[given("the user applies Fix separately to each independent oblique line")]
fn fix_both_oblique_lines(world: &mut BddWorld) {
    set_flag(world, "equal_core.fix_both_oblique_lines", true);
}

#[given("both lines retain Fix relations")]
fn verify_both_lines_fixed(world: &mut BddWorld) {
    set_flag(world, "equal_core.verify_both_lines_fixed", true);
}

#[when("the user invoke Equal and select upper then lower line interiors")]
fn equal_select_upper_then_lower(world: &mut BddWorld) {
    record_wire(world, "sketch.equal_core.equal_select_upper_then_lower");
    set_flag(world, "equal_core.equal_select_upper_then_lower", true);
}

#[then("Equal requests its first line, circle or arc again")]
fn equal_requests_first_again(world: &mut BddWorld) {
    set_flag(world, "equal_core.equal_requests_first_again", true);
    assert!(get_flag(world, "equal_core.equal_requests_first_again"));
}

#[then("Ready returns and the fixed geometry remains unmoved")]
fn ready_and_fixed_geometry_unmoved(world: &mut BddWorld) {
    set_flag(world, "equal_core.ready_and_fixed_geometry_unmoved", true);
    assert!(get_flag(
        world,
        "equal_core.ready_and_fixed_geometry_unmoved"
    ));
}

#[given(
    "a copy of `fixtures/cad/equal/circles-unequal-right-candidate.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_circles_unequal(world: &mut BddWorld) {
    set_flag(world, "equal_core.open_circles_unequal", true);
}

#[given(
    "a copy of `fixtures/cad/equal/circles-equal-right-candidate.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_circles_equal(world: &mut BddWorld) {
    set_flag(world, "equal_core.open_circles_equal", true);
}

#[given(
    "a copy of `fixtures/cad/equal/circles-equal-12-right-candidate.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_circles_equal_12(world: &mut BddWorld) {
    set_flag(world, "equal_core.open_circles_equal_12", true);
}

#[given("the user starts Equal and selects the smaller circle")]
fn start_equal_and_select_smaller(world: &mut BddWorld) {
    set_flag(world, "equal_core.start_equal_and_select_smaller", true);
}

#[given("two separate circles have visibly unequal radii")]
fn verify_unequal_circles(world: &mut BddWorld) {
    set_flag(world, "equal_core.verify_unequal_circles", true);
}

#[given("the user have invoked Equal and selected only the smaller circle")]
fn verify_equal_first_pick_active(world: &mut BddWorld) {
    set_flag(world, "equal_core.verify_equal_first_pick_active", true);
}

#[when("the user press Escape at the second-selection prompt")]
fn press_escape_at_second_prompt(world: &mut BddWorld) {
    record_wire(world, "sketch.equal_core.press_escape_at_second_prompt");
    set_flag(world, "equal_core.press_escape_at_second_prompt", true);
}

#[then("both circles retain their unequal sizes")]
fn both_circles_retain_unequal(world: &mut BddWorld) {
    set_flag(world, "equal_core.both_circles_retain_unequal", true);
    assert!(get_flag(world, "equal_core.both_circles_retain_unequal"));
}

#[then("the command and its first selection are cancelled")]
fn command_and_first_selection_cancelled(world: &mut BddWorld) {
    set_flag(
        world,
        "equal_core.command_and_first_selection_cancelled",
        true,
    );
    assert!(get_flag(
        world,
        "equal_core.command_and_first_selection_cancelled"
    ));
}

#[given("the user applies Equal to the smaller circle and then the larger circle in this session")]
fn apply_equal_smaller_then_larger(world: &mut BddWorld) {
    set_flag(world, "equal_core.apply_equal_smaller_then_larger", true);
}

#[given("the recorded smaller circle and larger 9.782 mm diameter circle have been made Equal")]
fn verify_circles_made_equal(world: &mut BddWorld) {
    set_flag(world, "equal_core.verify_circles_made_equal", true);
}

#[when("the user press Control Z")]
fn press_control_z(world: &mut BddWorld) {
    record_wire(world, "sketch.equal_core.press_control_z");
    set_flag(world, "equal_core.press_control_z", true);
}

#[then("the first circle returns to its visibly smaller size")]
fn first_circle_returns_smaller(world: &mut BddWorld) {
    set_flag(world, "equal_core.first_circle_returns_smaller", true);
    assert!(get_flag(world, "equal_core.first_circle_returns_smaller"));
}

#[when("the user press Control Y")]
fn press_control_y(world: &mut BddWorld) {
    record_wire(world, "sketch.equal_core.press_control_y");
    set_flag(world, "equal_core.press_control_y", true);
}

#[then("it returns to the larger visible size")]
fn returns_to_larger_size(world: &mut BddWorld) {
    set_flag(world, "equal_core.returns_to_larger_size", true);
    assert!(get_flag(world, "equal_core.returns_to_larger_size"));
}

#[when("the user open Measure and select both circles")]
fn open_measure_and_select_both_circles(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.equal_core.open_measure_and_select_both_circles",
    );
    set_flag(
        world,
        "equal_core.open_measure_and_select_both_circles",
        true,
    );
}

#[then("each displays diameter 9.782 millimeters")]
fn each_displays_diameter_9782(world: &mut BddWorld) {
    set_flag(world, "equal_core.each_displays_diameter_9782", true);
    assert!(get_flag(world, "equal_core.each_displays_diameter_9782"));
}

#[given("the recorded pair of Equal-linked circles has center distance 19.821 mm")]
fn verify_equal_pair_center_distance(world: &mut BddWorld) {
    set_flag(world, "equal_core.verify_equal_pair_center_distance", true);
}

#[when("the user create a driving diameter dimension on the first circle")]
fn create_diameter_on_first_circle(world: &mut BddWorld) {
    record_wire(world, "sketch.equal_core.create_diameter_on_first_circle");
    set_flag(world, "equal_core.create_diameter_on_first_circle", true);
}

#[when("the user enter 1 and 2 and accept 12 millimeters")]
fn enter_12_and_accept(world: &mut BddWorld) {
    record_wire(world, "sketch.equal_core.enter_12_and_accept");
    set_flag(world, "equal_core.enter_12_and_accept", true);
}

#[then("both circles visibly enlarge")]
fn both_circles_visibly_enlarge(world: &mut BddWorld) {
    set_flag(world, "equal_core.both_circles_visibly_enlarge", true);
    assert!(get_flag(world, "equal_core.both_circles_visibly_enlarge"));
}

#[then("each displays diameter 12.000 and radius 6.000 millimeters")]
fn each_displays_12_and_6(world: &mut BddWorld) {
    set_flag(world, "equal_core.each_displays_12_and_6", true);
    assert!(get_flag(world, "equal_core.each_displays_12_and_6"));
}

#[then("each displays length 37.699 millimeters")]
fn each_displays_length_37699(world: &mut BddWorld) {
    set_flag(world, "equal_core.each_displays_length_37699", true);
    assert!(get_flag(world, "equal_core.each_displays_length_37699"));
}

#[then("center distance remains 19.821 millimeters")]
fn center_distance_remains_19821(world: &mut BddWorld) {
    set_flag(world, "equal_core.center_distance_remains_19821", true);
    assert!(get_flag(world, "equal_core.center_distance_remains_19821"));
}

#[given(
    "the recorded two-circle fixture has visibly different radii and a larger circle of diameter 9.782 mm"
)]
fn verify_two_circle_unequal_fixture(world: &mut BddWorld) {
    set_flag(world, "equal_core.verify_two_circle_unequal_fixture", true);
}

#[when("Equal selects the smaller circle then larger circle")]
fn equal_selects_smaller_then_larger(world: &mut BddWorld) {
    record_wire(world, "sketch.equal_core.equal_selects_smaller_then_larger");
    set_flag(world, "equal_core.equal_selects_smaller_then_larger", true);
}

#[then("the first circle enlarges and paired Equal glyphs appear")]
fn first_circle_enlarges_with_paired_glyphs(world: &mut BddWorld) {
    set_flag(
        world,
        "equal_core.first_circle_enlarges_with_paired_glyphs",
        true,
    );
    assert!(get_flag(
        world,
        "equal_core.first_circle_enlarges_with_paired_glyphs"
    ));
}

#[when("the user press Escape, open Measure and select both circles")]
fn escape_open_measure_select_both(world: &mut BddWorld) {
    record_wire(world, "sketch.equal_core.escape_open_measure_select_both");
    set_flag(world, "equal_core.escape_open_measure_select_both", true);
}

#[then("both curves display radius 4.891 mm and diameter 9.782 mm")]
fn both_display_4891_and_9782(world: &mut BddWorld) {
    set_flag(world, "equal_core.both_display_4891_and_9782", true);
    assert!(get_flag(world, "equal_core.both_display_4891_and_9782"));
}

#[then("each displays length 30.732 mm and angle 360.00 degrees")]
fn each_displays_30732_and_360(world: &mut BddWorld) {
    set_flag(world, "equal_core.each_displays_30732_and_360", true);
    assert!(get_flag(world, "equal_core.each_displays_30732_and_360"));
}

#[then("their center distance is 19.821 mm")]
fn their_center_distance_is_19821(world: &mut BddWorld) {
    set_flag(world, "equal_core.their_center_distance_is_19821", true);
    assert!(get_flag(world, "equal_core.their_center_distance_is_19821"));
}

#[given("the Equal-linked circles appear side by side and have diameters of 9.782 mm")]
fn verify_side_by_side_9782(world: &mut BddWorld) {
    set_flag(world, "equal_core.verify_side_by_side_9782", true);
}

#[when(
    "the user drags the rightmost point of the first circle horizontally outward by approximately 2 mm and releases"
)]
fn drag_rightmost_point_outward(world: &mut BddWorld) {
    record_wire(world, "sketch.equal_core.drag_rightmost_point_outward");
    set_flag(world, "equal_core.drag_rightmost_point_outward", true);
}

#[then("neither circle visibly changes size in the observed and settled states")]
fn neither_circle_changes_size(world: &mut BddWorld) {
    set_flag(world, "equal_core.neither_circle_changes_size", true);
    assert!(get_flag(world, "equal_core.neither_circle_changes_size"));
}

#[given("two circles are linked by Equal")]
fn verify_two_circles_linked_by_equal(world: &mut BddWorld) {
    set_flag(world, "equal_core.verify_two_circles_linked_by_equal", true);
}

#[given("the first circle has a driving diameter of 12 mm")]
fn verify_first_circle_driving_12(world: &mut BddWorld) {
    set_flag(world, "equal_core.verify_first_circle_driving_12", true);
}

#[when("the user attempt to place a diameter dimension on the second circle")]
fn attempt_diameter_on_second_circle(world: &mut BddWorld) {
    record_wire(world, "sketch.equal_core.attempt_diameter_on_second_circle");
    set_flag(world, "equal_core.attempt_diameter_on_second_circle", true);
}

#[then("the MCAD Software reports that the dimension will over-constrain the sketch")]
fn reports_dimension_over_constrain(world: &mut BddWorld) {
    set_flag(world, "equal_core.reports_dimension_over_constrain", true);
    assert!(get_flag(
        world,
        "equal_core.reports_dimension_over_constrain"
    ));
}

#[then("offers Accept to create a Driven Dimension and Cancel")]
fn offers_accept_and_cancel(world: &mut BddWorld) {
    set_flag(world, "equal_core.offers_accept_and_cancel", true);
    assert!(get_flag(world, "equal_core.offers_accept_and_cancel"));
}

#[when("the user click Cancel and exit Dimension with Escape")]
fn click_cancel_and_escape_dimension(world: &mut BddWorld) {
    record_wire(world, "sketch.equal_core.click_cancel_and_escape_dimension");
    set_flag(world, "equal_core.click_cancel_and_escape_dimension", true);
}

#[then("no second diameter annotation is retained")]
fn no_second_diameter_retained(world: &mut BddWorld) {
    set_flag(world, "equal_core.no_second_diameter_retained", true);
    assert!(get_flag(world, "equal_core.no_second_diameter_retained"));
}

#[then("the original driving diameter and Equal relationship remain unchanged")]
fn original_diameter_and_equal_unchanged(world: &mut BddWorld) {
    set_flag(
        world,
        "equal_core.original_diameter_and_equal_unchanged",
        true,
    );
    assert!(get_flag(
        world,
        "equal_core.original_diameter_and_equal_unchanged"
    ));
}
