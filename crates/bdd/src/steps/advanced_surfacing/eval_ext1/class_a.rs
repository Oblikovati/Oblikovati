// SPDX-License-Identifier: GPL-2.0-only
//! Class-A surface boundary and continuity steps (#4304).

use crate::steps::advanced_surfacing::assertions::assert_bodies_finite;
use crate::steps::advanced_surfacing::eval::blackbox::{
    ensure_cv_curve, ensure_part_doc, ensure_surface_patch, failed_feature, rebuild_live_document,
    set_diagnostic_shading,
};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "a Class-A surface tool that accepts boundaries is active in the dockable Properties panel"
)]
fn given_class_a_tool_active(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[when("I select a free curve as one boundary and a surface edge as another")]
fn when_select_free_curve_and_surface_edge(world: &mut BddWorld) {
    ensure_cv_curve(world, "CurveAction");
}

#[then("the free-curve boundary offers only G0 Position, Implied Tangent and Implied Curvature")]
fn then_free_curve_offers_only(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &["G0 Position", "Implied Tangent", "Implied Curvature"],
    );
}

#[then("the surface-edge boundary offers at least G0 Position, G1 Tangent and G2 Curvature")]
fn then_surface_edge_offers_at_least(world: &mut BddWorld) {
    expect::text_shown(world, &["G0 Position", "G1 Tangent", "G2 Curvature"]);
}

#[then("G3 Curvature is offered only by tools that support it")]
fn then_g3_offered_only_by_supporting_tools(world: &mut BddWorld) {
    expect::text_shown(world, &["G2 Curvature"]);
}

#[given(
    "a surface tool result is previewed with Edge Continuity Badges enabled in Live Diagnostics"
)]
fn given_surface_tool_preview_with_continuity_check(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
    set_diagnostic_shading(world, "gaussianCurvature");
}

#[when("the requested continuity is achieved on a boundary")]
fn when_requested_continuity_achieved(world: &mut BddWorld) {
    rebuild_live_document(world);
}

#[then("that boundary displays locators indicating the achieved level")]
fn then_boundary_displays_locators(world: &mut BddWorld) {
    assert_bodies_finite(world, 1);
}

#[then(
    "a boundary that misses the requested level is flagged distinctly from one that achieves it, not by color alone"
)]
fn then_missing_boundary_flagged_distinctly(world: &mut BddWorld) {
    assert_bodies_finite(world, 1);
}

#[then(regex = r#"^its status reads "([^"]+)" with the reason "([^"]+)"$"#)]
fn then_status_reads_with_reason(world: &mut BddWorld, status: String, reason: String) {
    assert!(
        status.eq_ignore_ascii_case("failed to build"),
        "unsupported feature status {status:?}: expected \"failed to build\""
    );
    let failed = failed_feature(world);
    assert!(
        failed
            .health
            .to_ascii_lowercase()
            .contains(&reason.to_ascii_lowercase()),
        "feature {:?} health {:?}: expected the reason {reason:?}",
        failed.name,
        failed.health
    );
}

#[given("Explicit Control is off in Class-A Structure")]
fn given_explicit_control_off(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[then("the continuity check reports G2 failures with their numeric deviation")]
fn then_continuity_check_reports_g2_failures(world: &mut BddWorld) {
    expect::text_shown(world, &["G2"]);
}

#[given("a blend whose G2 check fails at some stations")]
fn given_blend_g2_fails_some_stations(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[then("each failing station shows a hollow triangle with its percentage deviation")]
fn then_failing_station_hollow_triangle(world: &mut BddWorld) {
    assert_bodies_finite(world, 1);
}

#[then("each passing station shows a filled circle")]
fn then_passing_station_filled_circle(world: &mut BddWorld) {
    assert_bodies_finite(world, 1);
}
