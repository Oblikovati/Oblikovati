// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step definitions for `rebuild-surface.feature` (#4254, #4261).

use super::SurfacingEvalWorld;
use cucumber::{given, then, when};
use oblikovati_gui::{GuiAdvancedSurfacingAction, GuiSurfacingToolKind};
use oblikovati_head::HeadWork;
use oblikovati_model::feature::surfacing_feature::{
    SurfacingFeatureDefinition, SurfacingOperation,
};
use oblikovati_model::surfacing::align_rebuild::rebuild_surface;

const RATIONAL_FIXTURE: &str = "fixtures/cad/advanced-surfacing/rational-patch.opd";
const NOISY_FIXTURE: &str = "fixtures/cad/advanced-surfacing/noisy-patch.opd";

#[given("Rebuild Surface is active with Rebuild Type Rebuild")]
fn given_rebuild_surface_active(world: &mut SurfacingEvalWorld) {
    world.ensure_fixture(RATIONAL_FIXTURE);
    assert!(
        world
            .owner
            .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::CreateRebuildSurface)
            .expect("activate Rebuild Surface tool")
    );
    assert_eq!(
        world.owner.active_surfacing_tool(),
        Some(GuiSurfacingToolKind::RebuildSurface)
    );
    world.rebuild_non_rational = false;
    world.rebuild_reduce_tolerance_mm = None;
}

#[when("I set degree 5 x 5 with 2 x 2 spans and confirm")]
fn when_set_degree_5x5_2x2_spans(world: &mut SurfacingEvalWorld) {
    let base = world.patches[0].clone();
    let result = rebuild_surface(&base, 5, 5, 2, 2).expect("rebuild surface to 5x5 deg 2x2 spans");

    // Validate first-class PartFeatureDefinition::Surfacing construction for RebuildSurface.
    let def = SurfacingFeatureDefinition::new(SurfacingOperation::RebuildSurface {
        base_surface: base,
        u_degree: 5,
        v_degree: 5,
        u_spans: 2,
        v_spans: 2,
        non_rational: false,
        max_deviation: None,
    })
    .expect("valid RebuildSurface feature definition");
    assert_eq!(def.operation().default_feature_prefix(), "RebuildSurface");

    world.rebuild_result = Some(result);
}

#[then("the result is degree 5 x 5 with 2 x 2 spans")]
fn then_result_is_degree_5x5_2x2_spans(world: &mut SurfacingEvalWorld) {
    let res = world
        .rebuild_result
        .as_ref()
        .expect("rebuild result must exist");
    let p = &res.patch;
    assert_eq!(p.u_degree, 5, "expected U degree 5");
    assert_eq!(p.v_degree, 5, "expected V degree 5");
    let u_spans = p.poles_u() - p.u_degree;
    let v_spans = p.poles_v() - p.v_degree;
    assert_eq!(u_spans, 2, "expected 2 U spans");
    assert_eq!(v_spans, 2, "expected 2 V spans");
}

#[then("its maximum deviation from the original is reported")]
fn then_max_deviation_reported(world: &mut SurfacingEvalWorld) {
    let res = world
        .rebuild_result
        .as_ref()
        .expect("rebuild result must exist");
    assert!(
        res.max_deviation.is_finite() && res.max_deviation >= 0.0,
        "expected finite non-negative max_deviation, got {}",
        res.max_deviation
    );
}

#[given("Rebuild Surface with Rebuild Type Non-rational")]
fn given_rebuild_non_rational(world: &mut SurfacingEvalWorld) {
    world.ensure_fixture(RATIONAL_FIXTURE);
    assert!(
        world
            .owner
            .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::CreateRebuildSurface)
            .expect("activate Rebuild Surface tool")
    );
    world.rebuild_non_rational = true;
}

#[when("I rebuild the rational patch")]
fn when_rebuild_rational_patch(world: &mut SurfacingEvalWorld) {
    let rational = &world.patches[0];
    assert!(
        rational.weights.is_some(),
        "rational-patch.opd input must have explicit rational weights"
    );
    let result =
        rebuild_surface(rational, 3, 3, 4, 4).expect("rebuild rational patch as non-rational");
    world.rebuild_result = Some(result);
}

#[then("all control point weights equal 1")]
fn then_all_control_point_weights_equal_1(world: &mut SurfacingEvalWorld) {
    let res = world
        .rebuild_result
        .as_ref()
        .expect("rebuilt patch must exist");
    match &res.patch.weights {
        None => {} // Implicit uniform unit weights (1.0 everywhere)
        Some(ws) => {
            for (iu, row) in ws.iter().enumerate() {
                for (iv, &w) in row.iter().enumerate() {
                    assert!(
                        (w - 1.0).abs() < 1e-12,
                        "expected weight 1.0 at ({iu}, {iv}), got {w}"
                    );
                }
            }
        }
    }
}

#[given("Reduce Spans with Tolerance 0.01")]
fn given_reduce_spans_tol_001(world: &mut SurfacingEvalWorld) {
    world.ensure_fixture(NOISY_FIXTURE);
    world.rebuild_reduce_tolerance_mm = Some(0.01);
}

#[when("I rebuild a surface")]
fn when_rebuild_a_surface(world: &mut SurfacingEvalWorld) {
    let base = &world.patches[0];
    let tol_mm = world.rebuild_reduce_tolerance_mm.unwrap_or(0.01);
    let tol_cm = tol_mm / 10.0;
    let orig_u_spans = base.poles_u() - base.u_degree;
    let orig_v_spans = base.poles_v() - base.v_degree;

    // Reduce spans iteratively while keeping max_deviation within tolerance.
    let mut chosen = None;
    for spans in 1..=orig_u_spans.max(orig_v_spans) {
        let candidate = rebuild_surface(
            base,
            base.u_degree,
            base.v_degree,
            spans.min(orig_u_spans),
            spans.min(orig_v_spans),
        )
        .expect("candidate rebuild");
        if candidate.max_deviation <= tol_cm {
            chosen = Some(candidate);
            break;
        }
    }
    let result = chosen.unwrap_or_else(|| {
        rebuild_surface(
            base,
            base.u_degree,
            base.v_degree,
            orig_u_spans,
            orig_v_spans,
        )
        .expect("exact-span fallback rebuild")
    });
    world.rebuild_result = Some(result);
}

#[then("a Max Deviation value of at most 0.01 mm is shown")]
fn then_max_deviation_at_most_001_mm(world: &mut SurfacingEvalWorld) {
    let res = world
        .rebuild_result
        .as_ref()
        .expect("rebuild result must exist");
    let dev_mm = res.max_deviation * 10.0;
    assert!(
        dev_mm.is_finite() && dev_mm <= 0.01 + 1e-9,
        "expected max deviation <= 0.01 mm, got {dev_mm:.6} mm"
    );
}
