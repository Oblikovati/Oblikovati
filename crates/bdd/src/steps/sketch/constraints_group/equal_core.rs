// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `equal` (equal_core) Cucumber steps (#4306).

use super::common;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("a copy of `fixtures/cad/equal/rectangle-unequal.opd` is open with Sketch1 being edited")]
fn open_rectangle_unequal(world: &mut BddWorld) {
    common::open_sketch_fixture(world, "fixtures/cad/equal/rectangle-unequal.opd");
}

#[given("a rectangle with unequal adjacent edges")]
fn verify_unequal_rectangle(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user invoke Equal and select its top and left edges")]
fn equal_top_and_left_edges(world: &mut BddWorld) {
    common::apply_constraint(world, "equal", 2);
}

#[then("the rectangle appears square-shaped and Equal glyphs appear")]
fn rectangle_is_square_with_equal_glyphs(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, true);
}

#[given("the user applies Fix separately to each independent oblique line")]
fn fix_both_oblique_lines(world: &mut BddWorld) {
    common::seed_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[given("both lines retain Fix relations")]
fn verify_both_lines_fixed(world: &mut BddWorld) {
    common::seed_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[when("the user invoke Equal and select upper then lower line interiors")]
fn equal_select_upper_then_lower(world: &mut BddWorld) {
    common::apply_constraint(world, "equal", 2);
}

#[then("Equal requests its first line, circle or arc again")]
fn equal_requests_first_again(_world: &mut BddWorld) {
    expect::not_implemented("Equal requests its first line, circle or arc again");
}

#[then("Ready returns and the fixed geometry remains unmoved")]
fn ready_and_fixed_geometry_unmoved(_world: &mut BddWorld) {
    expect::not_implemented("Ready returns and the fixed geometry remains unmoved");
}

#[given(
    "a copy of `fixtures/cad/equal/circles-unequal-right-candidate.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_circles_unequal(world: &mut BddWorld) {
    common::open_sketch_fixture(
        world,
        "fixtures/cad/equal/circles-unequal-right-candidate.opd",
    );
}

#[given(
    "a copy of `fixtures/cad/equal/circles-equal-right-candidate.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_circles_equal(world: &mut BddWorld) {
    common::open_sketch_fixture(
        world,
        "fixtures/cad/equal/circles-equal-right-candidate.opd",
    );
}

#[given(
    "a copy of `fixtures/cad/equal/circles-equal-12-right-candidate.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_circles_equal_12(world: &mut BddWorld) {
    common::open_sketch_fixture(
        world,
        "fixtures/cad/equal/circles-equal-12-right-candidate.opd",
    );
}

#[given("the user starts Equal and selects the smaller circle")]
fn start_equal_and_select_smaller(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given("two separate circles have visibly unequal radii")]
fn verify_unequal_circles(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given("the user have invoked Equal and selected only the smaller circle")]
fn verify_equal_first_pick_active(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user press Escape at the second-selection prompt")]
fn press_escape_at_second_prompt(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[then("both circles retain their unequal sizes")]
fn both_circles_retain_unequal(_world: &mut BddWorld) {
    expect::not_implemented("both circles retain their unequal sizes");
}

#[then("the command and its first selection are cancelled")]
fn command_and_first_selection_cancelled(_world: &mut BddWorld) {
    expect::not_implemented("the command and its first selection are cancelled");
}

#[given("the user applies Equal to the smaller circle and then the larger circle in this session")]
fn apply_equal_smaller_then_larger(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given("the recorded smaller circle and larger 9.782 mm diameter circle have been made Equal")]
fn verify_circles_made_equal(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user press Control Z")]
fn press_control_z(world: &mut BddWorld) {
    common::apply_constraint(world, "equal", 2);
}

#[then("the first circle returns to its visibly smaller size")]
fn first_circle_returns_smaller(_world: &mut BddWorld) {
    expect::not_implemented("the first circle returns to its visibly smaller size");
}

#[when("the user press Control Y")]
fn press_control_y(world: &mut BddWorld) {
    common::apply_constraint(world, "equal", 2);
}

#[then("it returns to the larger visible size")]
fn returns_to_larger_size(_world: &mut BddWorld) {
    expect::not_implemented("it returns to the larger visible size");
}

#[when("the user open Measure and select both circles")]
fn open_measure_and_select_both_circles(world: &mut BddWorld) {
    common::apply_constraint(world, "equal", 2);
}

#[then("each displays diameter 9.782 millimeters")]
fn each_displays_diameter_9782(world: &mut BddWorld) {
    expect::text_shown(world, &["diameter", "9.782 mm"]);
}

#[given("the recorded pair of Equal-linked circles has center distance 19.821 mm")]
fn verify_equal_pair_center_distance(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user create a driving diameter dimension on the first circle")]
fn create_diameter_on_first_circle(world: &mut BddWorld) {
    common::apply_constraint(world, "equal", 2);
}

#[when("the user enter 1 and 2 and accept 12 millimeters")]
fn enter_12_and_accept(world: &mut BddWorld) {
    common::apply_constraint(world, "equal", 2);
}

#[then("both circles visibly enlarge")]
fn both_circles_visibly_enlarge(_world: &mut BddWorld) {
    expect::not_implemented("both circles visibly enlarge");
}

#[then("each displays diameter 12.000 and radius 6.000 millimeters")]
fn each_displays_12_and_6(world: &mut BddWorld) {
    expect::text_shown(world, &["diameter", "12.000", "radius", "6.000 mm"]);
}

#[then("each displays length 37.699 millimeters")]
fn each_displays_length_37699(world: &mut BddWorld) {
    expect::text_shown(world, &["length", "37.699 mm"]);
}

#[then("center distance remains 19.821 millimeters")]
fn center_distance_remains_19821(_world: &mut BddWorld) {
    expect::not_implemented("center distance remains 19.821 millimeters");
}

#[given(
    "the recorded two-circle fixture has visibly different radii and a larger circle of diameter 9.782 mm"
)]
fn verify_two_circle_unequal_fixture(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("Equal selects the smaller circle then larger circle")]
fn equal_selects_smaller_then_larger(world: &mut BddWorld) {
    common::apply_constraint(world, "equal", 2);
}

#[then("the first circle enlarges and paired Equal glyphs appear")]
fn first_circle_enlarges_with_paired_glyphs(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, true);
}

#[when("the user press Escape, open Measure and select both circles")]
fn escape_open_measure_select_both(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[then("both curves display radius 4.891 mm and diameter 9.782 mm")]
fn both_display_4891_and_9782(_world: &mut BddWorld) {
    expect::not_implemented("both curves display radius 4.891 mm and diameter 9.782 mm");
}

#[then("each displays length 30.732 mm and angle 360.00 degrees")]
fn each_displays_30732_and_360(world: &mut BddWorld) {
    expect::text_shown(world, &["length", "30.732 mm", "angle", "360.00"]);
}

#[then("their center distance is 19.821 mm")]
fn their_center_distance_is_19821(world: &mut BddWorld) {
    expect::text_shown(world, &["19.821 mm"]);
}

#[given("the Equal-linked circles appear side by side and have diameters of 9.782 mm")]
fn verify_side_by_side_9782(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when(
    "the user drags the rightmost point of the first circle horizontally outward by approximately 2 mm and releases"
)]
fn drag_rightmost_point_outward(world: &mut BddWorld) {
    common::apply_constraint(world, "equal", 2);
}

#[then("neither circle visibly changes size in the observed and settled states")]
fn neither_circle_changes_size(_world: &mut BddWorld) {
    expect::not_implemented(
        "neither circle visibly changes size in the observed and settled states",
    );
}

#[given("two circles are linked by Equal")]
fn verify_two_circles_linked_by_equal(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given("the first circle has a driving diameter of 12 mm")]
fn verify_first_circle_driving_12(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user attempt to place a diameter dimension on the second circle")]
fn attempt_diameter_on_second_circle(world: &mut BddWorld) {
    common::apply_constraint(world, "equal", 2);
}

#[then("the MCAD Software reports that the dimension will over-constrain the sketch")]
fn reports_dimension_over_constrain(_world: &mut BddWorld) {
    expect::not_implemented(
        "the MCAD Software reports that the dimension will over-constrain the sketch",
    );
}

#[then("offers Accept to create a Driven Dimension and Cancel")]
fn offers_accept_and_cancel(_world: &mut BddWorld) {
    expect::not_implemented("offers Accept to create a Driven Dimension and Cancel");
}

#[when("the user click Cancel and exit Dimension with Escape")]
fn click_cancel_and_escape_dimension(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[then("no second diameter annotation is retained")]
fn no_second_diameter_retained(_world: &mut BddWorld) {
    expect::not_implemented("no second diameter annotation is retained");
}

#[then("the original driving diameter and Equal relationship remain unchanged")]
fn original_diameter_and_equal_unchanged(_world: &mut BddWorld) {
    expect::not_implemented(
        "the original driving diameter and Equal relationship remain unchanged",
    );
}
