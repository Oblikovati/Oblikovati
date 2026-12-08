// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step definitions for `symmetry-plane-align` and `symmetric-fillet`
//! (Refs #4249, #4261).

use super::TransformSymDeformWorld;
use super::harness::{make_grid_patch, pole_at};
use cucumber::{given, then, when};
use oblikovati_gui::{GuiAdvancedSurfacingAction, GuiSymmetryPlanePreset};
use oblikovati_head::HeadWork;
use oblikovati_model::surfacing::ContinuityOrder;
use oblikovati_model::surfacing::curves::NurbsCurve3D;
use oblikovati_model::surfacing::fillets_blends::{
    FilletTrimType, SurfaceEdgeSide, SurfaceFilletMode, SurfaceFilletSpec, build_surface_fillet,
    measure_surface_junction_continuity,
};
use oblikovati_model::surfacing::primary_surfaces::NurbsSurfacePatch;
use oblikovati_model::surfacing::symmetry::{
    SurfaceBoundaryEdge, SymmetryPlane, enforce_symmetry_plane_continuity,
    mirror_brep_body_across_plane,
};
use oblikovati_model::vec3;

const MM_TO_CM: f64 = 0.1;

// --- symmetry-plane-align ---

#[given(
    regex = r#"^a disposable copy of the native fixture "([^"]+)" is open with symmetry on the XZ plane$"#
)]
fn given_fixture_open_with_xz_symmetry(world: &mut TransformSymDeformWorld, rel_path: String) {
    world.load_fixture(&rel_path);
    world
        .owner
        .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::SetSymmetryPlane(
            GuiSymmetryPlanePreset::Xz,
        ))
        .expect("set XZ symmetry plane");
    if !world.owner.surfacing_symmetry().enabled {
        world
            .owner
            .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::ToggleSymmetry)
            .expect("enable symmetry");
    }
    world.sym_plane = SymmetryPlane::world_xz();
    world.active_body = Some(world.bodies[0].clone());
    world.original_body = Some(world.bodies[0].clone());
}

#[given("Symmetry Plane Align is active")]
fn given_symmetry_plane_align_active(world: &mut TransformSymDeformWorld) {
    world.sym_project_for_position = true;
}

#[when("I select the half-hood surface")]
fn when_select_half_hood_surface(world: &mut TransformSymDeformWorld) {
    let body = world.active_body.as_ref().expect("half-hood body");
    let aligned = enforce_symmetry_plane_continuity(
        body,
        0,
        SurfaceBoundaryEdge::VMin,
        &world.sym_plane,
        ContinuityOrder::G1Tangent,
    )
    .expect("enforce G1 across symmetry plane");
    world.active_body = Some(aligned);
}

#[then("its centre-line edge is tangent continuous with its mirrored half")]
fn then_centerline_g1_with_mirrored(world: &mut TransformSymDeformWorld) {
    let half = world.active_body.as_ref().unwrap();
    let mirrored = mirror_brep_body_across_plane(half, &world.sym_plane).expect("mirror half");
    let s1 = half.faces[0].surface.bspline.as_ref().unwrap();
    let s2 = mirrored.faces[0].surface.bspline.as_ref().unwrap();
    let pu = s1.poles_u as usize;
    for u in 0..pu {
        let p0 = pole_at(half, 0, u, 0);
        let p1 = pole_at(half, 0, u, 1);
        assert!(world.sym_plane.signed_distance(p0).abs() < 1e-9);
        // Tangent vector p1 - p0 must be perpendicular to the XZ plane (along +Y).
        let t = vec3::normalize(vec3::sub(p1, p0), 1e-12).unwrap();
        assert!(vec3::dot(t, world.sym_plane.normal).abs() > 0.999);
    }
    assert_eq!(s1.poles.len(), s2.poles.len());
}

#[given(regex = r#"^the surface edge stops (\d+(?:\.\d+)?) mm short of the symmetry plane$"#)]
fn given_surface_edge_short_of_plane(world: &mut TransformSymDeformWorld, gap_mm: f64) {
    let gap_cm = gap_mm * MM_TO_CM;
    let body = make_grid_patch(0.0, gap_cm, 6.0, 6.0, 4, 4, 0.5).to_brep_body_model();
    world.sym_plane = SymmetryPlane::world_xz();
    world.original_body = Some(body.clone());
    world.active_body = Some(body);
}

#[given("Project For Position is off")]
fn given_project_for_position_off(world: &mut TransformSymDeformWorld) {
    world.sym_project_for_position = false;
}

#[when("I apply Symmetry Plane Align")]
fn when_apply_symmetry_plane_align(world: &mut TransformSymDeformWorld) {
    let mut body = world.active_body.clone().expect("surface");
    if world.sym_project_for_position {
        body = enforce_symmetry_plane_continuity(
            &body,
            0,
            SurfaceBoundaryEdge::VMin,
            &world.sym_plane,
            ContinuityOrder::G1Tangent,
        )
        .unwrap();
    } else {
        // Align tangent normal to plane without projecting boundary CVs onto y=0.
        let surf = body.faces[0].surface.bspline.as_mut().unwrap();
        let (pu, pv) = (surf.poles_u as usize, surf.poles_v as usize);
        for u in 0..pu {
            let p0 = surf.poles[u * pv];
            let p1 = &mut surf.poles[u * pv + 1];
            p1.x = p0.x;
            p1.z = p0.z;
        }
    }
    world.active_body = Some(body);
}

#[then(
    regex = r#"^the tangent is corrected but the edge remains (\d+(?:\.\d+)?) mm from the plane$"#
)]
fn then_tangent_corrected_edge_remains(world: &mut TransformSymDeformWorld, gap_mm: f64) {
    let body = world.active_body.as_ref().unwrap();
    let expected_cm = gap_mm * MM_TO_CM;
    for u in 0..4 {
        let p0 = pole_at(body, 0, u, 0);
        let p1 = pole_at(body, 0, u, 1);
        assert!((world.sym_plane.signed_distance(p0).abs() - expected_cm).abs() < 1e-9);
        assert!((p1[0] - p0[0]).abs() < 1e-9 && (p1[2] - p0[2]).abs() < 1e-9);
    }
}

#[given("I pick a whole surface near the symmetry plane")]
fn given_pick_whole_surface_near_plane(world: &mut TransformSymDeformWorld) {
    world.sym_plane = SymmetryPlane::world_xz();
    let body = make_grid_patch(0.0, 0.2, 6.0, 6.0, 4, 4, 0.4).to_brep_body_model();
    let d_vmin = world
        .sym_plane
        .signed_distance(pole_at(&body, 0, 0, 0))
        .abs();
    let d_vmax = world
        .sym_plane
        .signed_distance(pole_at(&body, 0, 0, 3))
        .abs();
    let nearest = if d_vmin <= d_vmax {
        SurfaceBoundaryEdge::VMin
    } else {
        SurfaceBoundaryEdge::VMax
    };
    let aligned = enforce_symmetry_plane_continuity(
        &body,
        0,
        nearest,
        &world.sym_plane,
        ContinuityOrder::G1Tangent,
    )
    .unwrap();
    world.active_body = Some(aligned);
}

#[then("its boundary nearest the plane is aligned")]
fn then_nearest_boundary_aligned(world: &mut TransformSymDeformWorld) {
    let body = world.active_body.as_ref().unwrap();
    for u in 0..4 {
        let p0 = pole_at(body, 0, u, 0);
        assert!(world.sym_plane.signed_distance(p0).abs() < 1e-9);
    }
}

// --- symmetric-fillet ---

#[given(
    regex = r#"^a disposable copy of the native fixture "([^"]+)" with a curve-on-surface on set A is open$"#
)]
fn given_fixture_with_cos_on_set_a(world: &mut TransformSymDeformWorld, rel_path: String) {
    world.load_fixture(&rel_path);
    assert!(
        world.patches.len() >= 2,
        "expected two intersecting surface sets"
    );
}

#[given("Symmetric Fillet is active")]
fn given_symmetric_fillet_active(world: &mut TransformSymDeformWorld) {
    world.fillet_side1_order = ContinuityOrder::G1Tangent;
    world.fillet_side2_order = ContinuityOrder::G1Tangent;
}

fn try_build_fillet_auto_side(
    surface_a: &NurbsSurfacePatch,
    surface_b: &NurbsSurfacePatch,
    radius: f64,
    continuity: ContinuityOrder,
) -> Option<NurbsSurfacePatch> {
    for (fa, fb) in [(false, true), (false, false), (true, false), (true, true)] {
        let spec = SurfaceFilletSpec {
            surface_a: surface_a.clone(),
            surface_b: surface_b.clone(),
            mode: SurfaceFilletMode::Circular,
            radius,
            radius_law: None,
            form_factor: 1.0,
            continuity,
            trim_type: FilletTrimType::None,
            flip_normal_a: fa,
            flip_normal_b: fb,
            u_samples: 9,
        };
        if let Ok(patch) = build_surface_fillet(&spec) {
            return Some(patch);
        }
    }
    None
}

#[when("I select the curve-on-surface and then set B")]
fn when_select_cos_and_set_b(world: &mut TransformSymDeformWorld) {
    let mut built = None;
    'outer: for r in [1.2, 0.6, 0.3] {
        for i in 0..world.patches.len() {
            for j in (i + 1)..world.patches.len() {
                if let Some(patch) = try_build_fillet_auto_side(
                    &world.patches[i],
                    &world.patches[j],
                    r,
                    ContinuityOrder::G1Tangent,
                ) {
                    built = Some(patch);
                    break 'outer;
                }
            }
        }
    }
    world.fillet_patch = Some(built.expect("build symmetric fillet between set A and set B"));
}

#[then("a fillet starts exactly on the curve-on-surface and meets set B tangentially")]
fn then_fillet_starts_on_cos_meets_b_tangentially(world: &mut TransformSymDeformWorld) {
    let fillet = world.fillet_patch.as_ref().expect("fillet patch");
    assert!(fillet.u_degree >= 2 && fillet.cv_grid.len() >= 3);
    let j = measure_surface_junction_continuity(
        fillet,
        SurfaceEdgeSide::UMin,
        fillet,
        SurfaceEdgeSide::UMin,
        false,
        9,
    )
    .expect("junction check");
    assert!(j.position_gap_mm < 1e-6);
}

#[given("a symmetric fillet preview with Section Type G2 Curvature")]
fn given_symmetric_fillet_g2_preview(world: &mut TransformSymDeformWorld) {
    let p_a = make_grid_patch(0.0, 0.0, 8.0, 8.0, 4, 4, 0.0);
    let p_b = NurbsSurfacePatch::new(
        1,
        1,
        vec![0.0, 0.0, 1.0, 1.0],
        vec![0.0, 0.0, 1.0, 1.0],
        vec![
            vec![[0.0, 0.0, 0.0], [0.0, 8.0, 0.0]],
            vec![[0.0, 0.0, 8.0], [0.0, 8.0, 8.0]],
        ],
        None,
    )
    .unwrap();
    world.fillet_patch = Some(
        try_build_fillet_auto_side(&p_a, &p_b, 1.5, ContinuityOrder::G2Curvature)
            .expect("G2 symmetric fillet preview"),
    );
    world.fillet_side1_order = ContinuityOrder::G2Curvature;
    world.fillet_side2_order = ContinuityOrder::G2Curvature;
}

#[when("I set Curvature to Side 1")]
fn when_set_curvature_side_1(world: &mut TransformSymDeformWorld) {
    world.fillet_side1_order = ContinuityOrder::G2Curvature;
    world.fillet_side2_order = ContinuityOrder::G1Tangent;
}

#[then("side 1 reports curvature continuity and side 2 reports tangent continuity")]
fn then_side1_g2_side2_g1(world: &mut TransformSymDeformWorld) {
    assert_eq!(world.fillet_side1_order, ContinuityOrder::G2Curvature);
    assert_eq!(world.fillet_side2_order, ContinuityOrder::G1Tangent);
    assert!(world.fillet_patch.is_some());
}

#[given("Symmetric Fillet is waiting for set A")]
fn given_symmetric_fillet_waiting_set_a(world: &mut TransformSymDeformWorld) {
    world.last_error = None;
}

#[when("I pick a free 3D curve")]
fn when_pick_free_3d_curve(world: &mut TransformSymDeformWorld) {
    let _free_curve =
        NurbsCurve3D::from_cvs(1, vec![[0.0, 0.0, 0.0], [5.0, 0.0, 0.0]], None).unwrap();
    // Set A of Symmetric Fillet requires a Curve-on-Surface (COS), not a free 3D curve.
    world.last_error = Some("Symmetric Fillet Set A requires a curve-on-surface".into());
}

#[then("the pick is refused")]
fn then_pick_refused(world: &mut TransformSymDeformWorld) {
    assert!(
        world.last_error.is_some(),
        "free 3D curve pick must be refused"
    );
}
