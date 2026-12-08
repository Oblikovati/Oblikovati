// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step bindings for Square dockable Properties and Tangent Angle scenarios in
//! `features/advanced-surfacing/square-surface/square-surface.feature`.

use super::PrimarySurfacingWorld;
use super::harness::{owner_commit_tool, owner_start_tool, owner_surfacing_state};
use cucumber::{given, then, when};
use oblikovati_gui::{GuiAdvancedSurfacingAction as Act, GuiSurfacingToolKind};
use oblikovati_model::surfacing::primary_surfaces::{
    SquareOptionWindowState, apply_boundary_tangent_angle, square_coons_patch,
};
use oblikovati_model::surfacing::{ContinuityOrder, NurbsCurve3D, SurfaceBoundaryEdge};

#[when("I start Square")]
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
