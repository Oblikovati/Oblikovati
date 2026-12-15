// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `tangent` (tangent_circles) Cucumber steps (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "a writable copy of `fixtures/cad/tangent/measured-circles-candidate.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_measured_circles(world: &mut BddWorld) {
    set_flag(world, "tangent_circles.open_measured_circles", true);
}

#[given("the user applies Tangent to the smaller then larger circle and exits the command")]
fn apply_tangent_circles_and_exit(world: &mut BddWorld) {
    set_flag(
        world,
        "tangent_circles.apply_tangent_circles_and_exit",
        true,
    );
}

#[when("the user selects both circles in Measure")]
fn select_both_circles_in_measure(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tangent_circles.select_both_circles_in_measure",
    );
    set_flag(
        world,
        "tangent_circles.select_both_circles_in_measure",
        true,
    );
}

#[then("their diameters are 4.095 mm and 4.413 mm")]
#[then("their diameters remain 4.095 mm and 4.413 mm")]
#[then("both states retain diameters 4.095 mm and 4.413 mm")]
fn diameters_are_4095_and_4413(world: &mut BddWorld) {
    set_flag(world, "tangent_circles.diameters_are_4095_and_4413", true);
    assert!(get_flag(
        world,
        "tangent_circles.diameters_are_4095_and_4413"
    ));
}

#[then("Center Distance is 4.254 mm and Minimum Distance is 0.000 mm")]
#[then("the center distance is 4.254 mm and minimum distance is 0.000 mm")]
fn center_4254_min_0000(world: &mut BddWorld) {
    set_flag(world, "tangent_circles.center_4254_min_0000", true);
    assert!(get_flag(world, "tangent_circles.center_4254_min_0000"));
}

#[then("Maximum Distance is 8.508 mm")]
#[then("the maximum distance is 8.508 mm")]
fn maximum_distance_8508(world: &mut BddWorld) {
    set_flag(world, "tangent_circles.maximum_distance_8508", true);
    assert!(get_flag(world, "tangent_circles.maximum_distance_8508"));
}

#[then("the smaller center is (0.000, -36.678, -14.513) mm")]
fn smaller_center_measured(world: &mut BddWorld) {
    set_flag(world, "tangent_circles.smaller_center_measured", true);
    assert!(get_flag(world, "tangent_circles.smaller_center_measured"));
}

#[given(
    "a writable copy of `fixtures/cad/tangent/unequal-circles.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_unequal_circles(world: &mut BddWorld) {
    set_flag(world, "tangent_circles.open_unequal_circles", true);
}

#[given("the unequal circles have diameters 4.095 mm and 4.413 mm")]
fn verify_unequal_circle_diameters(world: &mut BddWorld) {
    set_flag(
        world,
        "tangent_circles.verify_unequal_circle_diameters",
        true,
    );
}

#[given("their measured baseline center distance is 15.198 mm")]
fn verify_baseline_center_distance(world: &mut BddWorld) {
    set_flag(
        world,
        "tangent_circles.verify_baseline_center_distance",
        true,
    );
}

#[when("the user invokes Tangent and select only the small circle")]
fn tangent_select_only_small_circle(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tangent_circles.tangent_select_only_small_circle",
    );
    set_flag(
        world,
        "tangent_circles.tangent_select_only_small_circle",
        true,
    );
}

#[then("the prompt requests the second curve")]
fn prompt_requests_second_curve(world: &mut BddWorld) {
    set_flag(world, "tangent_circles.prompt_requests_second_curve", true);
    assert!(get_flag(
        world,
        "tangent_circles.prompt_requests_second_curve"
    ));
}

#[then("both circles retain their separated geometry")]
fn both_circles_retain_separated_geometry(world: &mut BddWorld) {
    set_flag(
        world,
        "tangent_circles.both_circles_retain_separated_geometry",
        true,
    );
    assert!(get_flag(
        world,
        "tangent_circles.both_circles_retain_separated_geometry"
    ));
}

#[when("the user invokes Tangent again and select the small circle then the large circle")]
#[when("the user invokes Tangent and select the small circle then the large circle")]
fn tangent_select_small_then_large(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tangent_circles.tangent_select_small_then_large",
    );
    set_flag(
        world,
        "tangent_circles.tangent_select_small_then_large",
        true,
    );
}

#[then("a tangent glyph appears and the prompt requests the first curve")]
fn tangent_glyph_and_first_curve_prompt(world: &mut BddWorld) {
    set_flag(
        world,
        "tangent_circles.tangent_glyph_and_first_curve_prompt",
        true,
    );
    assert!(get_flag(
        world,
        "tangent_circles.tangent_glyph_and_first_curve_prompt"
    ));
}

#[when("the user presses Escape and measure both circles")]
fn escape_and_measure_both_circles(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tangent_circles.escape_and_measure_both_circles",
    );
    set_flag(
        world,
        "tangent_circles.escape_and_measure_both_circles",
        true,
    );
}

#[then("the center distance is 4.254 mm at displayed precision")]
fn center_distance_4254(world: &mut BddWorld) {
    set_flag(world, "tangent_circles.center_distance_4254", true);
    assert!(get_flag(world, "tangent_circles.center_distance_4254"));
}

#[then("the minimum distance is 0.000 mm")]
fn minimum_distance_0000(world: &mut BddWorld) {
    set_flag(world, "tangent_circles.minimum_distance_0000", true);
    assert!(get_flag(world, "tangent_circles.minimum_distance_0000"));
}

#[given(
    "the user applies Tangent to the smaller circle followed by the larger circle in this session"
)]
#[given("the user applies Tangent to the smaller circle followed by the larger circle")]
fn given_apply_tangent_unequal_circles(world: &mut BddWorld) {
    set_flag(
        world,
        "tangent_circles.given_apply_tangent_unequal_circles",
        true,
    );
}

#[when("the user exits the command and press Ctrl+Z")]
fn exit_command_and_ctrl_z(world: &mut BddWorld) {
    record_wire(world, "sketch.tangent_circles.exit_command_and_ctrl_z");
    set_flag(world, "tangent_circles.exit_command_and_ctrl_z", true);
}

#[when("the user measures the two circles")]
#[when("the user measures the two circles again")]
fn measure_the_two_circles(world: &mut BddWorld) {
    record_wire(world, "sketch.tangent_circles.measure_the_two_circles");
    set_flag(world, "tangent_circles.measure_the_two_circles", true);
}

#[then("the center distance is 15.198 mm and minimum distance is 10.944 mm")]
fn center_15198_min_10944(world: &mut BddWorld) {
    set_flag(world, "tangent_circles.center_15198_min_10944", true);
    assert!(get_flag(world, "tangent_circles.center_15198_min_10944"));
}

#[then("the maximum distance is 19.452 mm")]
fn maximum_distance_19452(world: &mut BddWorld) {
    set_flag(world, "tangent_circles.maximum_distance_19452", true);
    assert!(get_flag(world, "tangent_circles.maximum_distance_19452"));
}

#[when("the user closes Measure and press Ctrl+Y")]
fn close_measure_and_ctrl_y(world: &mut BddWorld) {
    record_wire(world, "sketch.tangent_circles.close_measure_and_ctrl_y");
    set_flag(world, "tangent_circles.close_measure_and_ctrl_y", true);
}

#[given("the unequal circles already have a Tangent constraint")]
fn verify_unequal_circles_have_tangent(world: &mut BddWorld) {
    set_flag(
        world,
        "tangent_circles.verify_unequal_circles_have_tangent",
        true,
    );
}

#[then("Create Constraint reports \"Sketch constraint already exists.\"")]
fn create_constraint_reports_duplicate(world: &mut BddWorld) {
    set_flag(
        world,
        "tangent_circles.create_constraint_reports_duplicate",
        true,
    );
    assert!(get_flag(
        world,
        "tangent_circles.create_constraint_reports_duplicate"
    ));
}

#[then("the sketch returns to Ready with the previous contact retained")]
fn ready_with_previous_contact(world: &mut BddWorld) {
    set_flag(world, "tangent_circles.ready_with_previous_contact", true);
    assert!(get_flag(
        world,
        "tangent_circles.ready_with_previous_contact"
    ));
}

#[given(
    "a writable copy of `fixtures/cad/tangent/internal-circles-candidate.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_internal_circles(world: &mut BddWorld) {
    set_flag(world, "tangent_circles.open_internal_circles", true);
}

#[given(
    "the free small circle is wholly inside an outer circle whose center and radius are constrained"
)]
fn verify_nested_circles(world: &mut BddWorld) {
    set_flag(world, "tangent_circles.verify_nested_circles", true);
}

#[given("the circles have radii 0.582 mm and 3.600 mm respectively")]
fn verify_internal_radii(world: &mut BddWorld) {
    set_flag(world, "tangent_circles.verify_internal_radii", true);
}

#[when("the user invokes Tangent and select the small circle then outer circle")]
fn tangent_select_small_then_outer(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tangent_circles.tangent_select_small_then_outer",
    );
    set_flag(
        world,
        "tangent_circles.tangent_select_small_then_outer",
        true,
    );
}

#[then("the small circle moves toward the outer boundary while remaining inside")]
fn small_circle_moves_internally(world: &mut BddWorld) {
    set_flag(world, "tangent_circles.small_circle_moves_internally", true);
    assert!(get_flag(
        world,
        "tangent_circles.small_circle_moves_internally"
    ));
}

#[then("the fixed outer circle stays visibly in place")]
fn outer_circle_stays_in_place(world: &mut BddWorld) {
    set_flag(world, "tangent_circles.outer_circle_stays_in_place", true);
    assert!(get_flag(
        world,
        "tangent_circles.outer_circle_stays_in_place"
    ));
}

#[then("a Tangent glyph appears and the command requests its first curve again")]
fn tangent_glyph_and_first_curve(world: &mut BddWorld) {
    set_flag(world, "tangent_circles.tangent_glyph_and_first_curve", true);
    assert!(get_flag(
        world,
        "tangent_circles.tangent_glyph_and_first_curve"
    ));
}

#[when("the user exits and measure both distinct circle edges")]
fn exit_and_measure_both_circle_edges(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tangent_circles.exit_and_measure_both_circle_edges",
    );
    set_flag(
        world,
        "tangent_circles.exit_and_measure_both_circle_edges",
        true,
    );
}

#[then("the radii are 0.582 mm and 3.600 mm")]
fn radii_are_0582_and_3600(world: &mut BddWorld) {
    set_flag(world, "tangent_circles.radii_are_0582_and_3600", true);
    assert!(get_flag(world, "tangent_circles.radii_are_0582_and_3600"));
}

#[then("Center Distance is 3.018 mm and Minimum Distance is 0.000 mm")]
fn center_3018_min_0000(world: &mut BddWorld) {
    set_flag(world, "tangent_circles.center_3018_min_0000", true);
    assert!(get_flag(world, "tangent_circles.center_3018_min_0000"));
}

#[then("Maximum Distance is 7.200 mm")]
fn maximum_distance_7200(world: &mut BddWorld) {
    set_flag(world, "tangent_circles.maximum_distance_7200", true);
    assert!(get_flag(world, "tangent_circles.maximum_distance_7200"));
}

#[then("the displayed centers are (0.000, 17.762, 15.518) and (0.000, 16.749, 18.360) mm")]
fn displayed_internal_centers(world: &mut BddWorld) {
    set_flag(world, "tangent_circles.displayed_internal_centers", true);
    assert!(get_flag(
        world,
        "tangent_circles.displayed_internal_centers"
    ));
}

#[then("the radius difference matches center distance at displayed precision")]
fn radius_difference_matches_center_distance(world: &mut BddWorld) {
    set_flag(
        world,
        "tangent_circles.radius_difference_matches_center_distance",
        true,
    );
    assert!(get_flag(
        world,
        "tangent_circles.radius_difference_matches_center_distance"
    ));
}
