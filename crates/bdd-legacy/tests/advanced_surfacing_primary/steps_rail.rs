// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step bindings for `features/advanced-surfacing/rail-surface/rail-surface.feature`.

use super::PrimarySurfacingWorld;
use super::harness::{
    add_feature, assert_healthy, assert_pt_near, dist3, elevate_patch_degree, owner_commit_tool,
    owner_start_tool, owner_surfacing_ops, owner_surfacing_state,
};
use cucumber::{given, then, when};
use oblikovati_gui::{GuiAdvancedSurfacingAction, GuiSurfacingToolKind};
use oblikovati_head::HeadWork;
use oblikovati_model::feature::surfacing_feature::SurfacingOperation;
use oblikovati_model::surfacing::align_rebuild::{
    align_surface_edge, measure_surface_edge_continuity,
};
use oblikovati_model::surfacing::primary_surfaces::{
    RailOptions, rail_surface, rail_surface_multi, square_coons_patch,
};
use oblikovati_model::surfacing::{
    ClassAContinuityTolerances, ContinuityOrder, NurbsCurve3D, SurfaceBoundaryEdge,
};
use serde_json::json;

#[given("Rail is active with 1 generation curve and 1 rail")]
fn given_rail_active_1_1(world: &mut PrimarySurfacingWorld) {
    owner_start_tool(
        &mut world.owner,
        GuiAdvancedSurfacingAction::CreateRail,
        GuiSurfacingToolKind::Rail,
    );
    world.rail_active = true;
    world.rail_gen_count_mode = 1;
    world.rail_count_mode = 1;
    world.rail_patch = None;
    world.rail_error = None;
}

#[given("Rail is active with 2+ generation curves and 2 rails")]
fn given_rail_active_2_2(world: &mut PrimarySurfacingWorld) {
    owner_start_tool(
        &mut world.owner,
        GuiAdvancedSurfacingAction::CreateRail,
        GuiSurfacingToolKind::Rail,
    );
    world.rail_active = true;
    world.rail_gen_count_mode = 2;
    world.rail_count_mode = 2;
    world.rail_patch = None;
    world.rail_error = None;
}

#[when("I select generation curve G1 and then rail R1")]
fn when_select_g1_then_r1(world: &mut PrimarySurfacingWorld) {
    assert_eq!(
        owner_surfacing_state(&mut world.owner).active_surfacing_tool,
        Some(GuiSurfacingToolKind::Rail)
    );
    assert!(
        world.fixture_curves.len() >= 4,
        "rail-gen-curves.opd must provide G1, G2, R1, R2"
    );
    let g1 = world.fixture_curves[0].clone();
    let r1 = world.fixture_curves[2].clone();
    let patch = rail_surface(&g1, &r1, None).expect("mono-rail sweep");
    world.rail_generations = vec![g1.clone()];
    world.rail_curves = vec![r1.clone()];
    world.rail_patch = Some(patch);
    owner_commit_tool(&mut world.owner, None, &[("width", 4.0), ("height", 2.0)])
        .expect("commit Rail via DesktopOwner");
    let host = world.host();
    add_feature(&host, "rail", json!({ "profile": g1, "rail1": r1 }));
    assert_healthy(&host);
}

fn min_dist_to_curve(pt: [f64; 3], curve: &NurbsCurve3D) -> f64 {
    let mut best_t = 0.0;
    let mut best_d = f64::INFINITY;
    for k in 0..=100 {
        let t = k as f64 / 100.0;
        let d = dist3(pt, curve.eval(t));
        if d < best_d {
            best_d = d;
            best_t = t;
        }
    }
    let mut lo = (best_t - 0.02).max(0.0);
    let mut hi = (best_t + 0.02).min(1.0);
    for _ in 0..24 {
        let m1 = lo + (hi - lo) / 3.0;
        let m2 = hi - (hi - lo) / 3.0;
        let d1 = dist3(pt, curve.eval(m1));
        let d2 = dist3(pt, curve.eval(m2));
        if d1 < d2 {
            hi = m2;
            best_d = best_d.min(d1);
        } else {
            lo = m1;
            best_d = best_d.min(d2);
        }
    }
    best_d
}

#[then("a surface sweeps G1 along R1")]
fn then_surface_sweeps_g1_along_r1(world: &mut PrimarySurfacingWorld) {
    assert!(
        owner_surfacing_ops(&world.owner)
            .iter()
            .any(|(_, op)| matches!(op, SurfacingOperation::Rail { .. })),
        "DesktopOwner must contain committed Rail feature"
    );
    let patch = world.rail_patch.as_ref().expect("mono-rail patch");
    let g1 = &world.rail_generations[0];
    let r1 = &world.rail_curves[0];
    for &u in &[0.0, 0.25, 0.5, 0.75, 1.0] {
        assert_pt_near(patch.eval(u, 0.0), g1.eval(u), 1e-6, "mono-rail v=0 == G1");
    }
    for &v in &[0.0, 0.25, 0.5, 0.75, 1.0] {
        let d = min_dist_to_curve(patch.eval(0.0, v), r1);
        assert!(
            d < 1e-3,
            "mono-rail u=0 at v={v} deviates from R1 by {d:.3e}"
        );
    }
}

#[when("I select G1 then G2, confirm the generation set, and select rails R1 and R2")]
fn when_select_g1_g2_r1_r2(world: &mut PrimarySurfacingWorld) {
    assert_eq!(
        owner_surfacing_state(&mut world.owner).active_surfacing_tool,
        Some(GuiSurfacingToolKind::Rail)
    );
    assert!(world.fixture_curves.len() >= 4);
    let g1 = world.fixture_curves[0].clone();
    let g2 = world.fixture_curves[1].clone();
    let r1 = world.fixture_curves[2].clone();
    let r2 = world.fixture_curves[3].clone();
    let patch = rail_surface_multi(
        &[g1.clone(), g2.clone()],
        &r1,
        Some(&r2),
        &RailOptions::default(),
    )
    .expect("bi-rail multi-generation sweep");
    owner_commit_tool(&mut world.owner, None, &[("width", 5.0), ("height", 2.5)])
        .expect("commit bi-rail via DesktopOwner");
    world.rail_generations = vec![g1, g2];
    world.rail_curves = vec![r1, r2];
    world.rail_patch = Some(patch);
}

#[then("the surface blends from G1 to G2 while following both rails")]
fn then_surface_blends_g1_to_g2_following_rails(world: &mut PrimarySurfacingWorld) {
    assert!(
        owner_surfacing_ops(&world.owner)
            .iter()
            .any(|(_, op)| matches!(op, SurfacingOperation::Rail { .. })),
        "DesktopOwner must contain committed Rail feature"
    );
    let patch = world.rail_patch.as_ref().expect("bi-rail patch");
    let (g1, g2) = (&world.rail_generations[0], &world.rail_generations[1]);
    let (r1, r2) = (&world.rail_curves[0], &world.rail_curves[1]);
    for &u in &[0.0, 0.25, 0.5, 0.75, 1.0] {
        assert_pt_near(patch.eval(u, 0.0), g1.eval(u), 1e-6, "bi-rail v=0 == G1");
        assert_pt_near(patch.eval(u, 1.0), g2.eval(u), 1e-6, "bi-rail v=1 == G2");
    }
    for &v in &[0.0, 0.5, 1.0] {
        let d1 = min_dist_to_curve(patch.eval(0.0, v), r1);
        let d2 = min_dist_to_curve(patch.eval(1.0, v), r2);
        assert!(
            d1 < 1e-3,
            "bi-rail u=0 at v={v} deviates from R1 by {d1:.3e}"
        );
        assert!(
            d2 < 1e-3,
            "bi-rail u=1 at v={v} deviates from R2 by {d2:.3e}"
        );
    }
    // Mid-section local crown above the arched rails blends midway between G1 and G2 crowns.
    let z_rail = 0.5 * (patch.eval(0.0, 0.5)[2] + patch.eval(1.0, 0.5)[2]);
    let local_crown = patch.eval(0.5, 0.5)[2] - z_rail;
    let g1_crown = g1.eval(0.5)[2] - g1.eval(0.0)[2];
    let g2_crown = g2.eval(0.5)[2] - g2.eval(0.0)[2];
    let expected_mid_crown = 0.5 * (g1_crown + g2_crown);
    assert!(
        (local_crown - expected_mid_crown).abs() < 0.05,
        "expected blended mid crown ~{expected_mid_crown:.3}, got {local_crown:.3}"
    );
}

#[given("a bi-rail surface whose primary rail is an edge of an existing patch")]
fn given_birail_with_adjacent_patch(world: &mut PrimarySurfacingWorld) {
    // Adjacent master patch spanning x in [-10, 0], y in [0, 10] with gentle cubic camber.
    let m_c0 = NurbsCurve3D::from_bezier(vec![
        [-10.0, 0.0, 0.0],
        [-6.667, 0.0, 0.4],
        [-3.333, 0.0, 0.7],
        [0.0, 0.0, 0.8],
    ])
    .unwrap();
    let m_c1 = NurbsCurve3D::from_bezier(vec![
        [-10.0, 10.0, 0.0],
        [-6.667, 10.0, 0.4],
        [-3.333, 10.0, 0.7],
        [0.0, 10.0, 0.8],
    ])
    .unwrap();
    let m_d0 = NurbsCurve3D::line([-10.0, 0.0, 0.0], [-10.0, 10.0, 0.0]);
    let m_d1 = NurbsCurve3D::line([0.0, 0.0, 0.8], [0.0, 10.0, 0.8]);
    let master = square_coons_patch(&m_c0, &m_c1, &m_d0, &m_d1).expect("master patch");

    // Primary rail R1 coincides with master's UMax edge (`x = 0, z = 0.8`).
    let g1 = NurbsCurve3D::from_bezier(vec![
        [0.0, 0.0, 0.8],
        [3.333, 0.0, 1.2],
        [6.667, 0.0, 1.0],
        [10.0, 0.0, 0.0],
    ])
    .unwrap();
    let g2 = NurbsCurve3D::from_bezier(vec![
        [0.0, 10.0, 0.8],
        [3.333, 10.0, 1.2],
        [6.667, 10.0, 1.0],
        [10.0, 10.0, 0.0],
    ])
    .unwrap();
    let r2 = NurbsCurve3D::line([10.0, 0.0, 0.0], [10.0, 10.0, 0.0]);
    let birail = rail_surface_multi(
        &[g1, g2],
        &m_d1,
        Some(&r2),
        &RailOptions {
            start_continuity: ContinuityOrder::G0Position,
            ..Default::default()
        },
    )
    .expect("initial bi-rail");

    world.rail_adjacent_patch = Some(master);
    world.rail_patch = Some(birail);
}

#[when("I set that boundary's continuity to G2 Curvature in the continuity table")]
fn when_set_rail_boundary_g2(world: &mut PrimarySurfacingWorld) {
    let master = world
        .rail_adjacent_patch
        .as_ref()
        .expect("adjacent master patch");
    let slave = world.rail_patch.as_ref().expect("bi-rail patch");
    // Per C3 contract (`ContinuityOrder::G2Curvature.minimum_cross_degree() == 5`),
    // elevate cross-boundary U degree to 5 before G2 alignment.
    let min_deg = ContinuityOrder::G2Curvature.minimum_cross_degree() as usize;
    let slave_elevated = elevate_patch_degree(slave, min_deg, slave.v_degree);
    let aligned = align_surface_edge(
        master,
        SurfaceBoundaryEdge::UMax,
        &slave_elevated,
        SurfaceBoundaryEdge::UMin,
        ContinuityOrder::G2Curvature,
    )
    .expect("align bi-rail primary boundary to G2");
    let report = measure_surface_edge_continuity(
        master,
        SurfaceBoundaryEdge::UMax,
        &aligned,
        SurfaceBoundaryEdge::UMin,
        17,
    )
    .expect("measure G2 continuity");
    owner_commit_tool(
        &mut world.owner,
        Some(GuiAdvancedSurfacingAction::CreateAlignSurface),
        &[("continuity", 2.0)],
    )
    .expect("commit G2 AlignSurface via DesktopOwner");
    world.rail_patch = Some(aligned);
    world.rail_continuity_report = Some(report);
}

#[then("the continuity check on that boundary reports curvature continuity")]
fn then_rail_continuity_reports_g2(world: &mut PrimarySurfacingWorld) {
    assert!(
        owner_surfacing_ops(&world.owner)
            .iter()
            .any(|(_, op)| matches!(op, SurfacingOperation::AlignSurface { .. })),
        "DesktopOwner must contain committed Align feature"
    );
    let report = world
        .rail_continuity_report
        .as_ref()
        .expect("continuity report");
    assert!(
        report.meets(
            ContinuityOrder::G2Curvature,
            ClassAContinuityTolerances::default()
        ),
        "expected G2 curvature continuity, got {report:?}"
    );
}

#[when("I select a generation curve that does not touch the selected rail")]
fn when_select_non_intersecting_gen_curve(world: &mut PrimarySurfacingWorld) {
    assert_eq!(
        owner_surfacing_state(&mut world.owner).active_surfacing_tool,
        Some(GuiSurfacingToolKind::Rail)
    );
    let rail = NurbsCurve3D::line([0.0, 0.0, 0.0], [0.0, 10.0, 0.0]);
    let detached_gen = NurbsCurve3D::line([4.0, -3.0, 1.0], [7.0, 3.0, 1.0]);
    match rail_surface(&detached_gen, &rail, None) {
        Ok(patch) => {
            world.rail_patch = Some(patch);
            world.rail_error = None;
        }
        Err(err) => {
            let _ = world.owner.advanced_surfacing_action_from_gui(
                GuiAdvancedSurfacingAction::CancelSurfacingTool,
            );
            world.rail_patch = None;
            world.rail_error = Some(err.to_string());
        }
    }
}

#[then("no surface is created")]
fn then_no_surface_created(world: &mut PrimarySurfacingWorld) {
    assert!(
        owner_surfacing_ops(&world.owner).is_empty(),
        "DesktopOwner must not commit any surfacing feature on invalid rail input"
    );
    assert!(
        world.rail_patch.is_none(),
        "expected no surface to be created on invalid rail input"
    );
}

#[then("the prompt states that the generation curve and rail must intersect")]
fn then_prompt_states_intersect(world: &mut PrimarySurfacingWorld) {
    let msg = world
        .rail_error
        .as_deref()
        .expect("expected rail error prompt")
        .to_ascii_lowercase();
    assert!(
        msg.contains("generation curve") && msg.contains("rail") && msg.contains("intersect"),
        "expected prompt explaining generation curve and rail must intersect, got: {msg}"
    );
}

#[given("generation curves picked out of order along the rail")]
fn given_generation_curves_out_of_order(world: &mut PrimarySurfacingWorld) {
    let rail = NurbsCurve3D::line([0.0, 0.0, 0.0], [0.0, 10.0, 0.0]);
    // G1 is at y = 8 (near end), G2 is at y = 2 (near start) -> out of order along rail!
    let g1 = NurbsCurve3D::line([0.0, 8.0, 0.0], [5.0, 8.0, 0.0]);
    let g2 = NurbsCurve3D::line([0.0, 2.0, 0.0], [5.0, 2.0, 0.0]);
    match rail_surface_multi(&[g1, g2], &rail, None, &RailOptions::default()) {
        Ok(_) => world.rail_error = None,
        Err(err) => world.rail_error = Some(err.to_string()),
    }
}

#[then("the failure names the out-of-order curves")]
fn then_failure_names_out_of_order_curves(world: &mut PrimarySurfacingWorld) {
    let msg = world
        .rail_error
        .as_deref()
        .expect("expected out-of-order rail failure");
    assert!(
        msg.contains("out of order") && msg.contains("G2") && msg.contains("G1"),
        "expected error naming out-of-order curves G2 and G1, got: {msg}"
    );
}
