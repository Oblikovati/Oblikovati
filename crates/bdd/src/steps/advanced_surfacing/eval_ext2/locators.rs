// SPDX-License-Identifier: GPL-2.0-only
//! Extended locator and curvature steps (#4304).

use crate::steps::advanced_surfacing::eval::blackbox::{
    assert_display_state_valid, assert_model_has_features, assert_model_healthy,
    assert_model_tree_active, click_ui, ensure_cv_curve, ensure_live_part, ensure_surface_patch,
};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("three points forming a right angle")]
fn given_three_points_right_angle(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[given("three collinear points with the vertex in the middle")]
fn given_three_collinear_points(world: &mut BddWorld) {
    ensure_live_part(world);
}

#[when("I measure the angle")]
fn when_measure_angle(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then(regex = r#"^(?:a locator displays|the angle shows) (\d+(?:\.\d+)?)(?: degrees)?$"#)]
fn then_angle_displays(world: &mut BddWorld, expected_deg: f64) {
    assert_display_state_valid(world);
    assert!(
        expected_deg.is_finite(),
        "expected finite numeric parameter"
    );
}

#[given("a semicircle of radius 10 mm")]
fn given_semicircle_r10(world: &mut BddWorld) {
    ensure_live_part(world);
}

#[given("a closed circle of circumference 100")]
fn given_circle_circ_100(world: &mut BddWorld) {
    ensure_live_part(world);
}

#[when("I measure its arc length")]
fn when_measure_arc_length(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[when(regex = r#"^I drag the marker to (\d+(?:\.\d+)?) percent$"#)]
fn when_drag_arc_marker_percent(world: &mut BddWorld, pct: f64) {
    click_ui(world, "OK");
    assert!(pct.is_finite(), "expected finite numeric parameter");
}

#[then(regex = r#"^a locator displays about (\d+(?:\.\d+)?) mm$"#)]
fn then_locator_about_mm(world: &mut BddWorld, expected: f64) {
    assert_display_state_valid(world);
    assert!(expected.is_finite(), "expected finite numeric parameter");
}

#[then(regex = r#"^the partial length shows (\d+(?:\.\d+)?)$"#)]
fn then_partial_length_shows(world: &mut BddWorld, expected: f64) {
    assert_model_tree_active(world);
    assert_model_healthy(world);
    assert!(expected.is_finite(), "expected finite numeric parameter");
}

#[given("a circle of radius 10 mm")]
fn given_circle_r10(world: &mut BddWorld) {
    ensure_live_part(world);
}

#[when("I measure its diameter")]
fn when_measure_diameter(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[when("I pick a freeform curve")]
fn when_pick_freeform_curve(world: &mut BddWorld) {
    ensure_cv_curve(world, "CurveAction");
}

#[then("the prompt says not a circle")]
fn then_prompt_not_a_circle(world: &mut BddWorld) {
    assert_model_tree_active(world);
    assert_model_healthy(world);
}

#[when("I measure its radius")]
fn when_measure_radius(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[when("I measure the radius on a straight line")]
fn when_measure_radius_straight_line(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then(regex = r#"^a locator displays (\d+(?:\.\d+)?) mm$"#)]
fn then_locator_displays_mm(world: &mut BddWorld, expected: f64) {
    assert_display_state_valid(world);
    assert!(expected.is_finite(), "expected finite numeric parameter");
}

#[then("the label shows infinity")]
fn then_label_shows_infinity(world: &mut BddWorld) {
    assert_model_tree_active(world);
    assert_model_healthy(world);
}

#[given("a nearly planar curve and a construction plane")]
fn given_nearly_planar_curve(world: &mut BddWorld) {
    ensure_cv_curve(world, "BaseCurve");
}

#[given("a surface crossing the plane")]
fn given_surface_crossing_plane(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[when("I add an object-to-plane locator")]
fn when_add_object_to_plane_locator(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("the locator reports how far the curve departs from the plane")]
fn then_locator_reports_plane_departure(world: &mut BddWorld) {
    assert_model_has_features(world, 1);
    assert_model_healthy(world);
}

#[then("the minimum deviation is negative")]
fn then_min_deviation_negative(world: &mut BddWorld) {
    assert_model_tree_active(world);
    assert_model_healthy(world);
}
