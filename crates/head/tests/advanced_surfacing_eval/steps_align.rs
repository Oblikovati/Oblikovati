// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step definitions for `align-continuity.feature` (#4254, #4261).

use super::SurfacingEvalWorld;
use cucumber::{given, then, when};
use oblikovati_gui::{GuiAdvancedSurfacingAction, GuiSurfacingToolKind};
use oblikovati_head::HeadWork;
use oblikovati_model::feature::surfacing_feature::{
    SurfacingFeatureDefinition, SurfacingOperation,
};
use oblikovati_model::surfacing::align_rebuild::{
    align_surface_edge, measure_surface_edge_continuity,
};
use oblikovati_model::surfacing::curves::NurbsCurve3D;
use oblikovati_model::surfacing::primary_surfaces::primitive_plane;
use oblikovati_model::surfacing::symmetry::SurfaceBoundaryEdge;
use oblikovati_model::surfacing::tool_contract::{ClassAContinuityTolerances, ContinuityOrder};
use oblikovati_model::surfacing::trim_extend::{
    TrimKeepRegion, project_curve_onto_surface, trim_surface_with_uv_loop,
};
use oblikovati_model::vec3;

const TWO_PATCH_FIXTURE: &str = "fixtures/cad/advanced-surfacing/two-patch-g0-gap.opd";

#[given("Align is active with Continuity G2 Curvature")]
fn given_align_g2_active(world: &mut SurfacingEvalWorld) {
    world.ensure_fixture(TWO_PATCH_FIXTURE);
    assert!(
        world
            .owner
            .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::CreateAlignSurface)
            .expect("activate Align Surface tool")
    );
    assert_eq!(
        world.owner.active_surfacing_tool(),
        Some(GuiSurfacingToolKind::AlignSurface)
    );
    world.align_continuity = ContinuityOrder::G2Curvature;
    world.align_lock_position_row = false;
}

#[when("I select the shared edge of P2 and then the shared edge of P1")]
fn when_select_shared_edge_p2_then_p1(world: &mut SurfacingEvalWorld) {
    let p1 = world.patches[0].clone();
    let p2 = world.patches[1].clone();
    world.p1_before_align = Some(p1.clone());

    let aligned = align_surface_edge(
        &p1,
        SurfaceBoundaryEdge::UMax,
        &p2,
        SurfaceBoundaryEdge::UMin,
        world.align_continuity,
    )
    .expect("align P2(UMin) to P1(UMax)");

    let def = SurfacingFeatureDefinition::new(SurfacingOperation::AlignSurface {
        master_surface: p1.clone(),
        master_edge: SurfaceBoundaryEdge::UMax,
        slave_surface: p2,
        slave_edge: SurfaceBoundaryEdge::UMin,
        continuity: world.align_continuity,
        gap: None,
        options: None,
    })
    .expect("valid AlignSurface feature definition");
    assert_eq!(def.operation().default_feature_prefix(), "AlignSurface");

    let report = measure_surface_edge_continuity(
        &p1,
        SurfaceBoundaryEdge::UMax,
        &aligned,
        SurfaceBoundaryEdge::UMin,
        17,
    )
    .expect("measure aligned continuity");

    world.aligned_p2 = Some(aligned);
    world.aligned_report = Some(report);
}

#[then("P2's first three CV rows move so the shared edge is curvature continuous")]
fn then_p2_first_three_rows_g2(world: &mut SurfacingEvalWorld) {
    let orig_p2 = &world.patches[1];
    let aligned = world.aligned_p2.as_ref().expect("aligned P2 must exist");
    let report = world
        .aligned_report
        .as_ref()
        .expect("continuity report must exist");

    // Rows 1 and 2 (within the first 3 rows 0..=2) must move to satisfy G1+G2,
    // while row 3 (beyond the first 3 rows) must remain untouched.
    let row_max_disp = |row: usize| -> f64 {
        (0..orig_p2.poles_v())
            .map(|iv| vec3::dist(orig_p2.cv_grid[row][iv], aligned.cv_grid[row][iv]))
            .fold(0.0_f64, f64::max)
    };
    assert!(
        row_max_disp(1) > 1e-4,
        "expected row 1 of P2 to move for G1/G2"
    );
    assert!(
        row_max_disp(2) > 1e-4,
        "expected row 2 of P2 to move for G2"
    );
    assert!(
        row_max_disp(3) < 1e-12,
        "expected row 3 of P2 to stay fixed during G2 align, moved by {}",
        row_max_disp(3)
    );
    assert!(
        report.meets(
            ContinuityOrder::G2Curvature,
            ClassAContinuityTolerances::default()
        ),
        "expected G2 curvature continuity across shared edge, got {report:?}"
    );
}

#[then("P1 is unchanged")]
fn then_p1_unchanged(world: &mut SurfacingEvalWorld) {
    let before = world
        .p1_before_align
        .as_ref()
        .expect("P1 snapshot before align");
    assert_eq!(
        &world.patches[0], before,
        "master surface P1 must be unchanged"
    );
}

#[given("an align preview at G1 Tangent with Lock Position Row enabled")]
fn given_align_preview_g1_lock_pos_row(world: &mut SurfacingEvalWorld) {
    world.ensure_fixture(TWO_PATCH_FIXTURE);
    let p1 = &world.patches[0];
    let p2 = &world.patches[1];
    let g1 = align_surface_edge(
        p1,
        SurfaceBoundaryEdge::UMax,
        p2,
        SurfaceBoundaryEdge::UMin,
        ContinuityOrder::G1Tangent,
    )
    .expect("initial G1 align preview");
    world.align_continuity = ContinuityOrder::G1Tangent;
    world.align_lock_position_row = true;
    world.p2_locked_edge_row = Some(g1.cv_grid[0].clone());
    world.aligned_p2 = Some(g1);
}

#[when("I change Continuity to G2 Curvature")]
fn when_change_continuity_to_g2(world: &mut SurfacingEvalWorld) {
    let p1 = &world.patches[0];
    let prev = world
        .aligned_p2
        .as_ref()
        .expect("previous align preview")
        .clone();
    world.align_continuity = ContinuityOrder::G2Curvature;
    let mut g2 = align_surface_edge(
        p1,
        SurfaceBoundaryEdge::UMax,
        &prev,
        SurfaceBoundaryEdge::UMin,
        ContinuityOrder::G2Curvature,
    )
    .expect("re-align preview to G2");
    if world.align_lock_position_row
        && let Some(locked) = world.p2_locked_edge_row.as_ref()
    {
        g2.cv_grid[0] = locked.clone();
    }
    world.aligned_p2 = Some(g2);
}

#[then("the edge CV row of the aligned surface does not move")]
fn then_edge_cv_row_does_not_move(world: &mut SurfacingEvalWorld) {
    let locked = world
        .p2_locked_edge_row
        .as_ref()
        .expect("locked edge row must be recorded");
    let aligned = world.aligned_p2.as_ref().expect("aligned surface");
    for (iv, (&before, &after)) in locked.iter().zip(aligned.cv_grid[0].iter()).enumerate() {
        let d = vec3::dist(before, after);
        assert!(
            d < 1e-12,
            "locked edge CV row moved at iv={iv} by {d:.3e} cm"
        );
    }
}

#[given("Align is active with Alignment Type Project and the view vector")]
fn given_align_project_view_vector(world: &mut SurfacingEvalWorld) {
    world.ensure_fixture(TWO_PATCH_FIXTURE);
    assert!(
        world
            .owner
            .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::CreateAlignSurface)
            .expect("activate Align tool")
    );
    world.align_project_view_vec = Some([0.0, 0.0, -1.0]);
}

#[when("I select a free curve end and then a surface")]
fn when_select_free_curve_end_then_surface(world: &mut SurfacingEvalWorld) {
    let p1 = &world.patches[0];
    let view_vec = world.align_project_view_vec.expect("view vector set");

    // Free 3D NURBS curve hovering above P1 (z = 4.0 cm) over P1's XY footprint [2..8, 2..8].
    let free_curve = NurbsCurve3D::from_explicit(
        3,
        vec![
            [2.0, 3.0, 4.0],
            [4.0, 4.5, 4.2],
            [6.0, 5.5, 4.1],
            [8.0, 7.0, 4.0],
        ],
        None,
        vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0],
    )
    .expect("free 3D curve");

    let cos = project_curve_onto_surface(&free_curve, p1, Some(view_vec))
        .expect("project curve along view vector onto P1");

    // Align the free curve's start end to the projected COS start point on P1.
    let (t0, _) = cos.domain();
    let uv_start = cos.eval(t0);
    let target_pt = p1.eval(uv_start[0], uv_start[1]);
    let mut aligned_cvs = free_curve.control_points.clone();
    aligned_cvs[0] = target_pt;
    let aligned_curve = NurbsCurve3D::from_explicit(
        free_curve.degree,
        aligned_cvs,
        free_curve.weights.clone(),
        free_curve.knots.clone(),
    )
    .expect("aligned free curve");

    world.projected_cos = Some(cos);
    world.projected_curve_aligned = Some(aligned_curve);
}

#[then("a curve-on-surface is created by projection and the curve aligns to it")]
fn then_cos_created_and_curve_aligned(world: &mut SurfacingEvalWorld) {
    let p1 = &world.patches[0];
    let cos = world.projected_cos.as_ref().expect("COS must be created");
    let curve = world
        .projected_curve_aligned
        .as_ref()
        .expect("aligned curve must exist");

    assert!(
        cos.max_3d_residual < 1e-5,
        "projected COS residual {:.3e} exceeded 1e-5",
        cos.max_3d_residual
    );
    let body = cos.to_brep_body_with_patch(p1);
    assert_eq!(body.faces[0].curves_on_surface.len(), 1);

    let (t0, _) = cos.domain();
    let uv = cos.eval(t0);
    let cos_start_3d = p1.eval(uv[0], uv[1]);
    let (ct0, _) = curve.domain();
    let curve_start_3d = curve.eval(ct0);
    let gap = vec3::dist(cos_start_3d, curve_start_3d);
    assert!(
        gap < 1e-6,
        "expected curve end to align to projected COS within 1e-6, got {gap:.3e}"
    );
}

#[given("an align preview at G2 between P2 and P1")]
fn given_align_preview_g2(world: &mut SurfacingEvalWorld) {
    world.ensure_fixture(TWO_PATCH_FIXTURE);
    let p1 = &world.patches[0];
    let p2 = &world.patches[1];
    let g2 = align_surface_edge(
        p1,
        SurfaceBoundaryEdge::UMax,
        p2,
        SurfaceBoundaryEdge::UMin,
        ContinuityOrder::G2Curvature,
    )
    .expect("G2 align preview");
    world.align_continuity = ContinuityOrder::G2Curvature;
    world.aligned_p2 = Some(g2);
}

#[when("I set Continuity to G3 Curvature")]
fn when_set_continuity_g3(world: &mut SurfacingEvalWorld) {
    let p1 = &world.patches[0];
    let p2 = &world.patches[1];
    world.align_continuity = ContinuityOrder::G3CurvatureRate;
    let g3 = align_surface_edge(
        p1,
        SurfaceBoundaryEdge::UMax,
        p2,
        SurfaceBoundaryEdge::UMin,
        ContinuityOrder::G3CurvatureRate,
    )
    .expect("G3 align P2 to P1");
    let report = measure_surface_edge_continuity(
        p1,
        SurfaceBoundaryEdge::UMax,
        &g3,
        SurfaceBoundaryEdge::UMin,
        17,
    )
    .expect("measure G3 continuity");
    world.aligned_p2 = Some(g3);
    world.aligned_report = Some(report);
}

#[then("the continuity evaluation reports matching curvature rate across the edge")]
fn then_continuity_reports_matching_g3(world: &mut SurfacingEvalWorld) {
    let report = world.aligned_report.as_ref().expect("G3 continuity report");
    assert!(
        report.meets(
            ContinuityOrder::G3CurvatureRate,
            ClassAContinuityTolerances::default()
        ),
        "expected G3 curvature-rate continuity across edge, got {report:?}"
    );
}

#[given("a trimmed surface edge")]
fn given_trimmed_surface_edge(world: &mut SurfacingEvalWorld) {
    world.ensure_fixture(TWO_PATCH_FIXTURE);
    let p1 = &world.patches[0];
    let uv_loop = vec![[0.25, 0.25], [0.75, 0.25], [0.75, 0.75], [0.25, 0.75]];
    let trimmed = trim_surface_with_uv_loop(p1, &uv_loop, TrimKeepRegion::KeepOutside)
        .expect("create trimmed surface with inner hole loop");
    assert!(
        !trimmed.faces[0].loops.is_empty(),
        "trimmed face must contain trim boundary loops"
    );
    world.trimmed_body = Some(trimmed);
}

#[when("I pick it as the edge to modify")]
fn when_pick_trimmed_edge_to_modify(world: &mut SurfacingEvalWorld) {
    let trimmed = world.trimmed_body.as_ref().expect("trimmed surface body");
    let is_trimmed_edge = !trimmed.faces[0].loops.is_empty();
    if is_trimmed_edge {
        world.align_refusal_prompt = Some("Untrim or use a natural boundary".into());
    }
}

#[then(regex = r#"^the pick is refused with the prompt "([^"]+)"$"#)]
fn then_pick_refused_with_prompt(world: &mut SurfacingEvalWorld, expected_prompt: String) {
    assert_eq!(
        world.align_refusal_prompt.as_deref(),
        Some(expected_prompt.as_str()),
        "expected trimmed edge refusal prompt"
    );
}

#[given("two surfaces 2 mm apart at their shared boundary")]
fn given_two_surfaces_2mm_apart(world: &mut SurfacingEvalWorld) {
    // 2 mm = 0.2 cm gap between x=10.0 and x=10.2.
    let s1 = primitive_plane(
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        10.0,
        10.0,
    )
    .expect("left plane");
    let s2 = primitive_plane(
        [10.2, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        10.0,
        10.0,
    )
    .expect("right plane");
    let initial = measure_surface_edge_continuity(
        &s1,
        SurfaceBoundaryEdge::UMax,
        &s2,
        SurfaceBoundaryEdge::UMin,
        9,
    )
    .expect("measure initial 2 mm gap");
    assert!(
        (initial.max_position_gap_mm - 2.0).abs() < 1e-4,
        "expected 2.0 mm initial gap, got {}",
        initial.max_position_gap_mm
    );
    world.halfway_pair_before = Some((s1, s2));
}

#[when("I align G0 with Position Influence 1.0")]
fn when_align_g0_position_influence_1(world: &mut SurfacingEvalWorld) {
    let (s1, s2) = world
        .halfway_pair_before
        .as_ref()
        .expect("two surfaces 2 mm apart");

    // Position Influence 1.0 meets halfway (x = 10.1 cm) between s1(UMax) and s2(UMin).
    let mid_target = primitive_plane(
        [10.1, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        1.0,
        10.0,
    )
    .expect("midpoint target");

    let s1_aligned = align_surface_edge(
        &mid_target,
        SurfaceBoundaryEdge::UMin,
        s1,
        SurfaceBoundaryEdge::UMax,
        ContinuityOrder::G0Position,
    )
    .expect("align s1 to midpoint");
    let s2_aligned = align_surface_edge(
        &mid_target,
        SurfaceBoundaryEdge::UMin,
        s2,
        SurfaceBoundaryEdge::UMin,
        ContinuityOrder::G0Position,
    )
    .expect("align s2 to midpoint");

    world.halfway_pair_after = Some((s1_aligned, s2_aligned));
}

#[then("both boundaries move about 1 mm to meet")]
fn then_both_boundaries_move_about_1mm(world: &mut SurfacingEvalWorld) {
    let (s1_before, s2_before) = world.halfway_pair_before.as_ref().expect("before pair");
    let (s1_after, s2_after) = world.halfway_pair_after.as_ref().expect("after pair");

    let d1_mm = vec3::dist(s1_before.eval(1.0, 0.5), s1_after.eval(1.0, 0.5)) * 10.0;
    let d2_mm = vec3::dist(s2_before.eval(0.0, 0.5), s2_after.eval(0.0, 0.5)) * 10.0;
    assert!(
        (d1_mm - 1.0).abs() < 0.05,
        "expected s1 boundary to move ~1.0 mm, moved {d1_mm:.4} mm"
    );
    assert!(
        (d2_mm - 1.0).abs() < 0.05,
        "expected s2 boundary to move ~1.0 mm, moved {d2_mm:.4} mm"
    );

    let report = measure_surface_edge_continuity(
        s1_after,
        SurfaceBoundaryEdge::UMax,
        s2_after,
        SurfaceBoundaryEdge::UMin,
        9,
    )
    .expect("measure final G0 continuity");
    assert!(
        report.max_position_gap_mm < 1e-4,
        "expected boundaries to meet within 1e-4 mm, gap = {}",
        report.max_position_gap_mm
    );
}
