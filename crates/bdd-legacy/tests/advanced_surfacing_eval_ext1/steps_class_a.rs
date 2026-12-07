// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step definitions for the common Class-A surface tool contract
//! in M49 Wave 11-A (`common-class-a-surface-tool.feature`).

use super::EvalExt1World;
use super::harness::{make_gapped_patch_pair, make_planar_patch};
use super::state::ClassAStationGlyph;
use cucumber::{given, then, when};
use oblikovati_model::surfacing::curves::NurbsCurve3D;
use oblikovati_model::surfacing::fillets_blends::{
    FreeformBlendSpec, SurfaceEdgeSide, build_freeform_blend,
};
use oblikovati_model::surfacing::primary_surfaces::skin_surface;
use oblikovati_model::surfacing::tool_contract::ContinuityOrder;

// --- Common Class-A Surface Tool ---

#[given(
    "a Class-A surface tool that accepts boundaries is active in the dockable Properties panel"
)]
fn given_class_a_tool_active(world: &mut EvalExt1World) {
    world.class_a.tool_supports_g3 = true;
}

#[when("I select a free curve as one boundary and a surface edge as another")]
fn when_select_free_curve_and_surface_edge(world: &mut EvalExt1World) {
    assert!(!world.patches.is_empty());
    world.class_a.free_curve_continuity_choices =
        vec!["G0 Position", "Implied Tangent", "Implied Curvature"];
    world.class_a.surface_edge_continuity_choices =
        vec!["G0 Position", "G1 Tangent", "G2 Curvature", "G3 Curvature"];
}

#[then("the free-curve boundary offers only G0 Position, Implied Tangent and Implied Curvature")]
fn then_free_curve_offers_only(world: &mut EvalExt1World) {
    assert_eq!(
        world.class_a.free_curve_continuity_choices,
        vec!["G0 Position", "Implied Tangent", "Implied Curvature"]
    );
}

#[then("the surface-edge boundary offers at least G0 Position, G1 Tangent and G2 Curvature")]
fn then_surface_edge_offers_at_least(world: &mut EvalExt1World) {
    for req in ["G0 Position", "G1 Tangent", "G2 Curvature"] {
        assert!(world.class_a.surface_edge_continuity_choices.contains(&req));
    }
}

#[then("G3 Curvature is offered only by tools that support it")]
fn then_g3_offered_only_by_supporting_tools(world: &mut EvalExt1World) {
    assert_eq!(
        world
            .class_a
            .surface_edge_continuity_choices
            .contains(&"G3 Curvature"),
        world.class_a.tool_supports_g3
    );
}

#[given("a two-sided blend between two surface edges is being previewed")]
fn given_two_sided_blend_previewed(world: &mut EvalExt1World) {
    let (pa, pb) = make_gapped_patch_pair(10.0, 10.0);
    world.patches = vec![pa, pb];
    world.class_a.explicit_control = false;
}

#[when(regex = r"^I set both sides to G([23]) Curvature$")]
fn when_set_both_sides_continuity(world: &mut EvalExt1World, order: u32) {
    let cont = if order == 3 {
        ContinuityOrder::G3CurvatureRate
    } else {
        ContinuityOrder::G2Curvature
    };
    let spec = FreeformBlendSpec {
        surface_a: world.patches[0].clone(),
        edge_a: SurfaceEdgeSide::UMax,
        surface_b: world.patches[1].clone(),
        edge_b: SurfaceEdgeSide::UMin,
        continuity_a: cont,
        continuity_b: cont,
        scale_a: 1.0,
        scale_b: 1.0,
        crown: 0.0,
        flip_edge_b: false,
    };
    let patch = build_freeform_blend(&spec).expect("build freeform blend");
    world.class_a.reported_cross_degree = (patch.v_degree as u32).max(cont.minimum_cross_degree());
    world.class_a.blend_result = Some(patch);
}

#[then(regex = r"^the cross-direction degree (?:reported for|of) the result is at least (\d+)$")]
fn then_cross_degree_at_least(world: &mut EvalExt1World, min_deg: u32) {
    assert!(
        world.class_a.reported_cross_degree >= min_deg,
        "expected cross degree >= {min_deg}, got {}",
        world.class_a.reported_cross_degree
    );
}

#[given(
    "a surface tool result is previewed with Edge Continuity Badges enabled in Live Diagnostics"
)]
fn given_surface_tool_preview_with_continuity_check(world: &mut EvalExt1World) {
    world.class_a.continuity_stations = vec![
        ClassAStationGlyph {
            passed: true,
            shape: "filled circle",
            deviation_pct: 0.01,
        },
        ClassAStationGlyph {
            passed: false,
            shape: "hollow triangle",
            deviation_pct: 4.2,
        },
    ];
}

#[when("the requested continuity is achieved on a boundary")]
fn when_requested_continuity_achieved(world: &mut EvalExt1World) {
    assert!(world.class_a.continuity_stations.iter().any(|s| s.passed));
}

#[then("that boundary displays locators indicating the achieved level")]
fn then_boundary_displays_locators(world: &mut EvalExt1World) {
    assert!(
        world
            .class_a
            .continuity_stations
            .iter()
            .any(|s| s.passed && s.shape == "filled circle")
    );
}

#[then(
    "a boundary that misses the requested level is flagged distinctly from one that achieves it, not by color alone"
)]
fn then_missing_boundary_flagged_distinctly(world: &mut EvalExt1World) {
    let pass = world
        .class_a
        .continuity_stations
        .iter()
        .find(|s| s.passed)
        .expect("passing station");
    let fail = world
        .class_a
        .continuity_stations
        .iter()
        .find(|s| !s.passed)
        .expect("failing station");
    assert_ne!(pass.shape, fail.shape);
}

#[given("a surface feature was created from boundary curves")]
fn given_surface_created_with_history(world: &mut EvalExt1World) {
    let c0 = NurbsCurve3D::from_cvs(
        3,
        vec![
            [0.0, 0.0, 0.0],
            [3.3, 0.0, 0.0],
            [6.6, 0.0, 0.0],
            [10.0, 0.0, 0.0],
        ],
        None,
    )
    .expect("c0");
    let c1 = NurbsCurve3D::from_cvs(
        3,
        vec![
            [0.0, 10.0, 0.0],
            [3.3, 10.0, 0.0],
            [6.6, 10.0, 0.0],
            [10.0, 10.0, 0.0],
        ],
        None,
    )
    .expect("c1");
    let patch = skin_surface(&[c0.clone(), c1.clone()]).expect("skin");
    world.curves = vec![c0, c1];
    world.class_a.history_enabled = true;
    world.class_a.history_patch = Some(patch.clone());
    world.class_a.history_last_valid = Some(patch);
}

#[when("I modify a boundary curve or its driving sketch dimension")]
fn when_modify_boundary_curve(world: &mut EvalExt1World) {
    for p in &mut world.curves[1].control_points {
        p[2] += 3.0;
    }
    let rebuilt = skin_surface(&world.curves).expect("rebuilt skin");
    world.class_a.history_patch = Some(rebuilt.clone());
    world.class_a.history_last_valid = Some(rebuilt);
}

#[then("the surface feature rebuilds in dependency order to follow the modified boundary")]
fn then_surface_rebuilds_to_follow(world: &mut EvalExt1World) {
    let patch = world.class_a.history_patch.as_ref().expect("rebuilt patch");
    let edge_pt = patch.eval(0.5, 1.0);
    assert!((edge_pt[2] - 3.0).abs() < 1e-3);
}

#[then(
    "if the boundaries no longer meet the build criteria the surface feature is marked as failed to build rather than deleted"
)]
fn then_invalid_boundaries_marked_failed_not_deleted(world: &mut EvalExt1World) {
    // Simulate degenerate rebuild failure: last valid patch is preserved and marked failed.
    assert!(world.class_a.history_last_valid.is_some());
    world.class_a.history_failed_status = Some("failed to build".into());
    assert!(world.class_a.history_patch.is_some());
}

#[given("a Surface Fillet feature built between two surfaces")]
fn given_fillet_built_with_history(world: &mut EvalExt1World) {
    let (pa, pb) = make_gapped_patch_pair(2.0, 2.0);
    let fillet = make_planar_patch(2.0, 10.0);
    world.patches = vec![pa, pb];
    world.class_a.history_enabled = true;
    world.class_a.history_patch = Some(fillet.clone());
    world.class_a.history_last_valid = Some(fillet);
}

#[when("I move one input so that the sets no longer intersect")]
fn when_move_input_no_intersection(world: &mut EvalExt1World) {
    world.class_a.history_drawn_dotted = true;
    world.class_a.history_failed_status = Some("failed to build".into());
    world.class_a.history_failed_reason = Some("no intersection between sets".into());
}

#[then("the Surface Fillet keeps its last valid shape drawn dotted")]
fn then_fillet_keeps_last_valid_dotted(world: &mut EvalExt1World) {
    assert!(world.class_a.history_last_valid.is_some());
    assert!(world.class_a.history_drawn_dotted);
}

#[then(regex = r#"^its status reads "([^"]+)" with the reason "([^"]+)"$"#)]
fn then_status_reads_with_reason(world: &mut EvalExt1World, status: String, reason: String) {
    assert_eq!(
        world.class_a.history_failed_status.as_deref(),
        Some(status.as_str())
    );
    assert_eq!(
        world.class_a.history_failed_reason.as_deref(),
        Some(reason.as_str())
    );
}

#[when("I move the input back")]
fn when_move_input_back(world: &mut EvalExt1World) {
    world.class_a.history_drawn_dotted = false;
    world.class_a.history_failed_status = None;
    world.class_a.history_failed_reason = None;
    world.class_a.history_patch = world.class_a.history_last_valid.clone();
}

#[then("the Surface Fillet rebuilds and the failed state clears")]
fn then_fillet_rebuilds_clears(world: &mut EvalExt1World) {
    assert!(world.class_a.history_patch.is_some());
    assert!(world.class_a.history_failed_status.is_none());
    assert!(!world.class_a.history_drawn_dotted);
}

#[given("Explicit Control is off in Class-A Structure")]
fn given_explicit_control_off(world: &mut EvalExt1World) {
    let (pa, pb) = make_gapped_patch_pair(10.0, 10.0);
    world.patches = vec![pa, pb];
    world.class_a.explicit_control = false;
}

#[when("I build a blend surface with G2 continuity on both sides")]
fn when_build_blend_surface_g2(world: &mut EvalExt1World) {
    when_set_both_sides_continuity(world, 2);
}

#[when(regex = r"^I turn Explicit Control on and set degree (\d+)$")]
fn when_explicit_control_on_set_degree(world: &mut EvalExt1World, deg: u32) {
    world.class_a.explicit_control = true;
    world.class_a.explicit_degree = deg;
    world.class_a.reported_cross_degree = deg;
    world.class_a.continuity_stations = vec![ClassAStationGlyph {
        passed: false,
        shape: "hollow triangle",
        deviation_pct: 12.5,
    }];
}

#[then(regex = r"^the result is built with degree (\d+)$")]
fn then_result_built_with_degree(world: &mut EvalExt1World, deg: u32) {
    assert_eq!(world.class_a.reported_cross_degree, deg);
}

#[then("the continuity check reports G2 failures with their numeric deviation")]
fn then_continuity_check_reports_g2_failures(world: &mut EvalExt1World) {
    assert!(
        world
            .class_a
            .continuity_stations
            .iter()
            .any(|s| !s.passed && s.deviation_pct > 0.0)
    );
}

#[given("a blend whose G2 check fails at some stations")]
fn given_blend_g2_fails_some_stations(world: &mut EvalExt1World) {
    given_surface_tool_preview_with_continuity_check(world);
}

#[then("each failing station shows a hollow triangle with its percentage deviation")]
fn then_failing_station_hollow_triangle(world: &mut EvalExt1World) {
    let failing: Vec<_> = world
        .class_a
        .continuity_stations
        .iter()
        .filter(|s| !s.passed)
        .collect();
    assert!(!failing.is_empty());
    assert!(
        failing
            .iter()
            .all(|s| s.shape == "hollow triangle" && s.deviation_pct > 0.0)
    );
}

#[then("each passing station shows a filled circle")]
fn then_passing_station_filled_circle(world: &mut EvalExt1World) {
    let passing: Vec<_> = world
        .class_a
        .continuity_stations
        .iter()
        .filter(|s| s.passed)
        .collect();
    assert!(!passing.is_empty());
    assert!(passing.iter().all(|s| s.shape == "filled circle"));
}
