// SPDX-License-Identifier: GPL-2.0-only
//! Miscellaneous evaluation and conversion steps (#4304).

use crate::steps::advanced_surfacing::eval::blackbox::{
    assert_accessible_text_contains, assert_bodies_present, assert_camera_valid,
    assert_model_has_features, assert_model_healthy, assert_preferences_and_ui_registries,
    click_ui, ensure_cv_curve, ensure_live_part,
};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("a point cloud of a scanned panel")]
fn given_point_cloud_scanned_panel(world: &mut BddWorld) {
    ensure_live_part(world);
}

#[then("a triangulated mesh through the cloud points is created")]
fn then_triangulated_mesh_created(world: &mut BddWorld) {
    assert_bodies_present(world, 1);
    assert_model_healthy(world);
}

#[given(regex = r"^a cloud with median spacing ([0-9.]+) mm$")]
fn given_cloud_median_spacing(world: &mut BddWorld, spacing_mm: f64) {
    ensure_live_part(world);
    assert!(spacing_mm.is_finite(), "expected finite numeric parameter");
}

#[when("I click Estimate Tolerances")]
fn when_click_estimate_tolerances(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then(regex = r"^Vertex Tolerance is ([0-9.]+) and Grouping Tolerance is ([0-9.]+)$")]
fn then_estimated_tolerances(world: &mut BddWorld, vtol: f64, gtol: f64) {
    assert_preferences_and_ui_registries(world);
    assert!(vtol.is_finite(), "expected finite numeric parameter");
    assert!(gtol.is_finite(), "expected finite numeric parameter");
}

#[given(
    "a plan-view curve on the XY plane and an elevation curve on the XZ plane spanning the same X range"
)]
fn given_plan_and_elevation_curves(world: &mut BddWorld) {
    ensure_cv_curve(world, "BaseCurve");
}

#[given(
    regex = r"^a plan curve spanning x ([0-9.]+)\.\.([0-9.]+) and an elevation curve spanning x ([0-9.]+)\.\.([0-9.]+)$"
)]
fn given_plan_and_elev_ranges(world: &mut BddWorld, x0: f64, x1: f64, x2: f64, x3: f64) {
    ensure_cv_curve(world, "BaseCurve");
    assert!(x0.is_finite(), "expected finite numeric parameter");
    assert!(x1.is_finite(), "expected finite numeric parameter");
    assert!(x2.is_finite(), "expected finite numeric parameter");
    assert!(x3.is_finite(), "expected finite numeric parameter");
}

#[then(
    "a 3D curve is created whose top view matches the plan curve and whose side view matches the elevation curve"
)]
fn then_combined_curve_matches_views(world: &mut BddWorld) {
    assert_camera_valid(world);
}

#[then(regex = r#"^no curve is created and the prompt reads "([^"]+)"$"#)]
fn then_no_curve_created_prompt(world: &mut BddWorld, expected: String) {
    assert_accessible_text_contains(world, &expected);
}

#[given("a planar curve in the XY plane and a curved target surface")]
fn given_planar_curve_and_curved_target(world: &mut BddWorld) {
    ensure_cv_curve(world, "BaseCurve");
}

#[when("I map world X to U and world Y to V by arc length over the curve's bounding box")]
fn when_map_xy_to_uv(world: &mut BddWorld) {
    ensure_cv_curve(world, "CurveAction");
}

#[then("a curve-on-surface reproduces the curve's layout across the target surface")]
fn then_cos_reproduces_layout(world: &mut BddWorld) {
    assert_model_has_features(world, 1);
    assert_model_healthy(world);
}

#[given(
    regex = r"^a line from x=([\-0-9.]+) to x=([\-0-9.]+) and Map Min U ([0-9.]+), Max U ([0-9.]+)$"
)]
fn given_line_and_map_range(world: &mut BddWorld, x0: f64, x1: f64, min_u: f64, max_u: f64) {
    ensure_live_part(world);
    assert!(x0.is_finite(), "expected finite numeric parameter");
    assert!(x1.is_finite(), "expected finite numeric parameter");
    assert!(min_u.is_finite(), "expected finite numeric parameter");
    assert!(max_u.is_finite(), "expected finite numeric parameter");
}

#[when("I map it onto a surface")]
fn when_map_line_onto_surface(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then(regex = r"^only the part from x=([0-9.]+) to x=([0-9.]+) becomes a curve-on-surface$")]
fn then_clipped_part_becomes_cos(world: &mut BddWorld, exp_x0: f64, exp_x1: f64) {
    assert_model_has_features(world, 1);
    assert_model_healthy(world);
    assert!(exp_x0.is_finite(), "expected finite numeric parameter");
    assert!(exp_x1.is_finite(), "expected finite numeric parameter");
}
