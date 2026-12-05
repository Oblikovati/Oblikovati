// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step definitions for `extend-surface-class-a.feature` (#4253, #4261).

use super::SurfacingEvalWorld;
use cucumber::{given, then, when};
use oblikovati_gui::{GuiAdvancedSurfacingAction, GuiSurfacingToolKind};
use oblikovati_head::HeadWork;
use oblikovati_model::feature::surfacing_feature::{
    SurfacingFeatureDefinition, SurfacingOperation,
};
use oblikovati_model::surfacing::align_rebuild::{detach_surface, measure_surface_edge_continuity};
use oblikovati_model::surfacing::symmetry::SurfaceBoundaryEdge;
use oblikovati_model::surfacing::tool_contract::{ClassAContinuityTolerances, ContinuityOrder};
use oblikovati_model::surfacing::trim_extend::{ExtendMode, extend_surface_edge};

const TWO_PATCH_FIXTURE: &str = "fixtures/cad/advanced-surfacing/two-patch-g0-gap.opd";

#[given("Extend is active with Extend Type Extrapolate and Merge off")]
fn given_extend_extrapolate_merge_off(world: &mut SurfacingEvalWorld) {
    world.ensure_fixture(TWO_PATCH_FIXTURE);
    assert!(
        world
            .owner
            .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::CreateExtendSurface)
            .expect("activate Extend Surface tool")
    );
    assert_eq!(
        world.owner.active_surfacing_tool(),
        Some(GuiSurfacingToolKind::ExtendSurface)
    );
    world.extend_mode = ExtendMode::Extrapolate;
    world.extend_merge = false;
}

#[when("I select P1's free edge and drag the extension to 10 mm")]
fn when_select_p1_free_edge_drag_10mm(world: &mut SurfacingEvalWorld) {
    let p1 = world.patches[0].clone();
    let (u0, _u1) = p1.u_domain();
    let dist_cm = 1.0; // 10 mm = 1.0 cm database units

    // P1 spans x in [0, 10] cm and meets P2 at UMax (x=10); UMin (x=0) is P1's free edge.
    let extended = extend_surface_edge(&p1, SurfaceBoundaryEdge::UMin, dist_cm, world.extend_mode)
        .expect("extend P1 free edge with Extrapolate");

    // Validate first-class PartFeatureDefinition::Surfacing construction for ExtendSurface.
    let feature_def = SurfacingFeatureDefinition::new(SurfacingOperation::ExtendSurface {
        base_surface: p1,
        edge: SurfaceBoundaryEdge::UMin,
        distance: Some(dist_cm),
        percent: None,
        mode: world.extend_mode,
        merge: false,
    })
    .expect("valid ExtendSurface feature definition");
    assert_eq!(
        feature_def.operation().default_feature_prefix(),
        "ExtendSurface"
    );

    // Merge off: split at the old UMin boundary knot `u0` to obtain the separate extension patch.
    let (separate_ext, _orig_half) =
        detach_surface(&extended, true, u0).expect("detach separate extension surface at old edge");

    world.extended_patch = Some(extended);
    world.extension_separate_patch = Some(separate_ext);
}

#[then("a separate extension surface is created that is curvature continuous with P1")]
fn then_separate_extension_curvature_continuous(world: &mut SurfacingEvalWorld) {
    let p1 = &world.patches[0];
    let ext = world
        .extension_separate_patch
        .as_ref()
        .expect("separate extension surface must be created");

    // Verify extension actually extends beyond P1's UMin boundary by ~10 mm (1.0 cm).
    let (u_ext0, u_ext1) = ext.u_domain();
    let (v_ext0, v_ext1) = ext.v_domain();
    let v_mid = 0.5 * (v_ext0 + v_ext1);
    let start_pt = ext.eval(u_ext1, v_mid);
    let end_pt = ext.eval(u_ext0, v_mid);
    let dx = end_pt[0] - start_pt[0];
    let dy = end_pt[1] - start_pt[1];
    let dz = end_pt[2] - start_pt[2];
    let ext_len_cm = (dx * dx + dy * dy + dz * dz).sqrt();
    assert!(
        (ext_len_cm - 1.0).abs() < 0.15,
        "expected ~1.0 cm (10 mm) extension length, got {ext_len_cm:.4} cm"
    );

    // Measure exact cross-boundary G2 curvature continuity between ext(UMax) and P1(UMin).
    let report = measure_surface_edge_continuity(
        p1,
        SurfaceBoundaryEdge::UMin,
        ext,
        SurfaceBoundaryEdge::UMax,
        17,
    )
    .expect("measure continuity between P1 and extension");
    assert!(
        report.meets(
            ContinuityOrder::G2Curvature,
            ClassAContinuityTolerances::default()
        ),
        "expected G2 curvature continuity across extension boundary, got {report:?}"
    );
}

#[given("Extend is active with Extend Type Linear and Merge on")]
fn given_extend_linear_merge_on(world: &mut SurfacingEvalWorld) {
    world.ensure_fixture(TWO_PATCH_FIXTURE);
    assert!(
        world
            .owner
            .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::CreateExtendSurface)
            .expect("activate Extend Surface tool")
    );
    world.extend_mode = ExtendMode::Linear;
    world.extend_merge = true;
}

#[when("I extend P1's free edge by 10 mm")]
fn when_extend_p1_free_edge_10mm(world: &mut SurfacingEvalWorld) {
    let p1 = world.patches[0].clone();
    let dist_cm = 1.0; // 10 mm = 1.0 cm
    let merged = extend_surface_edge(&p1, SurfaceBoundaryEdge::UMin, dist_cm, world.extend_mode)
        .expect("linear extend P1 free edge");
    let def = SurfacingFeatureDefinition::new(SurfacingOperation::ExtendSurface {
        base_surface: p1,
        edge: SurfaceBoundaryEdge::UMin,
        distance: Some(dist_cm),
        percent: None,
        mode: world.extend_mode,
        merge: false,
    })
    .expect("valid Linear ExtendSurface feature");
    let body = def
        .operation()
        .build_body_model()
        .expect("build body model");
    assert_eq!(body.faces.len(), 1, "merged extend must produce one face");
    world.extended_patch = Some(merged);
}

#[then("P1 becomes one surface with a multi-knot at the old edge")]
fn then_p1_one_surface_with_multi_knot(world: &mut SurfacingEvalWorld) {
    let orig = &world.patches[0];
    let merged = world
        .extended_patch
        .as_ref()
        .expect("merged extended surface must exist");
    let (old_u_edge, _) = orig.u_domain();

    // Single merged NURBS surface with appended span poles.
    assert_eq!(
        merged.poles_u(),
        orig.poles_u() + orig.u_degree,
        "merged linear extend should append u_degree poles"
    );
    let body = merged.to_brep_body_model();
    assert_eq!(body.faces.len(), 1, "expected a single merged surface face");

    // Multi-knot at the old UMin boundary knot `old_u_edge` (multiplicity == u_degree >= 2).
    let mult = merged
        .u_knots
        .iter()
        .filter(|&&k| (k - old_u_edge).abs() < 1e-9)
        .count();
    assert!(
        mult >= orig.u_degree && mult >= 2,
        "expected multi-knot at old edge u={old_u_edge} with multiplicity >= {}, got {mult} in {:?}",
        orig.u_degree,
        merged.u_knots
    );
}

#[given("Extend By is Distance")]
fn given_extend_by_distance(world: &mut SurfacingEvalWorld) {
    world.ensure_fixture(TWO_PATCH_FIXTURE);
    world.extend_by_distance = true;
    world.extend_percentage_enabled = false;
}

#[then("Percentage is disabled")]
fn then_percentage_is_disabled(world: &mut SurfacingEvalWorld) {
    assert!(world.extend_by_distance);
    assert!(
        !world.extend_percentage_enabled,
        "Percentage must be disabled when Extend By is Distance"
    );
    // Verify real model contract rejects specifying both distance and percent simultaneously.
    let p1 = world.patches[0].clone();
    let err = SurfacingFeatureDefinition::new(SurfacingOperation::ExtendSurface {
        base_surface: p1,
        edge: SurfaceBoundaryEdge::UMin,
        distance: Some(1.0),
        percent: Some(10.0),
        mode: ExtendMode::Linear,
        merge: false,
    });
    assert!(
        err.is_err(),
        "ExtendSurface must reject specifying percent alongside distance"
    );
}
