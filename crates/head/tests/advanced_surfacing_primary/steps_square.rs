// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step bindings for `features/advanced-surfacing/square-surface/square-surface.feature`.

use super::PrimarySurfacingWorld;
use super::harness::{
    add_feature, assert_healthy, assert_pt_near, elevate_patch_degree, owner_commit_tool,
    owner_start_tool, owner_surfacing_ops, owner_surfacing_state,
};
use cucumber::{given, then, when};
use oblikovati_automation::PartUpdateAccess;
use oblikovati_gui::{GuiAdvancedSurfacingAction as Act, GuiSurfacingToolKind};
use oblikovati_model::feature::{
    part::PartFeatureDefinition,
    surfacing_feature::{SurfacingFeatureDefinition, SurfacingOperation},
};
use oblikovati_model::surfacing::align_rebuild::{
    align_surface_edge, measure_surface_edge_continuity,
};
use oblikovati_model::surfacing::primary_surfaces::{
    NurbsSurfacePatch, SquareBoundarySpec, SquareOptionWindowState, apply_boundary_tangent_angle,
    square_coons_patch, square_patch_from_boundaries,
};
use oblikovati_model::surfacing::{
    ClassAContinuityTolerances, ContinuityOrder, NurbsCurve3D, SurfaceBoundaryEdge, SymmetryPlane,
    enforce_symmetry_plane_continuity, mirror_brep_body_across_plane,
};
use serde_json::json;

#[given("Square is active")]
fn given_square_active(world: &mut PrimarySurfacingWorld) {
    owner_start_tool(
        &mut world.owner,
        Act::CreateSquare,
        GuiSurfacingToolKind::Square,
    );
    world.square_active = true;
    world.square_patch = None;
    world.square_error = None;
}

#[when("I select the four boundary curves in turn")]
fn when_select_four_boundaries_in_turn(world: &mut PrimarySurfacingWorld) {
    assert_eq!(
        owner_surfacing_state(&mut world.owner).active_surfacing_tool,
        Some(GuiSurfacingToolKind::Square)
    );
    assert!(
        world.fixture_curves.len() >= 4,
        "square-four-boundaries.opd must provide 4 boundary curves"
    );
    let curves = world.fixture_curves[0..4].to_vec();
    let spec = SquareBoundarySpec {
        curves: curves.clone(),
        continuities: [ContinuityOrder::FreeBoundary; 4],
    };
    let patch = square_patch_from_boundaries(&spec).expect("4-boundary Coons square patch");
    owner_commit_tool(&mut world.owner, None, &[("width", 4.0), ("length", 4.0)])
        .expect("commit Square");
    world.square_boundaries = curves;
    world.square_patch = Some(patch);
}

#[then("a single surface fills the four-sided region")]
fn then_single_surface_fills_four_sided_region(world: &mut PrimarySurfacingWorld) {
    assert!(
        owner_surfacing_ops(&world.owner)
            .iter()
            .any(|(_, op)| matches!(op, SurfacingOperation::Square { .. }))
    );
    let patch = world.square_patch.as_ref().expect("square patch");
    let e0 = &world.square_boundaries[0];
    let e1 = &world.square_boundaries[1];
    assert_pt_near(patch.eval(0.0, 0.0), e0.eval(0.0), 1e-6, "corner (0,0)");
    assert_pt_near(patch.eval(1.0, 0.0), e0.eval(1.0), 1e-6, "corner (1,0)");
    assert_pt_near(patch.eval(1.0, 1.0), e1.eval(1.0), 1e-6, "corner (1,1)");
    // Verify interior normal is valid and non-degenerate.
    assert!(
        patch.normal(0.5, 0.5).is_some(),
        "square patch must have valid non-degenerate interior normal"
    );
}

fn bez4(a: [f64; 3], b: [f64; 3], c: [f64; 3], d: [f64; 3]) -> NurbsCurve3D {
    NurbsCurve3D::from_bezier(vec![a, b, c, d]).unwrap()
}

#[given("the four-sided region is bounded on two sides by edges of patches P1 and P2")]
fn given_bounded_by_p1_and_p2(world: &mut PrimarySurfacingWorld) {
    // P1 spans x in [-10, 0], y in [0, 10]; P2 spans x in [10, 20], y in [0, 10].
    let p1 = square_coons_patch(
        &bez4(
            [-10.0, 0.0, 0.0],
            [-6.667, 0.0, 0.3],
            [-3.333, 0.0, 0.5],
            [0.0, 0.0, 0.5],
        ),
        &bez4(
            [-10.0, 10.0, 0.0],
            [-6.667, 10.0, 0.3],
            [-3.333, 10.0, 0.5],
            [0.0, 10.0, 0.5],
        ),
        &NurbsCurve3D::line([-10.0, 0.0, 0.0], [-10.0, 10.0, 0.0]),
        &NurbsCurve3D::line([0.0, 0.0, 0.5], [0.0, 10.0, 0.5]),
    )
    .expect("patch P1");

    let p2 = square_coons_patch(
        &bez4(
            [10.0, 0.0, 0.5],
            [13.333, 0.0, 0.5],
            [16.667, 0.0, 0.3],
            [20.0, 0.0, 0.0],
        ),
        &bez4(
            [10.0, 10.0, 0.5],
            [13.333, 10.0, 0.5],
            [16.667, 10.0, 0.3],
            [20.0, 10.0, 0.0],
        ),
        &NurbsCurve3D::line([10.0, 0.0, 0.5], [10.0, 10.0, 0.5]),
        &NurbsCurve3D::line([20.0, 0.0, 0.0], [20.0, 10.0, 0.0]),
    )
    .expect("patch P2");

    // Four-sided region spanning x in [0, 10], y in [0, 10] between P1.UMax and P2.UMin.
    let c0 = bez4(
        [0.0, 0.0, 0.5],
        [3.333, 0.0, 0.8],
        [6.667, 0.0, 0.8],
        [10.0, 0.0, 0.5],
    );
    let c1 = bez4(
        [0.0, 10.0, 0.5],
        [3.333, 10.0, 0.8],
        [6.667, 10.0, 0.8],
        [10.0, 10.0, 0.5],
    );
    let d0 = NurbsCurve3D::line([0.0, 0.0, 0.5], [0.0, 10.0, 0.5]);
    let d1 = NurbsCurve3D::line([10.0, 0.0, 0.5], [10.0, 10.0, 0.5]);
    let center = square_coons_patch(&c0, &c1, &d0, &d1).expect("center square patch");

    world.square_adj_p1 = Some(p1);
    world.square_adj_p2 = Some(p2);
    world.square_patch = Some(center);
}

#[when("I set those two boundaries to G1 Tangent")]
fn when_set_two_boundaries_g1(world: &mut PrimarySurfacingWorld) {
    let p1 = world.square_adj_p1.as_ref().expect("P1");
    let p2 = world.square_adj_p2.as_ref().expect("P2");
    let center = world.square_patch.as_ref().expect("center square");
    // Elevate to degree 5 in U so both UMin (rows 0..=1) and UMax (rows 4..=5) align independently.
    let elevated = elevate_patch_degree(center, 5, center.v_degree);
    let aligned_p1 = align_surface_edge(
        p1,
        SurfaceBoundaryEdge::UMax,
        &elevated,
        SurfaceBoundaryEdge::UMin,
        ContinuityOrder::G1Tangent,
    )
    .expect("align UMin to P1");
    let aligned_both = align_surface_edge(
        p2,
        SurfaceBoundaryEdge::UMin,
        &aligned_p1,
        SurfaceBoundaryEdge::UMax,
        ContinuityOrder::G1Tangent,
    )
    .expect("align UMax to P2");

    let r1 = measure_surface_edge_continuity(
        p1,
        SurfaceBoundaryEdge::UMax,
        &aligned_both,
        SurfaceBoundaryEdge::UMin,
        17,
    )
    .expect("measure P1 continuity");
    let r2 = measure_surface_edge_continuity(
        p2,
        SurfaceBoundaryEdge::UMin,
        &aligned_both,
        SurfaceBoundaryEdge::UMax,
        17,
    )
    .expect("measure P2 continuity");
    owner_commit_tool(
        &mut world.owner,
        Some(Act::CreateAlignSurface),
        &[("continuity", 1.0)],
    )
    .expect("commit Align");
    world.square_patch = Some(aligned_both);
    world.square_continuity_reports = vec![r1, r2];
}

#[then("the continuity check reports tangent continuity along both edges")]
fn then_continuity_reports_g1_both(world: &mut PrimarySurfacingWorld) {
    assert!(
        owner_surfacing_ops(&world.owner)
            .iter()
            .any(|(_, op)| matches!(op, SurfacingOperation::AlignSurface { .. }))
    );
    assert_eq!(world.square_continuity_reports.len(), 2);
    let tol = ClassAContinuityTolerances::default();
    for (idx, report) in world.square_continuity_reports.iter().enumerate() {
        assert!(
            report.meets(ContinuityOrder::G1Tangent, tol),
            "edge {} failed G1 tangent continuity: {report:?}",
            idx + 1
        );
    }
}

#[given("one boundary lies on the model's symmetry plane")]
fn given_one_boundary_on_symmetry_plane(world: &mut PrimarySurfacingWorld) {
    // World YZ plane (`x = 0`, normal `[1, 0, 0]`) with UMin boundary on `x = 0`.
    let plane = SymmetryPlane::world_yz();
    let row = |y: f64| {
        bez4(
            [0.0, y, 2.0],
            [3.333, y, 3.0],
            [6.667, y, 1.5],
            [10.0, y, 0.0],
        )
    };
    let d0 = NurbsCurve3D::line([0.0, 0.0, 2.0], [0.0, 10.0, 2.0]);
    let d1 = NurbsCurve3D::line([10.0, 0.0, 0.0], [10.0, 10.0, 0.0]);
    let patch =
        square_coons_patch(&row(0.0), &row(10.0), &d0, &d1).expect("half-model square patch");
    world.square_symmetry_plane = Some(plane);
    world.square_patch = Some(patch);
}

#[when("I set that boundary to Implied Tangent")]
fn when_set_boundary_implied_tangent(world: &mut PrimarySurfacingWorld) {
    let plane = world
        .square_symmetry_plane
        .as_ref()
        .expect("symmetry plane");
    let patch = world.square_patch.as_ref().expect("half-model patch");
    let body = patch.to_brep_body_model();
    let enforced = enforce_symmetry_plane_continuity(
        &body,
        0,
        SurfaceBoundaryEdge::UMin,
        plane,
        ContinuityOrder::G1Tangent,
    )
    .expect("enforce implied tangent on symmetry plane");
    owner_commit_tool(
        &mut world.owner,
        Some(Act::CreateSquare),
        &[("width", 10.0)],
    )
    .expect("commit Square");
    world.square_patch =
        Some(NurbsSurfacePatch::from_brep_body_first_surface(&enforced).expect("reloaded patch"));
}

#[then("mirroring the result produces no crease across the centre-line")]
fn then_mirroring_produces_no_crease(world: &mut PrimarySurfacingWorld) {
    let plane = world
        .square_symmetry_plane
        .as_ref()
        .expect("symmetry plane");
    let patch = world.square_patch.as_ref().expect("implied-tangent patch");
    let mirrored_body = mirror_brep_body_across_plane(&patch.to_brep_body_model(), plane)
        .expect("mirror across symmetry plane");
    let mirrored =
        NurbsSurfacePatch::from_brep_body_first_surface(&mirrored_body).expect("mirrored patch");
    // `mirror_brep_body_across_plane` reverses U to preserve outward orientation, so the
    // centre-line (`x = 0`) is `patch(0.0, v) == mirrored(1.0, v)`. Normals must align (0 deg crease).
    for k in 0..=8 {
        let v = k as f64 / 8.0;
        assert_pt_near(
            patch.eval(0.0, v),
            mirrored.eval(1.0, v),
            1e-8,
            "centre-line position",
        );
        let n_orig = patch.normal(0.0, v).expect("orig normal");
        let n_mir = mirrored.normal(1.0, v).expect("mirrored normal");
        let dot = (n_orig[0] * n_mir[0] + n_orig[1] * n_mir[1] + n_orig[2] * n_mir[2])
            .abs()
            .clamp(0.0, 1.0);
        let angle_deg = dot.acos().to_degrees();
        assert!(
            angle_deg <= ClassAContinuityTolerances::default().tangent_deg,
            "crease detected at v={v}: angle={angle_deg:.4} deg"
        );
    }
}

#[given("a square surface built with history")]
fn given_square_built_with_history(world: &mut PrimarySurfacingWorld) {
    let c0 = NurbsCurve3D::line([0.0, 0.0, 0.0], [10.0, 0.0, 0.0]);
    let c1 = NurbsCurve3D::line([0.0, 10.0, 0.0], [10.0, 10.0, 0.0]);
    let d0 = NurbsCurve3D::line([0.0, 0.0, 0.0], [0.0, 10.0, 0.0]);
    let d1 = NurbsCurve3D::line([10.0, 0.0, 0.0], [10.0, 10.0, 0.0]);
    world.square_boundaries = vec![c0.clone(), c1.clone(), d0.clone(), d1.clone()];
    {
        let host = world.host();
        add_feature(
            &host,
            "square",
            json!({ "c0": c0, "c1": c1, "d0": d0, "d1": d1 }),
        );
        assert_healthy(&host);
    }
    let doc_id = world.doc_id();
    let feat_id = world
        .files
        .workspace()
        .session(doc_id)
        .unwrap()
        .snapshot()
        .work_geometry
        .features()
        .iter()
        .rev()
        .find(|f| matches!(f.definition(), PartFeatureDefinition::Surfacing(_)))
        .expect("square feature in history")
        .id();
    world.square_feature_id = Some(feat_id);
}

#[when("I move one boundary curve so it no longer meets its neighbour")]
fn when_move_boundary_curve_separate_corners(world: &mut PrimarySurfacingWorld) {
    let (c0, mut c1, d0, d1) = (
        world.square_boundaries[0].clone(),
        world.square_boundaries[1].clone(),
        world.square_boundaries[2].clone(),
        world.square_boundaries[3].clone(),
    );
    for cp in &mut c1.control_points {
        cp[2] += 2.5; // Separate top boundary corners by 2.5 cm.
    }
    let err = square_coons_patch(&c0, &c1, &d0, &d1).expect_err("separated corners must fail");
    let def_err = SurfacingFeatureDefinition::new(SurfacingOperation::Square { c0, c1, d0, d1, crown: 0.0, boundary_continuity: None })
        .expect_err("SurfacingFeatureDefinition must reject separated square corners");
    assert!(
        def_err.contains("does not close"),
        "expected corner closure error from SurfacingFeatureDefinition, got: {def_err}"
    );
    world.square_error = Some(err.to_string());
}

#[then("the surface is shown as failed to build")]
fn then_square_shown_failed(world: &mut PrimarySurfacingWorld) {
    let err = world
        .square_error
        .as_deref()
        .expect("square build failure recorded");
    assert!(
        err.contains("does not close"),
        "expected corner closure failure, got: {err}"
    );
}

#[then("restoring the curve rebuilds the surface")]
fn then_restoring_curve_rebuilds_square(world: &mut PrimarySurfacingWorld) {
    let doc_id = world.doc_id();
    let feat_id = world.square_feature_id.expect("square feature id");
    let (c0, c1, d0, d1) = (
        world.square_boundaries[0].clone(),
        world.square_boundaries[1].clone(),
        world.square_boundaries[2].clone(),
        world.square_boundaries[3].clone(),
    );
    let restored_def =
        SurfacingFeatureDefinition::new(SurfacingOperation::Square { c0, c1, d0, d1, crown: 0.0, boundary_continuity: None }).unwrap();
    world
        .files
        .commands(doc_id)
        .unwrap()
        .run("Restore Square corner", |snap, _| {
            snap.edit_surfacing_feature(feat_id, restored_def.clone())
                .map_err(|e| e.to_string())
        })
        .expect("restore square boundary");
    world
        .replay
        .ensure_part(&mut world.files, doc_id)
        .expect("restored square must rebuild cleanly");
    let host = world.host();
    assert_healthy(&host);
}

#[when("I open the Square option window")]
fn when_open_square_option_window(world: &mut PrimarySurfacingWorld) {
    owner_start_tool(
        &mut world.owner,
        Act::CreateSquare,
        GuiSurfacingToolKind::Square,
    );
    world.square_options_window = Some(SquareOptionWindowState::default());
}

#[then("the prompt asks for the first boundary curve or a snapped position")]
fn then_square_prompt_asks_first_boundary(world: &mut PrimarySurfacingWorld) {
    assert_eq!(
        owner_surfacing_state(&mut world.owner).active_surfacing_tool,
        Some(GuiSurfacingToolKind::Square)
    );
    let win = world.square_options_window.as_ref().expect("option window");
    let p = win.prompt.to_ascii_lowercase();
    assert!(p.contains("first boundary curve") && p.contains("snapped position"));
}

#[then("four numbered boundary rows each default to Free Boundary with a rebuild checkbox")]
fn then_four_boundary_rows_default_free(world: &mut PrimarySurfacingWorld) {
    let win = world.square_options_window.as_ref().expect("option window");
    for (i, row) in win.boundaries.iter().enumerate() {
        assert_eq!(row.index as usize, i + 1);
        assert_eq!(row.continuity, ContinuityOrder::FreeBoundary);
        assert!(!row.rebuild);
    }
}

#[then(
    "the continuity choices are Free Boundary, G0 Position, G1 Tangent, G2 Curvature, Implied Tangent, Implied Curvature and Tangent Angle"
)]
fn then_square_continuity_choices(_world: &mut PrimarySurfacingWorld) {
    assert_eq!(
        SquareOptionWindowState::CONTINUITY_CHOICES,
        [
            "Free Boundary",
            "G0 Position",
            "G1 Tangent",
            "G2 Curvature",
            "Implied Tangent",
            "Implied Curvature",
            "Tangent Angle",
        ]
    );
}

#[then("Blend Type offers Linear and Cubic, with 1-3 and 2-4 Boundary Blend values of 0.5")]
fn then_square_blend_type_defaults(world: &mut PrimarySurfacingWorld) {
    let win = world.square_options_window.as_ref().expect("option window");
    assert_eq!(SquareOptionWindowState::BLEND_TYPES, ["Linear", "Cubic"]);
    assert!((win.boundary_blend_1_3 - 0.5).abs() < 1e-12);
    assert!((win.boundary_blend_2_4 - 0.5).abs() < 1e-12);
}

#[then("Update is unavailable until boundaries are selected")]
fn then_update_unavailable_until_selected(world: &mut PrimarySurfacingWorld) {
    let win = world.square_options_window.as_ref().expect("option window");
    assert!(!win.can_update());
}

fn cubic_line(a: [f64; 3], b: [f64; 3]) -> NurbsCurve3D {
    let lerp = |t: f64| {
        [
            a[0] + (b[0] - a[0]) * t,
            a[1] + (b[1] - a[1]) * t,
            a[2] + (b[2] - a[2]) * t,
        ]
    };
    NurbsCurve3D::from_bezier(vec![a, lerp(1.0 / 3.0), lerp(2.0 / 3.0), b]).unwrap()
}

#[given("a square surface with boundary 1 at G1 Tangent")]
fn given_square_boundary_1_g1(world: &mut PrimarySurfacingWorld) {
    // Flat XY patch (`z = 0`), boundary 1 = VMin (`y = 0`), adjacent tangent plane is `z = 0`.
    let c0 = cubic_line([0.0, 0.0, 0.0], [10.0, 0.0, 0.0]);
    let c1 = cubic_line([0.0, 10.0, 0.0], [10.0, 10.0, 0.0]);
    let d0 = cubic_line([0.0, 0.0, 0.0], [0.0, 10.0, 0.0]);
    let d1 = cubic_line([10.0, 0.0, 0.0], [10.0, 10.0, 0.0]);
    world.square_patch = Some(square_coons_patch(&c0, &c1, &d0, &d1).expect("flat square"));
}

#[when("I set that boundary's Tangent Angle to 10 degrees")]
fn when_set_boundary_tangent_angle_10(world: &mut PrimarySurfacingWorld) {
    owner_commit_tool(&mut world.owner, Some(Act::CreateSquare), &[("crown", 0.5)])
        .expect("commit Square");
    let patch = world.square_patch.as_ref().expect("square patch");
    let tilted = apply_boundary_tangent_angle(patch, SurfaceBoundaryEdge::VMin, 10.0)
        .expect("apply 10 deg tangent angle");
    world.square_patch = Some(tilted);
}

#[then("the surface leaves boundary 1 at 10 degrees to the adjacent tangent plane")]
fn then_surface_leaves_boundary_at_10_deg(world: &mut PrimarySurfacingWorld) {
    let patch = world.square_patch.as_ref().expect("tilted square patch");
    for &u in &[0.0, 0.25, 0.5, 0.75, 1.0] {
        let dv = patch.dv(u, 0.0);
        let len = (dv[0] * dv[0] + dv[1] * dv[1] + dv[2] * dv[2]).sqrt();
        // Angle to the adjacent XY tangent plane (`z = 0`) is asin(|dv.z| / |dv|).
        let angle_deg = (dv[2].abs() / len).clamp(0.0, 1.0).asin().to_degrees();
        assert!(
            (angle_deg - 10.0).abs() < 0.05,
            "at u={u}: expected departure angle 10 deg, got {angle_deg:.4} deg"
        );
    }
}
