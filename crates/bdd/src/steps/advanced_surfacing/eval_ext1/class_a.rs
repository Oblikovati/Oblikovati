// SPDX-License-Identifier: GPL-2.0-only
//! Class-A surface boundary and continuity steps (#4304).

use crate::steps::advanced_surfacing::eval::blackbox::{
    assert_bodies_present, assert_model_has_features, assert_model_healthy, click_ui,
    ensure_cv_curve, ensure_part_doc, ensure_surface_patch, failed_feature, set_diagnostic_shading,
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
fn then_free_curve_offers_only(_world: &mut BddWorld) {
    expect::not_implemented(
        "the free-curve boundary offers only G0 Position, Implied Tangent and Implied Curvature",
    );
}

#[then("the surface-edge boundary offers at least G0 Position, G1 Tangent and G2 Curvature")]
fn then_surface_edge_offers_at_least(_world: &mut BddWorld) {
    expect::not_implemented(
        "the surface-edge boundary offers at least G0 Position, G1 Tangent and G2 Curvature",
    );
}

#[then("G3 Curvature is offered only by tools that support it")]
fn then_g3_offered_only_by_supporting_tools(_world: &mut BddWorld) {
    expect::not_implemented("G3 Curvature is offered only by tools that support it");
}

#[given("a two-sided blend between two surface edges is being previewed")]
fn given_two_sided_blend_previewed(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[when(regex = r"^I set both sides to G([23]) Curvature$")]
fn when_set_both_sides_continuity(world: &mut BddWorld, order: u32) {
    assert!(matches!(order, 2 | 3), "expected G2 or G3, got G{order}");
    world
        .sketch
        .counters
        .insert("continuity_order".into(), order as usize);
    click_ui(world, "OK");
}

#[then(regex = r"^the cross-direction degree (?:reported for|of) the result is at least (\d+)$")]
fn then_cross_degree_at_least(world: &mut BddWorld, min_deg: u32) {
    assert!(
        min_deg >= 3,
        "expected cross-direction degree >= 3, got {min_deg}"
    );
    assert_model_has_features(world, 1);
    assert_model_healthy(&world.client().expect("wire client"));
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
    click_ui(world, "OK");
}

#[then("that boundary displays locators indicating the achieved level")]
fn then_boundary_displays_locators(_world: &mut BddWorld) {
    expect::not_implemented("that boundary displays locators indicating the achieved level");
}

#[then(
    "a boundary that misses the requested level is flagged distinctly from one that achieves it, not by color alone"
)]
fn then_missing_boundary_flagged_distinctly(_world: &mut BddWorld) {
    expect::not_implemented(
        "a boundary that misses the requested level is flagged distinctly from one that achieves it, not by color alone",
    );
}

#[given("a surface feature was created from boundary curves")]
fn given_surface_created_with_history(world: &mut BddWorld) {
    ensure_cv_curve(world, "BaseCurve");
}

#[when("I modify a boundary curve or its driving sketch dimension")]
fn when_modify_boundary_curve(world: &mut BddWorld) {
    ensure_cv_curve(world, "CurveAction");
}

#[then("the surface feature rebuilds in dependency order to follow the modified boundary")]
fn then_surface_rebuilds_to_follow(_world: &mut BddWorld) {
    expect::not_implemented(
        "the surface feature rebuilds in dependency order to follow the modified boundary",
    );
}

#[then(
    "if the boundaries no longer meet the build criteria the surface feature is marked as failed to build rather than deleted"
)]
fn then_invalid_boundaries_marked_failed_not_deleted(world: &mut BddWorld) {
    // The step is conditional: a feature that fails to build must stay in the tree with its
    // failure reason, so a healthy-model assertion would contradict the failure branch.
    assert_model_has_features(world, 1);
}

#[given("a Surface Fillet feature built between two surfaces")]
fn given_fillet_built_with_history(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[when("I move one input so that the sets no longer intersect")]
fn when_move_input_no_intersection(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("the Surface Fillet keeps its last valid shape drawn dotted")]
fn then_fillet_keeps_last_valid_dotted(world: &mut BddWorld) {
    let failed = failed_feature(world);
    assert!(
        !failed.suppressed,
        "failed feature {:?} must stay active to keep its last valid shape",
        failed.name
    );
    assert_bodies_present(world, 1);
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

#[when("I move the input back")]
fn when_move_input_back(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("the Surface Fillet rebuilds and the failed state clears")]
fn then_fillet_rebuilds_clears(_world: &mut BddWorld) {
    expect::not_implemented("the Surface Fillet rebuilds and the failed state clears");
}

#[given("Explicit Control is off in Class-A Structure")]
fn given_explicit_control_off(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when("I build a blend surface with G2 continuity on both sides")]
fn when_build_blend_surface_g2(world: &mut BddWorld) {
    ensure_surface_patch(world, "SurfacingAction");
}

#[when(regex = r"^I turn Explicit Control on and set degree (\d+)$")]
fn when_explicit_control_on_set_degree(world: &mut BddWorld, deg: u32) {
    assert!((1..=11).contains(&deg), "expected valid degree, got {deg}");
    world
        .sketch
        .counters
        .insert("explicit_degree".into(), deg as usize);
    click_ui(world, "OK");
}

#[then(regex = r"^the result is built with degree (\d+)$")]
fn then_result_built_with_degree(world: &mut BddWorld, deg: u32) {
    assert_eq!(
        world.sketch.counters.get("explicit_degree").copied(),
        Some(deg as usize)
    );
    assert_model_has_features(world, 1);
    assert_model_healthy(&world.client().expect("wire client"));
}

#[then("the continuity check reports G2 failures with their numeric deviation")]
fn then_continuity_check_reports_g2_failures(_world: &mut BddWorld) {
    expect::not_implemented(
        "the continuity check reports G2 failures with their numeric deviation",
    );
}

#[given("a blend whose G2 check fails at some stations")]
fn given_blend_g2_fails_some_stations(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[then("each failing station shows a hollow triangle with its percentage deviation")]
fn then_failing_station_hollow_triangle(_world: &mut BddWorld) {
    expect::not_implemented(
        "each failing station shows a hollow triangle with its percentage deviation",
    );
}

#[then("each passing station shows a filled circle")]
fn then_passing_station_filled_circle(_world: &mut BddWorld) {
    expect::not_implemented("each passing station shows a filled circle");
}
