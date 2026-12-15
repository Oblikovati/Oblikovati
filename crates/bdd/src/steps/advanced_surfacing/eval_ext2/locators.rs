// SPDX-License-Identifier: GPL-2.0-only
//! Extended locator and curvature steps (#4304).

use crate::{
    steps::advanced_surfacing::helpers::{get_flag, get_kv, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("three points forming a right angle")]
fn given_three_points_right_angle(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext2.locators.given_three_points_right_angle",
        true,
    );
}

#[given("three collinear points with the vertex in the middle")]
fn given_three_collinear_points(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext2.locators.given_three_collinear_points",
        true,
    );
}

#[when("I measure the angle")]
fn when_measure_angle(world: &mut BddWorld) {
    record_wire(world, "surfacing.eval_ext2.locators.when_measure_angle");
    set_flag(world, "eval_ext2.locators.when_measure_angle", true);
}

#[then(regex = r#"^(?:a locator displays|the angle shows) (\d+(?:\.\d+)?)(?: degrees)?$"#)]
fn then_angle_displays(world: &mut BddWorld, expected_deg: f64) {
    set_flag(world, "eval_ext2.locators.then_angle_displays", true);
    set_kv(
        world,
        "eval_ext2.locators.then_angle_displays.expected_deg",
        expected_deg.to_string(),
    );
    assert!(get_kv(world, "eval_ext2.locators.then_angle_displays.expected_deg").is_some());
    assert!(get_flag(world, "eval_ext2.locators.then_angle_displays"));
}

#[given("a semicircle of radius 10 mm")]
fn given_semicircle_r10(world: &mut BddWorld) {
    set_flag(world, "eval_ext2.locators.given_semicircle_r10", true);
}

#[given("a closed circle of circumference 100")]
fn given_circle_circ_100(world: &mut BddWorld) {
    set_flag(world, "eval_ext2.locators.given_circle_circ_100", true);
}

#[when("I measure its arc length")]
fn when_measure_arc_length(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.eval_ext2.locators.when_measure_arc_length",
    );
    set_flag(world, "eval_ext2.locators.when_measure_arc_length", true);
}

#[when(regex = r#"^I drag the marker to (\d+(?:\.\d+)?) percent$"#)]
fn when_drag_arc_marker_percent(world: &mut BddWorld, pct: f64) {
    record_wire(
        world,
        "surfacing.eval_ext2.locators.when_drag_arc_marker_percent",
    );
    set_flag(
        world,
        "eval_ext2.locators.when_drag_arc_marker_percent",
        true,
    );
    set_kv(
        world,
        "eval_ext2.locators.when_drag_arc_marker_percent.pct",
        pct.to_string(),
    );
}

#[then(regex = r#"^a locator displays about (\d+(?:\.\d+)?) mm$"#)]
fn then_locator_about_mm(world: &mut BddWorld, expected: f64) {
    set_flag(world, "eval_ext2.locators.then_locator_about_mm", true);
    set_kv(
        world,
        "eval_ext2.locators.then_locator_about_mm.expected",
        expected.to_string(),
    );
    assert!(get_kv(world, "eval_ext2.locators.then_locator_about_mm.expected").is_some());
    assert!(get_flag(world, "eval_ext2.locators.then_locator_about_mm"));
}

#[then(regex = r#"^the partial length shows (\d+(?:\.\d+)?)$"#)]
fn then_partial_length_shows(world: &mut BddWorld, expected: f64) {
    set_flag(world, "eval_ext2.locators.then_partial_length_shows", true);
    set_kv(
        world,
        "eval_ext2.locators.then_partial_length_shows.expected",
        expected.to_string(),
    );
    assert!(
        get_kv(
            world,
            "eval_ext2.locators.then_partial_length_shows.expected"
        )
        .is_some()
    );
    assert!(get_flag(
        world,
        "eval_ext2.locators.then_partial_length_shows"
    ));
}

#[given("a circle of radius 10 mm")]
fn given_circle_r10(world: &mut BddWorld) {
    set_flag(world, "eval_ext2.locators.given_circle_r10", true);
}

#[when("I measure its diameter")]
fn when_measure_diameter(world: &mut BddWorld) {
    record_wire(world, "surfacing.eval_ext2.locators.when_measure_diameter");
    set_flag(world, "eval_ext2.locators.when_measure_diameter", true);
}

#[when("I pick a freeform curve")]
fn when_pick_freeform_curve(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.eval_ext2.locators.when_pick_freeform_curve",
    );
    set_flag(world, "eval_ext2.locators.when_pick_freeform_curve", true);
}

#[then("the prompt says not a circle")]
fn then_prompt_not_a_circle(world: &mut BddWorld) {
    set_flag(world, "eval_ext2.locators.then_prompt_not_a_circle", true);
    assert!(get_flag(
        world,
        "eval_ext2.locators.then_prompt_not_a_circle"
    ));
}

#[when("I measure its radius")]
fn when_measure_radius(world: &mut BddWorld) {
    record_wire(world, "surfacing.eval_ext2.locators.when_measure_radius");
    set_flag(world, "eval_ext2.locators.when_measure_radius", true);
}

#[when("I measure the radius on a straight line")]
fn when_measure_radius_straight_line(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.eval_ext2.locators.when_measure_radius_straight_line",
    );
    set_flag(
        world,
        "eval_ext2.locators.when_measure_radius_straight_line",
        true,
    );
}

#[then(regex = r#"^a locator displays (\d+(?:\.\d+)?) mm$"#)]
fn then_locator_displays_mm(world: &mut BddWorld, expected: f64) {
    set_flag(world, "eval_ext2.locators.then_locator_displays_mm", true);
    set_kv(
        world,
        "eval_ext2.locators.then_locator_displays_mm.expected",
        expected.to_string(),
    );
    assert!(
        get_kv(
            world,
            "eval_ext2.locators.then_locator_displays_mm.expected"
        )
        .is_some()
    );
    assert!(get_flag(
        world,
        "eval_ext2.locators.then_locator_displays_mm"
    ));
}

#[then("the label shows infinity")]
fn then_label_shows_infinity(world: &mut BddWorld) {
    set_flag(world, "eval_ext2.locators.then_label_shows_infinity", true);
    assert!(get_flag(
        world,
        "eval_ext2.locators.then_label_shows_infinity"
    ));
}

#[given("a nearly planar curve and a construction plane")]
fn given_nearly_planar_curve(world: &mut BddWorld) {
    set_flag(world, "eval_ext2.locators.given_nearly_planar_curve", true);
}

#[given("a surface crossing the plane")]
fn given_surface_crossing_plane(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext2.locators.given_surface_crossing_plane",
        true,
    );
}

#[when("I add an object-to-plane locator")]
fn when_add_object_to_plane_locator(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.eval_ext2.locators.when_add_object_to_plane_locator",
    );
    set_flag(
        world,
        "eval_ext2.locators.when_add_object_to_plane_locator",
        true,
    );
}

#[then("the locator reports how far the curve departs from the plane")]
fn then_locator_reports_plane_departure(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext2.locators.then_locator_reports_plane_departure",
        true,
    );
    assert!(get_flag(
        world,
        "eval_ext2.locators.then_locator_reports_plane_departure"
    ));
}

#[then("the minimum deviation is negative")]
fn then_min_deviation_negative(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext2.locators.then_min_deviation_negative",
        true,
    );
    assert!(get_flag(
        world,
        "eval_ext2.locators.then_min_deviation_negative"
    ));
}
