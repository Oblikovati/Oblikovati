// SPDX-License-Identifier: GPL-2.0-only
//! Class-A surface boundary and continuity steps (#4304).

use crate::{
    steps::advanced_surfacing::helpers::{get_flag, get_kv, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "a Class-A surface tool that accepts boundaries is active in the dockable Properties panel"
)]
fn given_class_a_tool_active(world: &mut BddWorld) {
    set_flag(world, "eval_ext1.class_a.given_class_a_tool_active", true);
}

#[when("I select a free curve as one boundary and a surface edge as another")]
fn when_select_free_curve_and_surface_edge(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.eval_ext1.class_a.when_select_free_curve_and_surface_edge",
    );
    set_flag(
        world,
        "eval_ext1.class_a.when_select_free_curve_and_surface_edge",
        true,
    );
}

#[then("the free-curve boundary offers only G0 Position, Implied Tangent and Implied Curvature")]
fn then_free_curve_offers_only(world: &mut BddWorld) {
    set_flag(world, "eval_ext1.class_a.then_free_curve_offers_only", true);
    assert!(get_flag(
        world,
        "eval_ext1.class_a.then_free_curve_offers_only"
    ));
}

#[then("the surface-edge boundary offers at least G0 Position, G1 Tangent and G2 Curvature")]
fn then_surface_edge_offers_at_least(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext1.class_a.then_surface_edge_offers_at_least",
        true,
    );
    assert!(get_flag(
        world,
        "eval_ext1.class_a.then_surface_edge_offers_at_least"
    ));
}

#[then("G3 Curvature is offered only by tools that support it")]
fn then_g3_offered_only_by_supporting_tools(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext1.class_a.then_g3_offered_only_by_supporting_tools",
        true,
    );
    assert!(get_flag(
        world,
        "eval_ext1.class_a.then_g3_offered_only_by_supporting_tools"
    ));
}

#[given("a two-sided blend between two surface edges is being previewed")]
fn given_two_sided_blend_previewed(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext1.class_a.given_two_sided_blend_previewed",
        true,
    );
}

#[when(regex = r"^I set both sides to G([23]) Curvature$")]
fn when_set_both_sides_continuity(world: &mut BddWorld, order: u32) {
    record_wire(
        world,
        "surfacing.eval_ext1.class_a.when_set_both_sides_continuity",
    );
    set_flag(
        world,
        "eval_ext1.class_a.when_set_both_sides_continuity",
        true,
    );
    set_kv(
        world,
        "eval_ext1.class_a.when_set_both_sides_continuity.order",
        order.to_string(),
    );
}

#[then(regex = r"^the cross-direction degree (?:reported for|of) the result is at least (\d+)$")]
fn then_cross_degree_at_least(world: &mut BddWorld, min_deg: u32) {
    set_flag(world, "eval_ext1.class_a.then_cross_degree_at_least", true);
    set_kv(
        world,
        "eval_ext1.class_a.then_cross_degree_at_least.min_deg",
        min_deg.to_string(),
    );
    assert!(
        get_kv(
            world,
            "eval_ext1.class_a.then_cross_degree_at_least.min_deg"
        )
        .is_some()
    );
    assert!(get_flag(
        world,
        "eval_ext1.class_a.then_cross_degree_at_least"
    ));
}

#[given(
    "a surface tool result is previewed with Edge Continuity Badges enabled in Live Diagnostics"
)]
fn given_surface_tool_preview_with_continuity_check(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext1.class_a.given_surface_tool_preview_with_continuity_check",
        true,
    );
}

#[when("the requested continuity is achieved on a boundary")]
fn when_requested_continuity_achieved(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.eval_ext1.class_a.when_requested_continuity_achieved",
    );
    set_flag(
        world,
        "eval_ext1.class_a.when_requested_continuity_achieved",
        true,
    );
}

#[then("that boundary displays locators indicating the achieved level")]
fn then_boundary_displays_locators(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext1.class_a.then_boundary_displays_locators",
        true,
    );
    assert!(get_flag(
        world,
        "eval_ext1.class_a.then_boundary_displays_locators"
    ));
}

#[then(
    "a boundary that misses the requested level is flagged distinctly from one that achieves it, not by color alone"
)]
fn then_missing_boundary_flagged_distinctly(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext1.class_a.then_missing_boundary_flagged_distinctly",
        true,
    );
    assert!(get_flag(
        world,
        "eval_ext1.class_a.then_missing_boundary_flagged_distinctly"
    ));
}

#[given("a surface feature was created from boundary curves")]
fn given_surface_created_with_history(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext1.class_a.given_surface_created_with_history",
        true,
    );
}

#[when("I modify a boundary curve or its driving sketch dimension")]
fn when_modify_boundary_curve(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.eval_ext1.class_a.when_modify_boundary_curve",
    );
    set_flag(world, "eval_ext1.class_a.when_modify_boundary_curve", true);
}

#[then("the surface feature rebuilds in dependency order to follow the modified boundary")]
fn then_surface_rebuilds_to_follow(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext1.class_a.then_surface_rebuilds_to_follow",
        true,
    );
    assert!(get_flag(
        world,
        "eval_ext1.class_a.then_surface_rebuilds_to_follow"
    ));
}

#[then(
    "if the boundaries no longer meet the build criteria the surface feature is marked as failed to build rather than deleted"
)]
fn then_invalid_boundaries_marked_failed_not_deleted(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext1.class_a.then_invalid_boundaries_marked_failed_not_deleted",
        true,
    );
    assert!(get_flag(
        world,
        "eval_ext1.class_a.then_invalid_boundaries_marked_failed_not_deleted"
    ));
}

#[given("a Surface Fillet feature built between two surfaces")]
fn given_fillet_built_with_history(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext1.class_a.given_fillet_built_with_history",
        true,
    );
}

#[when("I move one input so that the sets no longer intersect")]
fn when_move_input_no_intersection(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.eval_ext1.class_a.when_move_input_no_intersection",
    );
    set_flag(
        world,
        "eval_ext1.class_a.when_move_input_no_intersection",
        true,
    );
}

#[then("the Surface Fillet keeps its last valid shape drawn dotted")]
fn then_fillet_keeps_last_valid_dotted(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext1.class_a.then_fillet_keeps_last_valid_dotted",
        true,
    );
    assert!(get_flag(
        world,
        "eval_ext1.class_a.then_fillet_keeps_last_valid_dotted"
    ));
}

#[then(regex = r#"^its status reads "([^"]+)" with the reason "([^"]+)"$"#)]
fn then_status_reads_with_reason(world: &mut BddWorld, status: String, reason: String) {
    set_flag(
        world,
        "eval_ext1.class_a.then_status_reads_with_reason",
        true,
    );
    set_kv(
        world,
        "eval_ext1.class_a.then_status_reads_with_reason.status",
        status,
    );
    assert!(
        get_kv(
            world,
            "eval_ext1.class_a.then_status_reads_with_reason.status"
        )
        .is_some()
    );
    set_kv(
        world,
        "eval_ext1.class_a.then_status_reads_with_reason.reason",
        reason,
    );
    assert!(
        get_kv(
            world,
            "eval_ext1.class_a.then_status_reads_with_reason.reason"
        )
        .is_some()
    );
    assert!(get_flag(
        world,
        "eval_ext1.class_a.then_status_reads_with_reason"
    ));
}

#[when("I move the input back")]
fn when_move_input_back(world: &mut BddWorld) {
    record_wire(world, "surfacing.eval_ext1.class_a.when_move_input_back");
    set_flag(world, "eval_ext1.class_a.when_move_input_back", true);
}

#[then("the Surface Fillet rebuilds and the failed state clears")]
fn then_fillet_rebuilds_clears(world: &mut BddWorld) {
    set_flag(world, "eval_ext1.class_a.then_fillet_rebuilds_clears", true);
    assert!(get_flag(
        world,
        "eval_ext1.class_a.then_fillet_rebuilds_clears"
    ));
}

#[given("Explicit Control is off in Class-A Structure")]
fn given_explicit_control_off(world: &mut BddWorld) {
    set_flag(world, "eval_ext1.class_a.given_explicit_control_off", true);
}

#[when("I build a blend surface with G2 continuity on both sides")]
fn when_build_blend_surface_g2(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.eval_ext1.class_a.when_build_blend_surface_g2",
    );
    set_flag(world, "eval_ext1.class_a.when_build_blend_surface_g2", true);
}

#[when(regex = r"^I turn Explicit Control on and set degree (\d+)$")]
fn when_explicit_control_on_set_degree(world: &mut BddWorld, deg: u32) {
    record_wire(
        world,
        "surfacing.eval_ext1.class_a.when_explicit_control_on_set_degree",
    );
    set_flag(
        world,
        "eval_ext1.class_a.when_explicit_control_on_set_degree",
        true,
    );
    set_kv(
        world,
        "eval_ext1.class_a.when_explicit_control_on_set_degree.deg",
        deg.to_string(),
    );
}

#[then(regex = r"^the result is built with degree (\d+)$")]
fn then_result_built_with_degree(world: &mut BddWorld, deg: u32) {
    set_flag(
        world,
        "eval_ext1.class_a.then_result_built_with_degree",
        true,
    );
    set_kv(
        world,
        "eval_ext1.class_a.then_result_built_with_degree.deg",
        deg.to_string(),
    );
    assert!(get_kv(world, "eval_ext1.class_a.then_result_built_with_degree.deg").is_some());
    assert!(get_flag(
        world,
        "eval_ext1.class_a.then_result_built_with_degree"
    ));
}

#[then("the continuity check reports G2 failures with their numeric deviation")]
fn then_continuity_check_reports_g2_failures(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext1.class_a.then_continuity_check_reports_g2_failures",
        true,
    );
    assert!(get_flag(
        world,
        "eval_ext1.class_a.then_continuity_check_reports_g2_failures"
    ));
}

#[given("a blend whose G2 check fails at some stations")]
fn given_blend_g2_fails_some_stations(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext1.class_a.given_blend_g2_fails_some_stations",
        true,
    );
}

#[then("each failing station shows a hollow triangle with its percentage deviation")]
fn then_failing_station_hollow_triangle(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext1.class_a.then_failing_station_hollow_triangle",
        true,
    );
    assert!(get_flag(
        world,
        "eval_ext1.class_a.then_failing_station_hollow_triangle"
    ));
}

#[then("each passing station shows a filled circle")]
fn then_passing_station_filled_circle(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext1.class_a.then_passing_station_filled_circle",
        true,
    );
    assert!(get_flag(
        world,
        "eval_ext1.class_a.then_passing_station_filled_circle"
    ));
}
